"""Compare the parser with ilmentufa camxes on external corpora (#43).

Development tool; CI does not run it (it needs external checkouts and Node).
See docs/EXTERNAL_CORPUS.md for the revisions, licenses and results.

  python3 scripts/external_diff.py --ilmentufa DIR [--camxes-py DIR] [--cll DIR]
      [--cli target/release/lojban-parse] [--details OUT.tsv] [--oracle-all]
      [--mode peg|camxes]

Steps for each corpus:
 1. Verdicts from our CLI (`--stdin`) and from ilmentufa camxes.js (Node).
 2. For the disagreements, verdicts from peg_oracle.py on grammar/lojban.peg
    (implementation conformance) and on grammar/camxes.peg (whether camxes.js
    follows its own PEG). `--oracle-all` evaluates every sentence instead.
    With `--mode camxes`, the parser runs in its camxes mode and is checked
    against camxes_mode_source() of grammar_variants.py.
 3. Each disagreement is reduced by deleting words while both verdicts stay.
 4. The reduced witness is classified: first by the grammar patches of
    grammar_variants.py (the patched grammar gives camxes's verdict on the
    full sentence), then by the word-level rules in `classify`.
The script exits 1 if a disagreement stays unclassified or an oracle disagrees.
"""
import argparse
import collections
import glob
import html
import json
import os
import pathlib
import re
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from peg_oracle import Grammar, Parser  # noqa: E402
from grammar_variants import (  # noqa: E402
    CAMXES_MODE, PATCHES, UpstreamParser, accepts, camxes_mode_source, patched_source,
    upstream_grammar)

_MODE = "peg"  # the parser mode of run_cli; set by --mode

JS_RUNNER = r"""
const camxes = require(process.argv[1]);
const lines = require('fs').readFileSync(0, 'utf8').split('\n'); lines.pop();
process.stdout.write(lines.map(t => { try { camxes.parse(t); return 'OK'; }
  catch (e) { return 'ERR'; } }).join('\n') + '\n');
"""


def run_cli(cli, texts):
    if not texts:
        return []
    out = subprocess.run([cli, "--mode", _MODE, "--stdin"], input="".join(t + "\n" for t in texts),
                         capture_output=True, text=True, check=False).stdout.splitlines()
    if len(out) != len(texts):
        raise RuntimeError("CLI output count mismatch")
    return ["OK" if o.startswith("OK") else "LIMIT" if o.startswith("LIMIT") else "FAIL"
            for o in out]


def run_js(ilmentufa, texts):
    # With no input the runner still prints one line for the empty text.
    if not texts:
        return []
    out = subprocess.run(["node", "-e", JS_RUNNER, str(pathlib.Path(ilmentufa, "camxes.js").resolve())],
                         input="".join(t + "\n" for t in texts),
                         capture_output=True, text=True, check=True).stdout.splitlines()
    if len(out) != len(texts):
        raise RuntimeError("camxes.js output count mismatch")
    return ["OK" if o == "OK" else "FAIL" for o in out]


CORPUS = ROOT / "tests/corpus/external/differences.tsv"


def load_corpus():
    """(class, ours accepted, camxes accepted, text) rows of the fixed corpus."""
    rows = []
    for line in CORPUS.read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            cls, ours, camxes, text = line.split("\t")
            rows.append((cls, ours == "1", camxes == "1", text))
    return rows


# --- corpora -----------------------------------------------------------------

def camxes_py_corpus(directory):
    data = json.load(open(pathlib.Path(directory, "test/camxes_ilmen_js.json"), encoding="utf-8"))
    return [spec["txt"] for spec in data["specs"]]


def cll_normalize(text):
    """CLL notation: ellipses, [elidable] brackets, -- and - structure marks,
    and parenthesized English notes are removed."""
    text = text.replace("…", " ")
    text = re.sub(r"\([^)]*\)", "", text)
    text = text.replace("[", "").replace("]", "")
    text = re.sub(r"--+", " ", text)
    text = re.sub(r"(^|\s)-(?=\s|$)", " ", text)
    return " ".join(text.split())


def cll_corpus(directory):
    texts = []
    for path in sorted(glob.glob(os.path.join(directory, "chapters", "*.xml"))):
        source = open(path, encoding="utf-8").read()
        for m in re.finditer(r"<jbo>(.*?)</jbo>", source, re.S):
            text = cll_normalize(html.unescape(re.sub(r"<[^>]+>", "", m.group(1))))
            if text:
                texts.append(text)
    return texts


# --- oracles (worker processes) ------------------------------------------------

_G = {}


def _init(mode="peg"):
    sys.setrecursionlimit(200000)
    source = (ROOT / "grammar/lojban.peg").read_text(encoding="utf-8")
    names = set(PATCHES)
    if mode == "camxes":
        source, names = camxes_mode_source(), names - set(CAMXES_MODE)
    _G["own"] = Grammar(source)
    _G["up"] = upstream_grammar()
    _G["patched"] = {name: Grammar(patched_source(source, [name])) for name in sorted(names)}


def _safe(fn):
    try:
        return "OK" if fn() else "FAIL"
    except RecursionError:
        return "DEPTH"


def _oracle(text):
    return (_safe(lambda: accepts(_G["own"], text)),
            _safe(lambda: accepts(_G["up"], text, "text", UpstreamParser)))


def _brivla_prefix(text):
    """A word of which our BRIVLA matches only a proper prefix (`mai` of
    `maindleis`), so the word is split where camxes keeps it whole."""
    for word in text.split():
        data = word.strip(".").encode()
        end, _ = Parser(_G["own"], data, stateful=True).rule_state("BRIVLA", 0, ())
        if 0 < end < len(data):
            return True
    return False


def _patches(text):
    return {name: _safe(lambda g=g: accepts(g, text)) for name, g in _G["patched"].items()}


# --- reduction and classification ----------------------------------------------

def reduce_all(cli, ilmentufa, texts, wants):
    """Delete words (halves first, then smaller chunks) while (ours, camxes) stays."""
    cur = [t.split() for t in texts]
    gran = [max(1, len(c) // 2) for c in cur]
    active = set(range(len(cur)))
    while active:
        cands, owner = [], []
        for i in sorted(active):
            words, g = cur[i], gran[i]
            for s in range(0, len(words), g):
                c = words[:s] + words[s + g:]
                if c:
                    cands.append(c)
                    owner.append(i)
        joined = [" ".join(c) for c in cands]
        res = (list(zip([o == "OK" for o in run_cli(cli, joined)],
                        [o == "OK" for o in run_js(ilmentufa, joined)])) if joined else [])
        hit = {}
        for i, c, r in zip(owner, cands, res):
            if i not in hit and r == wants[i]:
                hit[i] = c
        for i in list(active):
            if i in hit:
                cur[i] = hit[i]
                gran[i] = min(gran[i], max(1, len(cur[i]) // 2))
            elif gran[i] > 1:
                gran[i] = max(1, gran[i] // 2)
            else:
                active.discard(i)
    return [" ".join(c) for c in cur]


CONSONANT = "bcdfgjklmnprstvxz"
# Classes that classify() assigns when no earlier rule matches; analyse()
# checks them on the word alone.
# Neither class occurs after #81 (rising diphthongs, the rafsi endings and the
# vowel-initial fu'ivla follow upstream); they are kept to classify a regression.
FALLBACK_CLASSES = ("morph:vowel_glide", "morph:brivla_form")
VOWEL = "aeiou"


def classify(direction, witness):
    """Word-level classes for differences that no grammar patch explains.
    direction: 'ours_rejects' or 'ours_accepts'.

    The rules are tried in order and the first match wins, so a witness that
    shows several features gets the earliest class (a digit anywhere gives
    morph:digit_pa). These classes rest on the form of the words, not on a
    grammar patch; the last two (FALLBACK_CLASSES) are confirmed by analyse()."""
    norm = [w.replace(",", "").replace("h", "'").strip(".") for w in witness.lower().split()]
    flat = witness.lower().replace(",", "")
    if re.search(r"\d", witness):
        return "morph:digit_pa"
    if direction == "ours_accepts" and re.search(f"[{CONSONANT}][iu][{VOWEL}y]", flat):
        return "morph:consonant_glide"
    # The two comma classes no longer occur after #81 (a comma may precede any
    # letter, as upstream); they are kept to classify a regression.
    if re.search(r"[a-z],[a-z]", witness.lower()):
        return "morph:comma_in_word"
    if any(w.startswith(",") for w in witness.split()):
        return "morph:leading_comma"
    if "sa" in norm:
        return "erasure:sa"
    # su alone or at the start of a cmavo compound (`sure` = su re)
    if any(re.fullmatch(f"su(?:[{CONSONANT}][{VOWEL}][{VOWEL}']*)*", w) for w in norm):
        return "erasure:su_scope"
    if norm and norm[0] in ("ba'e", "za'e"):
        return "erasure:bahe"
    if len(norm) >= 2 and norm[0] == "zo" and re.fullmatch(r"y+", norm[1]):
        return "quote:zo_y"
    if "zei" in norm or "bu" in norm or any(w.endswith("bu") for w in norm):
        return "quote:zei_bu"
    if direction == "ours_rejects" and len(norm) <= 2:
        word = norm[-1]
        if re.search(f"[{VOWEL}][iu][{VOWEL}]|[{VOWEL}]{{3}}", word):
            return "morph:vowel_glide"
        return "morph:brivla_form"
    return "unclassified"


def analyse(name, texts, args, pool):
    ours = run_cli(args.cli, texts)
    js = run_js(args.ilmentufa, texts)
    pairs = collections.Counter(zip(ours, js))
    idx = (list(range(len(texts))) if args.oracle_all else
           [i for i in range(len(texts)) if ours[i] == "LIMIT" or (ours[i] == "OK") != (js[i] == "OK")])
    oracle = dict(zip(idx, pool.map(_oracle, [texts[i] for i in idx], chunksize=8)))
    impl_bad = [i for i in idx if ours[i] != "LIMIT" and oracle[i][0] != ours[i]]
    up_bad = [i for i in idx if oracle[i][1] != js[i]]
    limits = [i for i in idx if ours[i] == "LIMIT"]
    diffs = [i for i in idx if ours[i] != "LIMIT" and (ours[i] == "OK") != (js[i] == "OK")]
    wants = [(ours[i] == "OK", js[i] == "OK") for i in diffs]
    witnesses = reduce_all(args.cli, args.ilmentufa, [texts[i] for i in diffs], wants)
    # Patches are tried on the witness (one cause) and, failing that, on the
    # whole sentence.
    patch_results = list(pool.map(_patches, witnesses, chunksize=8))
    whole_results = list(pool.map(_patches, [texts[i] for i in diffs], chunksize=8))
    rows = []
    for i, w, pr, whole in zip(diffs, witnesses, patch_results, whole_results):
        direction = "ours_accepts" if ours[i] == "OK" else "ours_rejects"
        target = js[i]
        flipped = ([p for p, r in pr.items() if r == target]
                   or [p for p, r in whole.items() if r == target])
        word_cls = classify(direction, w)
        if word_cls == "quote:zo_y" or not flipped:
            cls = word_cls
        else:
            cls = "grammar:" + "+".join(flipped)
        rows.append([name, direction, cls, w, texts[i]])
    # The fallback word classes must reproduce on the word alone: `zo WORD` is
    # rejected by us and accepted by camxes. Otherwise the row stays unclassified.
    fallback = [r for r in rows if r[2] in FALLBACK_CLASSES]
    quoted = ["zo " + r[3].split()[-1] for r in fallback]
    failed = [r for r, a, b in zip(fallback, run_cli(args.cli, quoted), run_js(args.ilmentufa, quoted))
              if not (a == "FAIL" and b == "OK")]
    for r, prefix in zip(failed, pool.map(_brivla_prefix, [r[3] for r in failed])):
        r[2] = "morph:brivla_prefix" if prefix else "unclassified"
    for i in limits:
        rows.append([name, "limit", "limit:resource", "", texts[i]])
    limit_split = collections.Counter(oracle[i][0] for i in limits)
    print(f"== {name}: {len(texts)} sentences")
    print("  ours/camxes:", ", ".join(f"{a}/{b} {n}" for (a, b), n in sorted(pairs.items())))
    print(f"  oracle checked {len(idx)}; implementation mismatches {len(impl_bad)}; "
          f"upstream-PEG vs camxes.js mismatches {len(up_bad)}; resource limits {len(limits)} "
          f"(oracle: {', '.join(f'{k} {v}' for k, v in sorted(limit_split.items()))})")
    proven = sum(r[2].startswith("grammar:") for r in rows)
    print(f"  differences {len(diffs)}: grammar patch {proven}, word rules {len(diffs) - proven}")
    counts = collections.Counter((r[1], r[2]) for r in rows)
    for (direction, cls), n in sorted(counts.items(), key=lambda x: (-x[1], x[0])):
        print(f"  {n:5d} {direction:13s} {cls}")
    for i in impl_bad + up_bad:
        print("  ORACLE MISMATCH:", ours[i], js[i], oracle[i], texts[i])
    return rows, bool(impl_bad or up_bad or any(r[2] == "unclassified" for r in rows))


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--ilmentufa", required=True)
    ap.add_argument("--camxes-py")
    ap.add_argument("--cll")
    ap.add_argument("--cli", default=str(ROOT / "target/release/lojban-parse"))
    ap.add_argument("--details")
    ap.add_argument("--oracle-all", action="store_true")
    ap.add_argument("--jobs", type=int, default=os.cpu_count())
    ap.add_argument("--check-corpus", action="store_true",
                    help="check the camxes column of tests/corpus/external/differences.tsv")
    ap.add_argument("--mode", choices=("peg", "camxes"), default="peg")
    args = ap.parse_args()
    global _MODE
    _MODE = args.mode
    if args.check_corpus:
        rows = load_corpus()
        got = run_js(args.ilmentufa, [r[3] for r in rows])
        bad = [r for r, g in zip(rows, got) if (g == "OK") != r[2]]
        for r in bad:
            print("camxes verdict differs:", r)
        print(f"{len(rows)} corpus rows, {len(bad)} camxes mismatches")
        sys.exit(1 if bad else 0)
    corpora = []
    if args.camxes_py:
        corpora.append(("camxes-py", camxes_py_corpus(args.camxes_py)))
    if args.cll:
        corpora.append(("cll", cll_corpus(args.cll)))
    if not corpora:
        ap.error("give --camxes-py and/or --cll, or --check-corpus")
    failed = False
    all_rows = []
    with ProcessPoolExecutor(args.jobs, initializer=_init, initargs=(args.mode,)) as pool:
        for name, texts in corpora:
            rows, bad = analyse(name, texts, args, pool)
            all_rows += rows
            failed |= bad
    if args.details:
        with open(args.details, "w", encoding="utf-8") as f:
            f.write("corpus\tdirection\tclass\twitness\ttext\n")
            for r in all_rows:
                f.write("\t".join(r) + "\n")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
