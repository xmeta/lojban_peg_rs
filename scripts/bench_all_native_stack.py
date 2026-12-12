#!/usr/bin/env python3
"""Post-PR62 seven-layout guarded alternate-stack capacity experiment, not exact SP."""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import resource
import shutil
import subprocess
import tempfile
from memo_measurement_provenance import capture, require_same, timestamp

from bench_parser import ROOT, command, summarize
from bench_memo_frontier import cases
from bench_all_memo import LAYOUTS
from replay_all_memo import verify as verify_screen
from summarize_memo_frontier import validate_semantic, summarize as validate_timing

HARNESS = "scripts/parser_bench/native_stack.rs"
DRIVER = "scripts/bench_all_native_stack.py"
SOURCES = (HARNESS, DRIVER, "Cargo.toml", "Cargo.lock", "scripts/bench_parser.py",
           "scripts/bench_memo_frontier.py", "scripts/bench_all_memo.py",
           "scripts/replay_all_memo.py", "scripts/replay_all_native_stack.py",
           "scripts/audit_memo_layout_limits.py", "scripts/bench_memo_blocks.py")
BUILD = ["cargo", "+stable", "build", "--release", "--locked", "--target-dir", "target",
         "--example", "memo_stack"]


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def run(binary, rule, mode, data, pages, paint):
    p = subprocess.run([binary, mode, str(rule), str(pages), str(paint)],
                       input=data, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120)
    if p.returncode:
        return {"exit": p.returncode}
    value = json.loads(p.stdout)
    mem = {k: value.pop(k) for k in ("page_bytes", "active_bytes", "write_extent_lower_bound_bytes", "paint")}
    semantic = summarize(value, len(data))
    validate_semantic(semantic, len(data))
    if (mem["page_bytes"] != os.sysconf("SC_PAGE_SIZE") or
            mem["active_bytes"] != mem["page_bytes"] * pages or mem["paint"] != paint
            or not 0 < mem["write_extent_lower_bound_bytes"] <= mem["active_bytes"]):
        raise ValueError("invalid stack probe output")
    return {"exit": 0, "semantic": semantic, **mem}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--revision", required=True)
    p.add_argument("--timing", type=Path, required=True)
    p.add_argument("--report", type=Path, required=True)
    p.add_argument("--screen", type=Path, required=True)
    p.add_argument("--cpu", type=int, default=2)
    args = p.parse_args()
    rev = command("git", "rev-parse", "--verify", args.revision+"^{commit}")
    if rev != command("git", "rev-parse", "HEAD") or os.environ.get("CARGO_NET_OFFLINE") != "true":
        raise ValueError("exact revision and offline build required")
    files = {}
    for name in SOURCES:
        raw = subprocess.check_output(["git", "show", rev+":"+name], cwd=ROOT)
        if raw != (ROOT/name).read_bytes():
            raise ValueError("dirty source: "+name)
        files[name] = sha(raw)
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    raw = gzip.decompress(args.timing.read_bytes())
    timing = json.loads(raw)
    validate_timing(timing)
    screen_raw = gzip.decompress(args.screen.read_bytes())
    screen = json.loads(screen_raw)
    verify_screen(screen, raw)
    subprocess.run(["git", "diff", "--quiet", screen["revision"], rev, "--", "src", "Cargo.toml", "Cargo.lock", "build.rs", "grammar"], cwd=ROOT, check=True)
    # Distinct harness and run: never substitute the screen's provenance.
    provenance = capture(rev, args.cpu)
    refs = {(r["case"], r["rule"], r["mode"]): r["semantic"] for r in timing["cases"]}
    report = {"schema": 1, "scope": "seven-layout native guarded stack", "revision": rev, "provenance": provenance,
              "screen_raw_sha256": sha(screen_raw), "started_at": timestamp(), "files": files, "timing_raw_sha256": sha(raw),
              "rust": command("rustc", "+stable", "-vV"), "page_bytes": os.sysconf("SC_PAGE_SIZE"),
              "build": BUILD, "layouts": {}, "complete": False,
              "limitations": ["separate alternate-stack harness, parser object outside measured stack",
                              "paint detects changed bytes, not reads or exact SP",
                              "guard capacity success is finite-input evidence only"]}
    with tempfile.TemporaryDirectory() as root:
        for layout, feature in LAYOUTS.items():
            folder = Path(root, layout)
            folder.mkdir()
            archive = folder/"source.tar"
            subprocess.run(["git", "archive", "-o", archive, rev], cwd=ROOT, check=True)
            subprocess.run(["tar", "-xf", archive], cwd=folder, check=True)
            shutil.copyfile(ROOT/HARNESS, folder/"examples/memo_stack.rs")
            subprocess.run(BUILD+(["--features", feature] if feature else []), cwd=folder, check=True)
            exe = folder/"target/release/examples/memo_stack"
            calibration = []
            affinity = os.sched_getaffinity(0)
            os.sched_setaffinity(0, {args.cpu})
            for paint in (165, 90):
                # A known assembly frame touches precisely top-8200.
                # This is distinct from the parser measurements.
                pages = (8200 + report["page_bytes"] - 1)//report["page_bytes"]
                cmd = [exe, "calibrate", "0", str(pages), str(paint)]
                ok = json.loads(subprocess.check_output(cmd, input=b"", timeout=30))
                if ok["end"] != 7 or ok["write_extent_lower_bound_bytes"] != 8200:
                    raise ValueError("stack calibration mismatch")
                bad = subprocess.run([exe,"calibrate","0",str(pages-1),str(paint)],
                                     input=b"",capture_output=True,timeout=30)
                if bad.returncode != -11:
                    raise ValueError("guard negative control failed")
                calibration.append({"paint":paint,"successful":ok,"undersized_exit":bad.returncode})
            item = {"features": feature, "binary_sha256": sha(exe.read_bytes()), "calibration":calibration,"rows": []}
            report["layouts"][layout] = item
            for case, rule, data in cases():
                for mode in ("parse","ast"):
                    expected = refs[case, rule, mode]
                    # Begin with 4 MiB usable pages, then verify a small guarded
                    # stack based on the observed write extent. Two paints are
                    # separate fresh processes; never claim an exact extent.
                    page = report["page_bytes"]
                    broad = 4*1024*1024//page
                    probes = [run(exe, rule, mode, data, broad, paint) for paint in (165,90)]
                    if any(x["exit"] or x["semantic"] != expected for x in probes):
                        raise ValueError(f"broad stack or semantic mismatch {layout} {case} {rule} {mode}")
                    lower = max(x["write_extent_lower_bound_bytes"] for x in probes)
                    pages = max(1,(lower+page-1)//page)
                    attempts = []
                    while pages <= broad:
                        trial = run(exe,rule,mode,data,pages,165)
                        attempts.append({"pages":pages, **trial})
                        if trial["exit"] == 0:
                            if trial["semantic"] != expected:
                                raise ValueError("guarded semantic mismatch")
                            break
                        # A signal is not proof of stack exhaustion. Record the
                        # failed attempt; only successful capacity is reported.
                        if trial["exit"] != -11:
                            raise ValueError("unexpected probe failure")
                        pages *= 2
                    if not attempts or attempts[-1]["exit"] != 0:
                        raise ValueError("no successful reduced capacity")
                    item["rows"].append({"case":case,"rule":rule,"mode":mode,"input_hex":data.hex(),
                                         "broad":probes,"attempts":attempts,
                                         "observed_write_extent_lower_bound_bytes":lower,
                                         "successful_guarded_capacity_bytes":pages*page})
            os.sched_setaffinity(0, affinity)
            print(layout, len(item["rows"]), flush=True)
            args.report.write_text(json.dumps(report,indent=2)+"\n")
    require_same(provenance, capture(rev, args.cpu, provenance["nonce"]))
    report["finished_at"] = timestamp()
    report["complete"] = True
    report["summary"] = {n:{mode: {
        "max_observed_write_extent_lower_bound_bytes": max(r["observed_write_extent_lower_bound_bytes"] for r in item["rows"] if r["mode"]==mode),
        "max_successful_guarded_capacity_bytes": max(r["successful_guarded_capacity_bytes"] for r in item["rows"] if r["mode"]==mode)}
        for mode in ("parse","ast")} for n,item in report["layouts"].items()}
    args.report.write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps(report["summary"],indent=2))
    print("SHA256",sha(args.report.read_bytes()))


if __name__=="__main__":
    main()
