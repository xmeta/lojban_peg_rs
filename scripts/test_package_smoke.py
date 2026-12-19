"""Clean-environment smoke test of the packaged crate (#52).

Builds the crate archive with `cargo package --locked` (which also builds it
from the extracted archive), unpacks it outside the repository, and in a new
temporary Cargo project:
- compiles and runs each Rust example of docs/QUICKSTART.md against the
  packaged library and against the tag or revision that its marked
  dependency pins (`<!-- quickstart: tag=... -->`, extracted with git
  archive), both as path dependencies with --offline;
- installs the packaged `lojban-parse` binary and runs CLI smoke checks.
It also checks the package metadata and that LICENSE and
THIRD_PARTY_NOTICES.md are in the archive. Nothing is published.
"""
import io
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOLCHAIN = sys.argv[1] if len(sys.argv) > 1 else "stable"


def run(args, **kwargs):
    return subprocess.run(args, check=True, text=True, **kwargs)


EXAMPLE = re.compile(
    r"<!-- quickstart: (tag|rev)=([0-9A-Za-z._-]+) -->\n```toml\n(.*?)```\s*```rust\n(.*?)```", re.S)


def examples(path):
    """(kind, ref, toml, rust) for each marked example in a quick start file."""
    text = path.read_text(encoding="utf-8")
    found = EXAMPLE.findall(text)
    if len(found) != len(re.findall(r"```rust\n", text)):
        raise RuntimeError(f"every Rust example in {path.name} needs a quickstart marker")
    for kind, ref, toml, rust in found:
        if f'{kind} = "{ref}"' not in toml:
            raise RuntimeError(f"{path.name}: the dependency does not pin {kind} {ref}")
        if "fn main()" not in rust:
            raise RuntimeError(f"{path.name}: example for {ref} is not runnable")
    return found


def quickstart_examples():
    """The marked examples of docs/QUICKSTART.md, checked against the English page."""
    japanese = examples(ROOT / "docs/QUICKSTART.md")
    english = examples(ROOT / "docs/QUICKSTART.en.md")
    strip = lambda s: [re.sub(r'"[^"]*"', '""', l.split("//")[0].rstrip())
                       for l in s.splitlines() if l.split("//")[0].strip()]
    if not japanese or [(k, r, t) for k, r, t, _ in japanese] != \
            [(k, r, t) for k, r, t, _ in english] or \
            [strip(c) for *_, c in japanese] != [strip(c) for *_, c in english]:
        raise RuntimeError("the Japanese and English quick start examples differ in code")
    if japanese[0][:2] != ("tag", released_tag()):
        raise RuntimeError("the first quick start example must pin the latest release tag")
    return [(ref, rust) for _, ref, _, rust in japanese]


def released_tag():
    text = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    return "v" + re.search(r"^## \[(\d+\.\d+\.\d+)\]", text, re.M).group(1)


def run_example(source, example, directory, name):
    """Build and run one example against the crate at `source` (offline)."""
    app = directory
    (app / "src").mkdir(parents=True)
    (app / "Cargo.toml").write_text(
        '[package]\nname = "quickstart_smoke"\nversion = "0.0.0"\nedition = "2021"\n'
        '[workspace]\n\n[dependencies]\n'
        f'{name} = {{ path = {str(source)!r} }}\n', encoding="utf-8")
    (app / "src/main.rs").write_text(example, encoding="utf-8")
    return run(["cargo", f"+{TOOLCHAIN}", "run", "--offline", "--quiet"], cwd=app,
               stdout=subprocess.PIPE).stdout


def ref_source(ref, directory):
    """Extract the tree of `ref` (a tag or commit) with git archive."""
    directory.mkdir()
    archive = subprocess.run(["git", "archive", "--format=tar", ref], cwd=ROOT,
                             stdout=subprocess.PIPE, check=True).stdout
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        tar.extractall(directory, filter="data")
    return directory


def main():
    with open(ROOT / "Cargo.toml", "rb") as f:
        package = tomllib.load(f)["package"]
    for key in ("description", "license", "repository", "readme", "keywords", "categories"):
        if not package.get(key):
            raise RuntimeError(f"Cargo.toml lacks package.{key}")
    name, version = package["name"], package["version"]
    quickstart = quickstart_examples()
    with tempfile.TemporaryDirectory() as temp:
        temp = pathlib.Path(temp)
        target = temp / "package-target"
        run(["cargo", f"+{TOOLCHAIN}", "package", "--locked", "--allow-dirty",
             "--target-dir", str(target)],
            cwd=ROOT)
        crate = target / "package" / f"{name}-{version}.crate"
        with tarfile.open(crate) as archive:
            members = {m.name.split("/", 1)[1] for m in archive.getmembers() if "/" in m.name}
            for required in ("LICENSE", "THIRD_PARTY_NOTICES.md", "README.md", "Cargo.toml",
                             "Cargo.lock", "src/lib.rs", "grammar/lojban.peg"):
                if required not in members:
                    raise RuntimeError(f"package lacks {required}")
            archive.extractall(temp / "unpacked", filter="data")
        source = temp / "unpacked" / f"{name}-{version}"
        for number, (ref, example) in enumerate(quickstart):
            # Against the package built from HEAD, and against the tag or
            # revision that the quick start tells users to depend on.
            for label, crate_source in (("package", source),
                                        (ref, ref_source(ref, temp / f"ref{number}"))):
                out = run_example(crate_source, example, temp / f"app{number}-{label}", name)
                if number == 0 and ("enter text @0" not in out or "exit  text @8" not in out):
                    raise RuntimeError(f"unexpected quick start output ({label}):\n{out}")
                if number > 0 and not out.strip():
                    raise RuntimeError(f"no quick start output ({label})")
        root = temp / "install"
        run(["cargo", f"+{TOOLCHAIN}", "install", "--offline", "--locked", "--quiet",
             "--path", str(source), "--root", str(root), "--target-dir", str(temp / "it")])
        exe = root / "bin" / ("lojban-parse.exe" if sys.platform == "win32" else "lojban-parse")
        ok = subprocess.run([str(exe), "mi klama"], capture_output=True, text=True)
        bad = subprocess.run([str(exe), "x", "gismu"], capture_output=True, text=True)
        if ok.returncode != 0 or not ok.stdout.startswith("VALID (8/8)") or \
                bad.returncode != 1 or not bad.stdout.startswith("INVALID"):
            raise RuntimeError("CLI smoke failed")
        shutil.rmtree(target, ignore_errors=True)
    refs = ", ".join(ref[:12] for ref, _ in quickstart)
    print(f"package smoke: {name} {version}: {len(members)} files; {len(quickstart)} quick start "
          f"examples ran from the unpacked package and from their pinned sources ({refs}); "
          "installed CLI ran")


if __name__ == "__main__":
    main()
