"""Clean-environment smoke test of the packaged crate (#52).

Builds the crate archive with `cargo package --locked` (which also builds it
from the extracted archive), unpacks it outside the repository, and in a new
temporary Cargo project:
- compiles and runs the Rust example of docs/QUICKSTART.md against the
  packaged library (path dependency, --offline);
- installs the packaged `lojban-parse` binary and runs CLI smoke checks.
It also checks the package metadata and that LICENSE and
THIRD_PARTY_NOTICES.md are in the archive. Nothing is published.
"""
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


def quickstart_example():
    text = (ROOT / "docs/QUICKSTART.md").read_text(encoding="utf-8")
    blocks = re.findall(r"```rust\n(.*?)```", text, re.S)
    if len(blocks) != 1 or "fn main()" not in blocks[0]:
        raise RuntimeError("expected one runnable Rust example in docs/QUICKSTART.md")
    english = (ROOT / "docs/QUICKSTART.en.md").read_text(encoding="utf-8")
    code = re.findall(r"```rust\n(.*?)```", english, re.S)
    strip = lambda s: [l.split("//")[0].rstrip() for l in s.splitlines()
                       if l.split("//")[0].strip()]
    if len(code) != 1 or [re.sub(r'"[^"]*"', '""', l) for l in strip(code[0])] != \
            [re.sub(r'"[^"]*"', '""', l) for l in strip(blocks[0])]:
        raise RuntimeError("the Japanese and English quick start examples differ in code")
    return blocks[0]


def main():
    with open(ROOT / "Cargo.toml", "rb") as f:
        package = tomllib.load(f)["package"]
    for key in ("description", "license", "repository", "readme", "keywords", "categories"):
        if not package.get(key):
            raise RuntimeError(f"Cargo.toml lacks package.{key}")
    name, version = package["name"], package["version"]
    example = quickstart_example()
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
        app = temp / "app"
        (app / "src").mkdir(parents=True)
        (app / "Cargo.toml").write_text(
            '[package]\nname = "quickstart_smoke"\nversion = "0.0.0"\nedition = "2021"\n'
            '[workspace]\n\n[dependencies]\n'
            f'{name} = {{ path = {str(source)!r} }}\n', encoding="utf-8")
        (app / "src/main.rs").write_text(example, encoding="utf-8")
        out = run(["cargo", f"+{TOOLCHAIN}", "run", "--offline", "--quiet"], cwd=app,
                  stdout=subprocess.PIPE).stdout
        if "enter text @0" not in out or "exit  text @8" not in out:
            raise RuntimeError(f"unexpected quick start output:\n{out}")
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
    print(f"package smoke: {name} {version}: {len(members)} files; quick start example "
          "and installed CLI ran from the unpacked package")


if __name__ == "__main__":
    main()
