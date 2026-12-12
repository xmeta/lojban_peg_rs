#!/usr/bin/env python3
"""Read-only recognition evidence registry; cannot grant release admission."""
import argparse
import gzip
import json
from pathlib import Path

from bench_direct_recognition import ROOT, blob, sha, verify as verify_instructions
from bench_direct_recognition_expanded import verify as verify_expanded
from bench_direct_recognition_practical import verify as verify_practical
from bench_recognition_peg_oracle import verify as verify_peg_oracle
from bench_recognition_cll import verify as verify_cll
from bench_parser import command
from verify_hosted_recognition_practical import (FIXTURE as HOSTED_FIXTURE,
                                                  HASHES as HOSTED_HASHES,
                                                  verify as verify_hosted)

ARCHIVE = ROOT / "benchmarks/memo-layouts-20261209/post-pr62"
EVIDENCE = {
    "expanded-small": ("direct-recognition-expanded-6612b95.json.gz", "f348977f76fc960b82c269f44b67bbf7619cf5e096ede43f33dde0bc64c306ec", verify_expanded),
    "expanded-key": ("direct-recognition-key-expanded-767c38a.json.gz", "500192ce48444c371960371a45ea5a643860a2dcb05e933ace1ee9bc5d064fbe", verify_expanded),
    "expanded-epoch": ("direct-recognition-epoch-expanded-03bfad9.json.gz", "a25637ce45040570dfbafd84aff1d101ace4761d81f88f04af278e198c3ef11c", verify_expanded),
    "zero": ("recognition-zero-diagnostic-b616453.json.gz", "1f98c4f894876753fe0384ab413bbb9f1ef91ebee6c120dc267668cdfb3b5939", verify_instructions),
    "hash": ("direct-recognition-hash-203e45c.json.gz", "0488e563017f9e46851c2a6779da82818cfe2eb08bdd5d230cc3eba33d504447", verify_instructions),
    "policy": ("direct-recognition-policy-b60ad77.json.gz", "625615150188d2a2a2da02b1131ca9c49b05830a412e8d1263a7520c2f9f926e", verify_instructions),
    "key-instructions": ("direct-recognition-key-instructions-767c38a.json.gz", "1b8d97ad9d03e81cd2fa92f2d4cf79bc0ac13836132cadfafeb907396f352d8b", verify_instructions),
    "epoch-instructions": ("direct-recognition-epoch-instructions-388c439.json.gz", "6976d7e57baf6167ec8d79adeba76a66a55638530361440af9d83cbc386cde03", verify_instructions),
    "cll": ("recognition-cll-6f418c5.json.gz", "2cd91ecc1b33130c18f1656c203411dadddf1290ab98cb3c3c7553bf5a7f903a", verify_cll),
    "peg-oracle": ("recognition-peg-oracle-7fb2cc9.json.gz", "64e494fc790872f3d1dc22b1a934b3aee3988416ddb188bc08bbaf6791a9daa7", verify_peg_oracle),
    "practical": ("direct-recognition-practical-005db44.json.gz", "58c12e6182f8a9e2333c7e246145611a5e0c05809604e86287de0f4a0ff9ff6b", verify_practical),
}
BOUNDARY_FILE = "recognition-boundaries-015df00.json"
BOUNDARY_SHA = "e21681492e212ea374fb7ec78f84b9591587a9dee293dbc74c904e26dc192474"
BOUNDARY_REV = "015df00ef8ee88cae8923d3af4429bd05cc2c57a"
# Include inputs to the actual generated parser, not historical measurement
# scripts or tests. The exact practical source tree must still match.
PRODUCTION = ("src", "grammar", "Cargo.toml", "Cargo.lock", "build.rs",
              ".gitattributes", "scripts/recognition_codegen.rs",
              "experiments/recognition-cli/Cargo.toml",
              "experiments/recognition-cli/Cargo.lock",
              "experiments/recognition-cli/build.rs",
              "experiments/recognition-cli/src")
PILOT = {"recognition-12k": "", "recognition-key-bitmap": "memo-key-bitmap"}
MISSING = ("independent_grammar_oracle_and_hard_gate_acceptance",
           "independent_acceptance_of_full_input_limit_and_generation_rollover",
           "exact_head_ci_and_independent_review",
           "cross_host_performance_acceptance_beyond_scoped_practical_screen",
           "verified_simultaneous_uncertainty",
           "per_workload_tail_and_peak_memory_stack_evidence",
           "owner_approved_guards_and_selection_policy")


def production_hashes(rev):
    paths = command("git","ls-tree","-r","--name-only",rev,"--",*PRODUCTION).splitlines()
    if not paths or "experiments/recognition-cli/build.rs" not in paths:
        raise ValueError("incomplete recognition source inventory")
    return {p:sha(blob(rev,p)) for p in paths}


def load_evidence(root=ARCHIVE):
    results, revisions = {}, {}
    for k,(name,digest,verify) in EVIDENCE.items():
        raw=(root/name).read_bytes()
        if sha(raw)!=digest:
            raise ValueError("fixed evidence hash mismatch: "+k)
        d=json.loads(gzip.decompress(raw))
        results[k]=verify(d)
        revisions[k]=d["revision"]
    return results,revisions


def load_boundaries(root, current):
    """Bind the finite local test report, not the unavailable complete logs."""
    raw = (root / BOUNDARY_FILE).read_bytes()
    if sha(raw) != BOUNDARY_SHA:
        raise ValueError("fixed boundary evidence hash mismatch")
    d = json.loads(raw)
    if (d["revision"] != BOUNDARY_REV or d["production_sha256"] != current
            or d["production_sha256"] != production_hashes(BOUNDARY_REV)
            or d["test_source_sha256"] != sha(blob(BOUNDARY_REV, "experiments/recognition-cli/tests/boundaries.rs"))
            or d["formal_admission"] != "HOLD"):
        raise ValueError("boundary evidence source or scope mismatch")
    return {"revision": BOUNDARY_REV, "sha256": BOUNDARY_SHA,
            "status": "REPORTED_LOCAL_FINITE_TESTS",
            "results": d["results"], "limitations": d["limitations"],
            "independent_acceptance": False}


def status(root=ARCHIVE):
    results,revisions=load_evidence(root)
    head=command("git","rev-parse","HEAD")
    current=production_hashes(head)
    if current!=production_hashes(revisions["practical"]):
        raise ValueError("production source changed since practical screen")
    if command("git","status","--porcelain","--untracked-files=all","--",*PRODUCTION):
        raise ValueError("dirty production source")
    boundaries = load_boundaries(root, current)
    replication = verify_hosted(root / HOSTED_FIXTURE.name)
    if (replication["formal_admission"] != "HOLD"
            or replication["baseline"]["revision"] != revisions["practical"]
            or replication["replica"]["revision"] != revisions["practical"]):
        raise ValueError("hosted practical evidence scope mismatch")
    evidence = {k:{"sha256":v[1],"revision":revisions[k]} for k,v in EVIDENCE.items()}
    evidence["boundaries"] = {"sha256":BOUNDARY_SHA,"revision":BOUNDARY_REV}
    evidence["hosted-practical"] = {"sha256":HOSTED_HASHES["artifact.zip"],"revision":revisions["practical"]}
    candidates={}
    for key in ("expanded-small","expanded-key","expanded-epoch"):
        for n,v in results[key]["configs"].items():
            if n=="standard":
                continue
            if n in candidates and candidates[n]["expanded_mismatch_calls"]!=v["mismatch_calls"]:
                raise ValueError("inconsistent repeated expanded observations")
            candidates[n]={"expanded_mismatch_calls":v["mismatch_calls"],
                           "expanded_calls":results[key]["calls_per_config"],
                           "object_bytes":v["parser_bytes"],"memo_bytes":v["memo_bytes"],
                           "observed_semantic_gate":v["semantic_gate"],
                           "state":"REJECTED" if v["semantic_gate"]=="FAIL" else "HOLD",
                           "scope":key}
    for key in ("zero","hash","policy"):
        for n,v in results[key]["configs"].items():
            if n in candidates:
                continue
            gate=v["semantic_gate"]
            candidates[n]={"historical_limit_mismatch_calls":v["limit_mismatch_count"],
                           "historical_limit_calls":v["limit_calls"],
                           "object_bytes":v["parser_bytes"],"memo_bytes":v["memo_bytes"],
                           "observed_semantic_gate":gate,"expanded_mismatch_calls":None,
                           "state":"REJECTED" if gate=="FAIL" else "HOLD",
                           "scope":key}
    for key in ("key-instructions","epoch-instructions","zero","hash","policy"):
        for n,v in results[key]["configs"].items():
            candidates[n]["historical_instruction_ratio"]=v["instructions_geomean_ratio"]
            candidates[n]["historical_cli_bytes"]=v["binary_bytes"]
    for n,v in candidates.items():
        v["local_pilot_allowed"]=n in PILOT and v["state"]=="HOLD" and v["expanded_mismatch_calls"]==0
        v["formal_admission"]=False
        v["release_allowed"]=False
    p=results["practical"]
    if p["simultaneous_bounds_verified"] is not False or p["formal_admission"]!="HOLD":
        raise ValueError("unexpected practical evidence status")
    return {"policy":"recognition-evidence-status-v1",
            "capability":"native-recognition-only","head":head,
            "production_sha256":current,"evidence":evidence,
            "candidates":candidates,"pilot_profiles":list(PILOT),
            "provisional_roles":{"reuse":"recognition-12k","memory_and_frequent_fresh_short":"recognition-key-bitmap"},
            "practical_observations":p,
            "local_boundary_observations":boundaries,
            "hosted_practical_observations":replication,
            "shared_specification_oracle_observations":results["peg-oracle"],
            "external_rule_observations":results["cll"],
            "confirmed_frontier":[],"selected_default":None,
            "current_default":"standard","formal_admission":False,
            "official_release_allowed":False,"owner_guard":None,
            "missing_admission_evidence":list(MISSING),
            "limitations":["historical results bound to measured revisions, not proof for arbitrary inputs",
                           "practical source equivalence only; historical diagnostic reports are not fresh measurements",
                           "pilot allowlist is a provisional development choice, not Pareto admission",
                           "no permission to publish or change default"]}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--archive",type=Path,default=ARCHIVE)
    a=p.parse_args()
    print(json.dumps(status(a.archive),indent=2,sort_keys=True,allow_nan=False))


if __name__=="__main__":
    main()
