"""Release policy; PR runs build and assemble but never publish."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import zipfile

TARGETS = ("x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc",
           "aarch64-apple-darwin", "x86_64-apple-darwin")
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
    return groups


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
    if win:
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as z:
            for filename, source in paths.items():
                z.write(source, f"{stem}/{filename}")
    else:
        with tarfile.open(archive, "w:gz") as t:
            for filename, source in paths.items():
                t.add(source, f"{stem}/{filename}", recursive=False)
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
        for name in names:
            shutil.copyfile(incoming / group / name, out / name)
    names = set().union(*groups.values())
    exact_files(out, names)
    (out / "SHA256SUMS.txt").write_text(manifest(out, names), encoding="ascii")


def publish():
    sha = checkout_sha(os.environ["BUILD_SHA"])
    tag = validate_tag(os.environ["TAG"], package_version())
    out = Path("dist")
    names = set().union(*expected_groups(tag).values())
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
    {"meta": meta, "package": package, "assemble": assemble, "publish": publish}[sys.argv[1]]()
