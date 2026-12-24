"""Release policy; PR runs build and assemble but never publish."""
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time
import tomllib
import zipfile

TARGETS = ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc",
           "aarch64-apple-darwin", "x86_64-apple-darwin")
# Pinned toolchain of release builds (see docs/RELEASE_WORKFLOW.md); the
# workflow passes the same value in RUST_TOOLCHAIN and buildinfo checks it.
RUST_TOOLCHAIN = "1.97.0"
# Target directory of the second build (`--target-dir` in the workflow).
REBUILD_DIR = "target-rebuild"
DIFF_GAP, DIFF_RANGES, DIFF_BYTES = 8, 32, 64
TAG_RE = re.compile(r"v(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def validate_tag(tag, version):
    require(TAG_RE.fullmatch(tag) is not None, "invalid release tag")
    require(tag == "v" + version, "tag does not match Cargo package version")
    return tag


def package_version():
    return tomllib.loads(Path("Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]


def checkout_sha(expected):
    require(re.fullmatch(r"[0-9a-f]{40}", expected) is not None, "invalid build SHA")
    actual = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    require(actual == expected, "checkout does not match build SHA")
    return actual


def api(path, *args):
    repo = os.environ["GITHUB_REPOSITORY"]
    return json.loads(subprocess.check_output(
        ["gh", "api", f"repos/{repo}/{path}", *args], text=True))


def tag_commit(tag):
    # matching-refs returns an empty list for an absent tag; API errors are fatal.
    refs = api("git/matching-refs/tags/" + tag)
    matches = [ref["object"] for ref in refs if ref["ref"] == "refs/tags/" + tag]
    require(len(matches) <= 1, "ambiguous tag")
    if not matches:
        return None
    obj = matches[0]
    for _ in range(16):
        if obj["type"] == "commit":
            return obj["sha"]
        require(obj["type"] == "tag", "tag does not resolve to a commit")
        obj = api("git/tags/" + obj["sha"])["object"]
    raise ValueError("too many annotated tag indirections")


def check_tag_target(actual, expected, allow_missing=False):
    require(actual == expected or (actual is None and allow_missing),
            "release tag does not point to the build commit")


def reject_existing_release(releases, tag):
    # Intentionally refuse all existing releases, including identical retries.
    # This avoids silently modifying published or draft assets.
    require(not any(release["tag_name"] == tag for release in releases),
            "release already exists; refusing asset replacement")


def meta():
    sha = checkout_sha(os.environ["BUILD_SHA"])
    event = os.environ["EVENT"]
    version = package_version()
    tag = validate_tag(
        os.environ["REF_NAME"] if event == "push" else
        (os.environ.get("INPUT_TAG") or "v" + version), version)
    if event == "push" or (event == "workflow_dispatch" and os.environ.get("PUBLISH") == "true"):
        check_tag_target(tag_commit(tag), sha, allow_missing=event == "workflow_dispatch")
    with open(os.environ["GITHUB_OUTPUT"], "a", encoding="utf-8") as out:
        out.write(f"tag={tag}\nsha={sha}\n")


def archive_name(tag, target):
    require(target in TARGETS, "unknown target")
    stem = f"lojban-parse-{tag}-{target}"
    return stem + (".zip" if "windows" in target else ".tar.gz")


def expected_groups(tag):
    groups = {f"cli-{target}": {archive_name(tag, target)} for target in TARGETS}
    groups["wasm-artifacts"] = {
        f"lojban_peg_rs-{tag}-wasm32-release.wasm",
        f"lojban_peg_rs-{tag}-wasm32-size.wasm",
        "LICENSE",
        "THIRD_PARTY_NOTICES.md",
    }
    for group, names in groups.items():
        names.add(buildinfo_name(group))
    return groups


def buildinfo_name(group):
    return f"buildinfo-{group}.json"


def rebuild_targets(tag, group):
    """Released files that the same-runner rebuild must cover, mapped to the
    archive member holding the built binary (None: the file itself is built)."""
    if group == "wasm-artifacts":
        return {f"lojban_peg_rs-{tag}-wasm32-release.wasm": None,
                f"lojban_peg_rs-{tag}-wasm32-size.wasm": None}
    target = group.removeprefix("cli-")
    name = archive_name(tag, target)
    win = "windows" in target
    stem = name.removesuffix(".zip" if win else ".tar.gz")
    return {name: f"{stem}/{'lojban-parse.exe' if win else 'lojban-parse'}"}


def check_rebuild_paths(artifact, rebuilt):
    """The rebuilt copy is the same file under REBUILD_DIR instead of target.

    Passing one path twice, or a copy from the first build, would record
    `identical` without a second build."""
    parts = Path(rebuilt).parts
    require(parts.count(REBUILD_DIR) == 1 and
            tuple("target" if p == REBUILD_DIR else p for p in parts) == Path(artifact).parts,
            f"rebuilt copy is not the {REBUILD_DIR} counterpart of {artifact}: {rebuilt}")


def byte_difference(first, second):
    """Where two builds differ, or None when they are the same bytes.

    Differing bytes at most DIFF_GAP equal bytes apart share a range. Only the
    first DIFF_RANGES ranges, with DIFF_BYTES bytes of each, are listed;
    `differing_bytes` and `range_count` cover the common length of the builds."""
    if first == second:
        return None
    count, ranges = 0, []
    for i, (a, b) in enumerate(zip(first, second)):
        if a != b:
            count += 1
            if ranges and i - ranges[-1][1] <= DIFF_GAP:
                ranges[-1][1] = i + 1
            else:
                ranges.append([i, i + 1])
    return {"sizes": [len(first), len(second)], "differing_bytes": count, "range_count": len(ranges),
            "ranges": [{"offset": start, "length": end - start,
                        "first": first[start:min(end, start + DIFF_BYTES)].hex(),
                        "rebuilt": second[start:min(end, start + DIFF_BYTES)].hex()}
                       for start, end in ranges[:DIFF_RANGES]]}


def released_bytes(path, member):
    """The bytes built for a released file: the file, or one archive member."""
    path = Path(path)
    if member is None:
        return path.read_bytes()
    if path.name.endswith(".zip"):
        with zipfile.ZipFile(path) as z:
            require(member in z.namelist(), f"archive lacks {member}")
            return z.read(member)
    with tarfile.open(path) as t:
        try:
            data = t.extractfile(member)
        except KeyError:
            data = None
        require(data is not None, f"archive lacks {member}")
        return data.read()


def check_rebuilds(tag, group, info, directory):
    """Bind the recorded rebuild to the released files and the pinned toolchain."""
    targets = rebuild_targets(tag, group)
    rebuilds = info.get("same_runner_rebuild")
    require(isinstance(rebuilds, list) and
            all(isinstance(r, dict) and isinstance(r.get("released"), str) for r in rebuilds),
            f"rebuild record is malformed: {group}")
    require(sorted(r["released"] for r in rebuilds) == sorted(targets),
            f"rebuild record does not cover the released files: {group}")
    for record in rebuilds:
        name = record["released"]
        first, second = record.get("sha256"), record.get("rebuilt_sha256")
        require(record.get("member") == targets[name] and
                first == hashlib.sha256(released_bytes(Path(directory) / name, targets[name])).hexdigest(),
                f"rebuild record does not match the released file: {group}: {name}")
        require(isinstance(second, str) and re.fullmatch(r"[0-9a-f]{64}", second) is not None,
                f"rebuilt hash is malformed: {group}: {name}")
        require(record.get("identical") is (first == second),
                f"rebuild comparison is inconsistent: {group}: {name}")
        require("difference" in record and (record["difference"] is None) is record["identical"],
                f"rebuild difference is not recorded: {group}: {name}")
    tools = info.get("tools")
    rustc = tools.get("rustc", "") if isinstance(tools, dict) else ""
    require(f"release: {RUST_TOOLCHAIN}" in str(rustc).splitlines(),
            f"build record is not from the pinned toolchain: {group}")


def release_names(tag):
    """Release assets other than SHA256SUMS.txt: the artifacts and BUILD_INFO.json."""
    names = set().union(*expected_groups(tag).values())
    return {n for n in names if not n.startswith("buildinfo-")} | {"BUILD_INFO.json"}


def exact_files(directory, names):
    entries = list(directory.iterdir())
    require({p.name for p in entries} == set(names) and
            all(p.is_file() and not p.is_symlink() and p.stat().st_size > 0 for p in entries),
            f"unexpected or empty files: {directory}")


def package():
    checkout_sha(os.environ["BUILD_SHA"])
    tag = validate_tag(os.environ["TAG"], package_version())
    target = os.environ["TARGET"]
    name = archive_name(tag, target)
    win = "windows" in target
    stem = name.removesuffix(".zip" if win else ".tar.gz")
    exe = "lojban-parse.exe" if win else "lojban-parse"
    paths = {exe: Path("target") / target / "release" / exe,
             "README.md": Path("README.md"),
             "LICENSE": Path("LICENSE"),
             "THIRD_PARTY_NOTICES.md": Path("THIRD_PARTY_NOTICES.md")}
    out = Path("dist-cli")
    out.mkdir()
    archive = out / name
    write_archive(archive, stem, paths, executable=exe, epoch=source_date_epoch())
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        expected = {f"{stem}/{filename}" for filename in paths}
        if win:
            with zipfile.ZipFile(archive) as z:
                require(len(z.namelist()) == len(expected) and set(z.namelist()) == expected,
                        "unexpected ZIP members")
                z.extractall(root)
        else:
            with tarfile.open(archive) as t:
                members = t.getmembers()
                require(len(members) == len(expected) and
                        {m.name for m in members} == expected and
                        all(m.isfile() for m in members), "unexpected TAR members")
                t.extractall(root, filter="data")
        for filename, source in paths.items():
            require((root / stem / filename).read_bytes() == source.read_bytes(),
                    "archive contents differ from build")
        binary = root / stem / exe
        ok = subprocess.run([str(binary), "mi klama"], capture_output=True, text=True, timeout=30)
        require(ok.returncode == 0 and ok.stdout.startswith("VALID (8/8)"), "CLI smoke failed")
        bad = subprocess.run([str(binary), "x", "gismu"], capture_output=True, text=True, timeout=30)
        require(bad.returncode == 1 and bad.stdout.startswith("INVALID"), "CLI rejection smoke failed")


def source_date_epoch():
    """Commit time of the checkout: the fixed timestamp of archive members."""
    out = subprocess.run(["git", "log", "-1", "--format=%ct"], capture_output=True,
                         text=True, check=True).stdout.strip()
    require(out.isdigit() and int(out) >= 315532800, "unusable commit time")
    return int(out)


def write_archive(archive, stem, paths, executable, epoch):
    """Write a ZIP or tar.gz whose bytes depend only on the member contents,
    names, the executable flag and epoch (no build time, owner or umask)."""
    if archive.name.endswith(".zip"):
        stamp = time.gmtime(epoch)[:6]
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as z:
            for filename, source in paths.items():
                info = zipfile.ZipInfo(f"{stem}/{filename}", date_time=stamp)
                info.compress_type = zipfile.ZIP_DEFLATED
                info.create_system = 3
                info.external_attr = (0o100755 if filename == executable else 0o100644) << 16
                z.writestr(info, source.read_bytes())
        return
    with open(archive, "wb") as raw, \
         gzip.GzipFile(filename="", mode="wb", fileobj=raw, mtime=0) as gz, \
         tarfile.open(fileobj=gz, mode="w", format=tarfile.PAX_FORMAT) as t:
        for filename, source in paths.items():
            data = source.read_bytes()
            info = tarfile.TarInfo(f"{stem}/{filename}")
            info.size = len(data)
            info.mtime = epoch
            info.mode = 0o755 if filename == executable else 0o644
            info.uid = info.gid = 0
            info.uname = info.gname = ""
            t.addfile(info, io.BytesIO(data))


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def command_output(args):
    try:
        out = subprocess.run(args, capture_output=True, text=True, timeout=60)
    except OSError as error:
        return f"unavailable: {error.__class__.__name__}"
    return (out.stdout or out.stderr).strip()


def buildinfo(group, directory, pairs):
    """Record this job's build environment, file hashes and same-runner rebuild.

    pairs: (artifact, rebuilt) paths; the artifact is the one released, the
    rebuilt copy comes from a second build in REBUILD_DIR."""
    checkout_sha(os.environ["BUILD_SHA"])
    tag = validate_tag(os.environ["TAG"], package_version())
    require(os.environ.get("RUST_TOOLCHAIN") == RUST_TOOLCHAIN, "toolchain is not the pinned one")
    directory = Path(directory)
    name = buildinfo_name(group)
    expected = expected_groups(tag)[group] - {name}
    exact_files(directory, expected)
    rustc = command_output(["rustc", f"+{RUST_TOOLCHAIN}", "-vV"])
    require(f"release: {RUST_TOOLCHAIN}" in rustc.splitlines(), "rustc is not the pinned release")
    targets = rebuild_targets(tag, group)
    released = {hashlib.sha256(released_bytes(directory / name, member)).hexdigest(): name
                for name, member in targets.items()}
    require(len(pairs) == len(targets) == len(released), "one rebuild pair per released build")
    rebuilds = []
    for artifact, rebuilt in pairs:
        check_rebuild_paths(artifact, rebuilt)
        first, second = sha256(artifact), sha256(rebuilt)
        require(first in released, f"rebuild pair is not a released build: {artifact}")
        released_name = released.pop(first)
        rebuilds.append({"released": released_name, "member": targets[released_name],
                         "artifact": str(artifact), "sha256": first,
                         "rebuilt": str(rebuilt), "rebuilt_sha256": second,
                         "identical": first == second,
                         "difference": byte_difference(Path(artifact).read_bytes(),
                                                       Path(rebuilt).read_bytes())})
    info = {
        "group": group,
        "tag": tag,
        "sha": os.environ["BUILD_SHA"],
        "runner": {key: os.environ.get(key, "") for key in
                   ("RUNNER_OS", "RUNNER_ARCH", "ImageOS", "ImageVersion")},
        "tools": {"rustc": rustc,
                  "cargo": command_output(["cargo", f"+{RUST_TOOLCHAIN}", "-V"]),
                  "python": sys.version.split()[0],
                  "node": command_output(["node", "--version"])},
        "files": {n: sha256(directory / n) for n in sorted(expected)},
        "same_runner_rebuild": rebuilds,
    }
    (directory / name).write_text(json.dumps(info, indent=2, sort_keys=True) + "\n",
                                  encoding="utf-8")


def build_settings():
    """Inputs that select the build: lockfile, profiles and the toolchain."""
    with open("Cargo.toml", "rb") as f:
        cargo = tomllib.load(f)
    return {"rust_toolchain": RUST_TOOLCHAIN,
            "cargo_lock_sha256": sha256("Cargo.lock"),
            "profiles": cargo.get("profile", {}),
            "commands": {
                "cli": "cargo +$RUST_TOOLCHAIN build --release --locked --bin lojban-parse --target TARGET",
                "wasm32-release": "cargo +$RUST_TOOLCHAIN build --release --lib --target wasm32-unknown-unknown --locked",
                "wasm32-size": "cargo +$RUST_TOOLCHAIN build --profile wasm-size --lib --target wasm32-unknown-unknown --locked",
            }}


def merge_buildinfo(tag, sha, incoming, groups):
    """Combine the per-job records after checking each against the files received."""
    jobs = {}
    for group, names in groups.items():
        info = json.loads((incoming / group / buildinfo_name(group)).read_text(encoding="utf-8"))
        require(info.get("group") == group and info.get("tag") == tag and info.get("sha") == sha,
                f"build record does not match the release: {group}")
        listed = names - {buildinfo_name(group)}
        require(set(info.get("files", {})) == listed and
                all(info["files"][n] == sha256(incoming / group / n) for n in listed),
                f"build record hashes differ from the artifacts: {group}")
        check_rebuilds(tag, group, info, incoming / group)
        jobs[group] = info
    notices = {n: sha256(n) for n in ("LICENSE", "THIRD_PARTY_NOTICES.md")}
    require(all(jobs["wasm-artifacts"]["files"][n] == h for n, h in notices.items()),
            "released license notices differ from the checkout")
    return {"tag": tag, "sha": sha,
            "workflow": {key: os.environ.get(key, "") for key in
                         ("GITHUB_REPOSITORY", "GITHUB_WORKFLOW_REF", "GITHUB_RUN_ID",
                          "GITHUB_RUN_ATTEMPT", "GITHUB_EVENT_NAME")},
            "build": build_settings(),
            "license_notices": notices,
            "jobs": jobs}


def manifest(directory, names):
    return "".join(f"{hashlib.sha256((directory / name).read_bytes()).hexdigest()}  {name}\n"
                   for name in sorted(names))


def assemble():
    checkout_sha(os.environ["BUILD_SHA"])
    tag = validate_tag(os.environ["TAG"], package_version())
    groups = expected_groups(tag)
    incoming = Path("incoming")
    require({p.name for p in incoming.iterdir()} == set(groups), "unexpected artifact groups")
    out = Path("dist")
    out.mkdir()
    for group, names in groups.items():
        exact_files(incoming / group, names)
        for name in names - {buildinfo_name(group)}:
            shutil.copyfile(incoming / group / name, out / name)
    info = merge_buildinfo(tag, os.environ["BUILD_SHA"], incoming, groups)
    (out / "BUILD_INFO.json").write_text(json.dumps(info, indent=2, sort_keys=True) + "\n",
                                         encoding="utf-8")
    names = release_names(tag)
    exact_files(out, names)
    (out / "SHA256SUMS.txt").write_text(manifest(out, names), encoding="ascii")


def publish():
    sha = checkout_sha(os.environ["BUILD_SHA"])
    tag = validate_tag(os.environ["TAG"], package_version())
    out = Path("dist")
    names = release_names(tag)
    exact_files(out, names | {"SHA256SUMS.txt"})
    require((out / "SHA256SUMS.txt").read_text(encoding="ascii") == manifest(out, names),
            "checksum manifest mismatch")
    # Paginate rather than treating a failed release lookup as absence.
    releases = api("releases", "--paginate", "--slurp")
    reject_existing_release([release for page in releases for release in page], tag)
    actual = tag_commit(tag)
    check_tag_target(actual, sha, allow_missing=os.environ["EVENT"] == "workflow_dispatch")
    if actual is None:
        # Create the tag atomically; a competing creation is an error, not an update.
        api("git/refs", "-X", "POST", "-f", "ref=refs/tags/" + tag, "-f", "sha=" + sha)
    check_tag_target(tag_commit(tag), sha)
    subprocess.run(["gh", "release", "create", tag, "--repo", os.environ["GITHUB_REPOSITORY"],
                    "--verify-tag", "--target", sha, "--title", tag, "--generate-notes",
                    *[str(out / name) for name in sorted(names | {"SHA256SUMS.txt"})]],
                   check=True)


if __name__ == "__main__":
    if sys.argv[1] == "buildinfo":
        rest = sys.argv[4:]
        require(len(rest) % 2 == 0, "buildinfo takes artifact/rebuilt pairs")
        buildinfo(sys.argv[2], sys.argv[3], list(zip(rest[::2], rest[1::2])))
    else:
        {"meta": meta, "package": package, "assemble": assemble, "publish": publish}[sys.argv[1]]()
