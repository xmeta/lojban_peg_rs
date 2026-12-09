"""Embed a built lojban_peg_rs Wasm, web/parser-worker.js and web/playground.css into one offline HTML file.

Usage:
    cargo build --release --lib --target wasm32-unknown-unknown --locked
    python3 scripts/build_playground.py [--wasm PATH] [--out PATH]

The generated file works from file:// without an HTTP server or any external
request; parsing runs in a Blob Worker created from the embedded
web/parser-worker.js. The template itself loads playground.css,
parser-worker.js and ../target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm
over HTTP.
"""
import argparse
import base64
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[1]
PLACEHOLDER = '"__LOJBAN_WASM_B64__"'
WORKER_PLACEHOLDER = '"__LOJBAN_WORKER_SRC__"'
CSS_LINK = '<link rel="stylesheet" href="playground.css" />'


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--wasm", type=pathlib.Path,
                        default=ROOT / "target/wasm32-unknown-unknown/release/lojban_peg_rs.wasm")
    parser.add_argument("--template", type=pathlib.Path, default=ROOT / "web/playground.html")
    parser.add_argument("--worker", type=pathlib.Path, default=ROOT / "web/parser-worker.js")
    parser.add_argument("--css", type=pathlib.Path, default=ROOT / "web/playground.css")
    parser.add_argument("--out", type=pathlib.Path,
                        default=ROOT / "target/playground/lojban_peg_playground.html")
    args = parser.parse_args()

    wasm = args.wasm.read_bytes()
    if wasm[:4] != b"\0asm":
        raise SystemExit(f"{args.wasm} is not a WebAssembly module")
    template = args.template.read_text(encoding="utf-8")
    if template.count(PLACEHOLDER) != 1:
        raise SystemExit(f"{args.template} must contain {PLACEHOLDER} exactly once")
    if template.count(WORKER_PLACEHOLDER) != 1:
        raise SystemExit(f"{args.template} must contain {WORKER_PLACEHOLDER} exactly once")
    if template.count(CSS_LINK) != 1:
        raise SystemExit(f"{args.template} must contain {CSS_LINK} exactly once")
    css = args.css.read_text(encoding="utf-8")
    if "</style" in css.lower():
        raise SystemExit(f"{args.css} must not contain </style>")
    # A JSON string is a valid JS string literal; "<\/" keeps "</script>" out of the page.
    worker = json.dumps(args.worker.read_text(encoding="utf-8")).replace("</", "<\\/")
    html = template.replace(WORKER_PLACEHOLDER, worker)
    html = html.replace(PLACEHOLDER, '"' + base64.b64encode(wasm).decode("ascii") + '"')
    html = html.replace(CSS_LINK, "<style>\n" + css + "\n</style>")
    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_text(html, encoding="utf-8")
    print(f"{args.out} ({len(wasm):,} byte Wasm embedded, {len(html.encode()):,} bytes total)")


if __name__ == "__main__":
    main()
