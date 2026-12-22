"""Generate byte flags and consonant pair masks from the PEG grammar.

This restricted lowering is independent of peg_oracle. It validates the
expression shapes on which the hand-written fast paths depend. It generates
raw lexical membership, not the enclosing contextual PEG predicates.
"""
import argparse
import pathlib
import re
from peg_source import preprocess

ROOT = pathlib.Path(__file__).resolve().parents[1]
GRAMMAR = ROOT / "grammar/lojban.peg"
OUTPUT = ROOT / "src/phonology_generated.rs"
LETTERS = "abcdefgijklmnoprstuvxz"

def definitions(source):
    clean, _ = preprocess(source)
    headers = list(re.finditer(r"(?m)^\s*([A-Za-z_]\w*)\s*<-", clean))
    rules = {}
    for i, match in enumerate(headers):
        name = match.group(1)
        if name in rules:
            raise ValueError(f"duplicate rule {name}")
        end = headers[i+1].start() if i+1 < len(headers) else len(clean)
        rules[name] = " ".join(clean[match.end():end].split())
    return rules

def byte_class(expr):
    if not re.fullmatch(r"\[(?:\\.|[^\]\\])*\]", expr):
        raise ValueError(f"expected a byte class, got {expr!r}")
    raw = expr[1:-1]
    result = set()
    i = 0
    while i < len(raw):
        c = raw[i]
        i += 1
        if c == "\\":
            escape = raw[i:i+1]
            i += 1
            if escape == "u":
                digits = raw[i:i+4]
                if not re.fullmatch(r"[0-9A-Fa-f]{4}", digits):
                    raise ValueError(f"bad unicode escape in {expr}")
                c = chr(int(digits, 16))
                i += 4
            elif escape in ("t", "n", "r"):
                c = {"t": "\t", "n": "\n", "r": "\r"}[escape]
            else:
                raise ValueError(f"unsupported escape {escape!r}")
        elif c in "-^":
            raise ValueError(f"unsupported class operator: {expr}")
        if ord(c) > 255:
            raise ValueError(f"non-byte class: {expr}")
        result.add(ord(c))
    if not result:
        raise ValueError("empty byte class")
    return result

def derive(source):
    rules = definitions(source)
    def shape(name, pattern):
        match = re.fullmatch(pattern, rules[name])
        if not match:
            raise ValueError(f"unsupported optimized shape for {name}: {rules[name]}")
        return match

    # Fast paths rely on literal ASCII letter aliases and these contextual
    # predicates. A change requires revisiting the specialized recognizers.
    # Every letter rule is `comma* [xX]` (#81): the Rust recognizers skip
    # the commas before each letter (tables::skip_commas).
    def letter_class(name, pattern=r"comma\* (\[[^]]+\])"):
        return byte_class(shape(name, pattern).group(1))
    letters = {}
    for c in LETTERS:
        chars = letter_class(c)
        if chars != {ord(c), ord(c.upper())}:
            raise ValueError(f"unsupported letter aliases: {c}")
        letters[c] = chars
    y = letter_class("y", r"comma\* (\[[^]]+\]) !\(!y nucleus\)")
    h = letter_class("h", r"comma\* (\[[^]]+\]) &nucleus")
    if y != {ord("y"), ord("Y")} or h != set(b"'hH"):
        raise ValueError("update the specialized y/h recognizers before changing aliases")
    vowel_names = shape("vowel", r"\(([^()]*)\) !nucleus").group(1)
    def union(expr):
        names = [part.strip() for part in expr.split("/")]
        if any(name not in letters for name in names):
            raise ValueError(f"unsupported letter union: {expr}")
        return set().union(*(letters[name] for name in names))
    vowels = union(vowel_names)
    voiced, unvoiced, syllabic = (union(rules[name]) for name in ("voiced", "unvoiced", "syllabic"))
    stressed = letter_class("stressed")
    spaces = byte_class(rules["space_char"])
    if vowels != set(b"aeiouAEIOU") or stressed != set(b"AEIOU"):
        raise ValueError("update specialized vowel/stress fast paths before changing aliases")
    consonants = voiced | unvoiced | syllabic
    if consonants != set(b"bcdfgjklmnprstvxzBCDFGJKLMNPRSTVXZ") or (
        voiced & unvoiced or voiced & syllabic or unvoiced & syllabic
    ):
        raise ValueError("unsupported consonant partition")
    if spaces & (consonants | vowels | y | h | {ord(",")}):
        raise ValueError("space class overlaps the lexical alphabet")
    if byte_class(rules["comma"]) != {ord(",")}:
        raise ValueError("unsupported comma aliases")
    shape("consonant", r"!forbidden_triple !forbidden_pair \(voiced / unvoiced / syllabic\)")
    shape("onset", r"h / glide / initial / !consonant !glide")
    shape("y_or_h", r"y / h")
    # These are not lowered here. Reject changes to their specialized
    # contracts instead of silently leaving hard-coded Rust out of sync.
    shape("forbidden_triple", r"n d j / n d z / n t c / n t s")
    shape("sibilant", r"c / s / j / z")
    flags = [0] * 256
    for bit, chars in ((1, voiced), (2, unvoiced), (4, syllabic), (8, vowels),
                       (16, y), (32, h), (64, spaces), (128, stressed)):
        for b in chars:
            flags[b] |= bit

    atoms = dict(letters, voiced=voiced, unvoiced=unvoiced, syllabic=syllabic)
    def pair_mask(expr):
        mask = [0] * 32
        for alt in expr.split("/"):
            names = alt.split()
            if len(names) != 2 or any(name not in atoms for name in names):
                raise ValueError(f"unsupported pair alternative: {alt}")
            a, b = (atoms[name] for name in names)
            if not (a | b) <= consonants:
                raise ValueError(f"pair contains non-consonant: {alt}")
            for x in a:
                for y in b:
                    mask[x & 31] |= 1 << (y & 31)
        return mask

    initial = shape("initial_pair", r"\(([^()]*)\) !consonant").group(1)
    return {"CHAR_FLAGS": flags,
            "FORBIDDEN_PAIR_MASK": pair_mask(rules["forbidden_pair"]),
            "INITIAL_PAIR_MASK": pair_mask(initial)}

def render(source):
    tables = derive(source)
    lines = ["// @generated by scripts/generate_phonology.py; do not edit."]
    for name, data in tables.items():
        typ, width, cols = ("u8", 2, 16) if name == "CHAR_FLAGS" else ("u32", 8, 8)
        lines.extend(["#[rustfmt::skip]", f"pub(crate) const {name}: [{typ}; {len(data)}] = ["])
        for i in range(0, len(data), cols):
            lines.append("    " + ", ".join(f"0x{x:0{width}X}" for x in data[i:i+cols]) + ",")
        lines.extend(["];", ""])
    # Keep precisely the original table formatting.
    return "\n".join(lines[:1]) + "\n" + "\n".join(lines[1:])

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    result = render(GRAMMAR.read_text(encoding="utf-8"))
    if args.check:
        if OUTPUT.read_text(encoding="utf-8") != result:
            raise SystemExit("generated phonology tables are stale; run python3 scripts/generate_phonology.py")
    else:
        OUTPUT.write_text(result, encoding="utf-8")
    print("Generated phonology tables: 256 byte flags, 32 forbidden masks, 32 initial masks")

if __name__ == "__main__":
    main()
