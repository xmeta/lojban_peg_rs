"""Known grammar differences from upstream camxes.peg, as text patches (#43).

`grammar/lojban.peg` derives from ilmentufa camxes.peg but was restructured.
Each entry of PATCHES restores one upstream construction in our grammar. A
difference against camxes is attributed to a patch when evaluating the
patched grammar with `peg_oracle.py` turns our verdict into camxes's.
The patches are evidence for the classification only; production code
does not use them.

`upstream_grammar` loads an ilmentufa camxes.peg checkout for the same
oracle, and `UpstreamParser` evaluates its ZOI annotations the way
camxes.pegjs does (exact comparison after removing spaces and periods).
"""
import re

from peg_oracle import FAIL, Grammar, Parser

# name: (description, [(old, new), ...]); each old text occurs once.
PATCHES = {
    "intro_si": (
        "A text may start with SI that erases nothing (upstream intro_si_clause).",
        [("intro_null      <- initial_spaces? su_clause*",
          "intro_null      <- initial_spaces? su_clause* si_clause? (spaces? SI spaces?)*")]),
    "fragment_order": (
        "fragment tries prenex and terms before ek/gihek/quantifier/NA "
        "(upstream order), so `ro da` and `naku` are fragments.",
        [("""fragment        <- ek free*
                 / gihek free*
                 / quantifier
                 / NA_clause !JA_clause free*
                 / terms VAU_elidable? free*
                 / prenex""",
          """fragment        <- prenex
                 / terms VAU_elidable? free*
                 / ek free*
                 / gihek free*
                 / quantifier
                 / NA_clause !JA_clause free*""")]),
    "y_only_text": (
        "Hesitation `y` may stand in the leading spaces (upstream initial_spaces).",
        [("initial_spaces  <- (comma* space_char)+",
          "initial_spaces  <- (comma* space_char / !ybu y+ !h !nucleus)+")]),
    "niho_only": (
        "NIhO may end a text without a following paragraph (upstream paragraphs?).",
        [("                 / NIhO_clause+ free* su_clause* paragraphs\n",
          "                 / NIhO_clause+ free* su_clause* paragraphs?\n")]),
    "eof_comma": (
        "Commas may precede the end of input (upstream EOF <- comma* !.).",
        [("EOF             <- !.", "EOF             <- comma* !.")]),
    "tag_selbri": (
        "A tag followed by a selbri is not a term (upstream tag !(!tag selbri)).",
        [("                 / !gek (tag / FA_clause free*) (sumti / KU_elidable? free*)",
          "                 / !gek (tag !(!tag selbri) / FA_clause free*) (sumti / KU_elidable? free*)")]),
    "gek_termset": (
        "gek may connect terms directly (upstream gek_termset).",
        [("termset         <- NUhI_clause free* gek terms",
          "terms_gik_terms <- term (gik / terms_gik_terms) term\n"
          "termset         <- gek terms_gik_terms\n"
          "                 / NUhI_clause free* gek terms")]),
}


def patched_source(source, names):
    for name in names:
        for old, new in PATCHES[name][1]:
            if source.count(old) != 1:
                raise ValueError(f"patch {name} no longer applies: {old[:40]!r}")
            source = source.replace(old, new)
    return source


def upstream_grammar(path):
    """camxes.peg for peg_oracle: AST-only annotations dropped, `""` rewritten."""
    source = open(path, encoding="utf-8").read()
    source = source.replace(
        'rp_expression_tail <- rp_expression operator rp_expression_tail / ""',
        "rp_expression_tail <- (rp_expression operator rp_expression_tail)?")
    source = re.sub(r"#:\s*(LR2|LR|JOIN|LEAF)\b[^\n]*", "", source)
    return Grammar(source)


_SPACE = re.compile(rb"[.\t\n\r?! ]")


class UpstreamParser(Parser):
    """ZOI as in camxes.pegjs: zoi_open pushes its span, zoi_word fails when
    its span equals the top, zoi_close succeeds (and pops) when it does. The
    compared spans have spaces and periods removed; no case or h folding.
    Unlike camxes.js's global stack, the stack is part of the memo key."""

    def rule_state(self, name, pos, stack):
        annotation = self.grammar.annotations.get(name)
        if annotation not in ("PUSH", "PEEK-DIFF", "POP-EQ"):
            return super().rule_state(name, pos, stack)
        key = (name, pos, stack)
        if key not in self.memo:
            self.memo[key] = self._annotated(annotation, name, pos, stack)
        return self.memo[key]

    def _annotated(self, annotation, name, pos, stack):
        end, state = self.eval(self.grammar.rules[name], pos, stack)
        if end == FAIL:
            return FAIL, stack
        if annotation == "PUSH":
            return end, state + (self.value[pos:end],)
        word = _SPACE.sub(b"", self.value[pos:end])
        top = state[-1] if state else None
        if annotation == "PEEK-DIFF":
            return (FAIL, stack) if top == word else (end, state)
        return (end, state[:-1]) if top == word else (FAIL, stack)


def accepts(grammar, text, start="lojban_text", parser=Parser):
    data = text.encode("utf-8")
    end, _ = parser(grammar, data, stateful=True).rule_state(start, 0, ())
    return end == len(data)
