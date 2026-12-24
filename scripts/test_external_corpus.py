"""CI check of the fixed external-difference corpus (#43).

For every row of tests/corpus/external/differences.tsv:
- peg_oracle.py on grammar/camxes.peg gives the camxes verdict (#96);
- the Rust parser and peg_oracle.py on grammar/lojban.peg give our verdict;
- a "grammar:NAME" row gets the camxes verdict from the grammar patched
  with NAME (and every patch has a row), so the attribution stays true;
- the parser's camxes mode gives the camxes verdict on "agree" rows and on the
  "grammar:NAME" rows it follows (CAMXES_MODE, #96), and the peg verdict on the
  other difference rows;
- any other difference row is put in its class by external_diff.classify;
  for the fallback classes our grammar also rejects `zo WORD`, and a
  morph:brivla_prefix row has a word whose BRIVLA match is a proper prefix.
camxes.js itself needs ilmentufa and Node; see external_diff.py --check-corpus.
"""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from audit_text_peg import run_rust  # noqa: E402
from external_diff import FALLBACK_CLASSES, classify, load_corpus  # noqa: E402
from grammar_variants import (  # noqa: E402
    CAMXES_MODE, PATCHES, UpstreamParser, accepts, patched_source, upstream_grammar)
from peg_oracle import Grammar, Parser  # noqa: E402


def main():
    sys.setrecursionlimit(100000)
    rows = load_corpus()
    source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    own = Grammar(source)
    camxes_grammar = upstream_grammar()
    patched = {name: Grammar(patched_source(source, [name])) for name in PATCHES}
    rust = run_rust([text.encode() for _, _, _, text in rows])
    rust_camxes = run_rust([text.encode() for _, _, _, text in rows], "Camxes")
    errors = []
    used = set()
    for (cls, ours, camxes, text), out, mode_out in zip(rows, rust, rust_camxes):
        if (int(out[0]) == len(text.encode())) != ours:
            errors.append(f"Rust verdict differs: {text!r}")
        if accepts(camxes_grammar, text, "text", UpstreamParser) != camxes:
            errors.append(f"camxes.peg verdict differs: {text!r}")
        if accepts(own, text) != ours:
            errors.append(f"oracle verdict differs: {text!r}")
        followed = cls == "agree" or cls.removeprefix("grammar:") in CAMXES_MODE
        expected = camxes if followed else ours
        if (int(mode_out[0]) == len(text.encode())) != expected:
            errors.append(f"camxes mode verdict differs: {text!r}")
        if cls == "agree":
            if ours != camxes:
                errors.append(f"agree row with different verdicts: {text!r}")
            continue
        if ours == camxes:
            errors.append(f"difference row with equal verdicts: {text!r}")
        if cls.startswith("grammar:"):
            name = cls.split(":", 1)[1]
            used.add(name)
            if accepts(patched[name], text) != camxes:
                errors.append(f"patch {name} does not give the camxes verdict: {text!r}")
        elif cls == "morph:brivla_prefix":
            ends = [(Parser(own, w.strip(".").encode(), stateful=True).rule_state("BRIVLA", 0, ())[0],
                     len(w.strip(".").encode())) for w in text.split()]
            if not any(0 < end < n for end, n in ends):
                errors.append(f"no word with a BRIVLA prefix: {text!r}")
        else:
            got = classify("ours_accepts" if ours else "ours_rejects", text)
            if got != cls:
                errors.append(f"class {got} instead of {cls}: {text!r}")
            if cls in FALLBACK_CLASSES and accepts(own, "zo " + text.split()[-1]):
                errors.append(f"zo WORD is accepted for a word class: {text!r}")
    for name in sorted(set(PATCHES) - used):
        errors.append(f"patch {name} has no corpus row")
    for e in errors:
        print(e)
    print(f"{len(rows)} rows, {len(PATCHES)} patches, {len(errors)} errors")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
