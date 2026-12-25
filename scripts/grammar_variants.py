"""Known grammar differences from upstream camxes.peg, as text patches (#43).

`grammar/lojban.peg` derives from ilmentufa camxes.peg but was restructured.
Each entry of PATCHES restores one upstream construction in our grammar. A
difference against camxes is attributed to a patch when evaluating the
patched grammar with `peg_oracle.py` turns our verdict into camxes's.
The patches are evidence for the classification only; production code
does not use them.

`upstream_grammar` loads `grammar/camxes.peg`, the unmodified upstream file
that is normative for the camxes mode (#96), for the same oracle, and
`UpstreamParser` evaluates its ZOI annotations the way camxes.pegjs does
(exact comparison after removing spaces and periods).
"""
import pathlib
import re

from peg_oracle import FAIL, Grammar, Parser

CAMXES_PEG = pathlib.Path(__file__).resolve().parents[1] / "grammar/camxes.peg"

# name: (description, [(old, new), ...]); each old text occurs once.
PATCHES = {
    "intro_si_erasure": (
        "A text may start with words that SI erases and then SI that erases "
        "nothing (upstream intro_si_clause <- si_clause? SI_clause*).",
        [("su_clause* (SI spaces?)*\n",
          "su_clause* si_clause? (SI spaces?)*\n")]),
    "eof_comma": (
        "Commas may precede the end of input (upstream EOF <- comma* !.).",
        [("EOF             <- !.", "EOF             <- comma* !.")]),
    "tag_selbri": (
        "A tag followed by a selbri is not a term, except after CEhE, GOI, BE, "
        "BEI and in a gek_termset (upstream term_1 has tag !(!tag selbri), "
        "nonabs_term does not). Nothing else in term can match at a tag, so the "
        "first term of terms_2 fails as a whole.",
        [("terms_2         <- term (", "terms_2         <- !(!sumti !gek tag !tag selbri) term (")]),
    "gek_termset": (
        "gek may connect terms directly (upstream gek_termset).",
        [("termset         <- NUhI_clause free* gek terms",
          "terms_gik_terms <- term (gik / terms_gik_terms) term\n"
          "termset         <- gek terms_gik_terms\n"
          "                 / NUhI_clause free* gek terms")]),
    "digit_pa": (
        "An Arabic digit is a PA and may stand in a cmevla (upstream digit).",
        [("cmavo_form      <- !h !cluster onset? (nucleus h)* (!stressed nucleus / nucleus !cluster) / y+",
          "digit           <- comma* [0123456789] !h !nucleus\n"
          "cmavo_form      <- !h !cluster onset? (nucleus h)* (!stressed nucleus / nucleus !cluster) / y+ / digit"),
         ("                / consonant !pause !h\n",
          "                / consonant !pause !h\n"
          "                / digit\n"),
         (" / z e / b i / s o ) &post_word", " / z e / b i / s o / digit ) &post_word")]),
    "consonant_glide": (
        "No glide directly follows a consonant (upstream !glide in every "
        "consonant letter; initial_pair needs none, since a vowel or !glide "
        "follows it everywhere).",
        [("(voiced / unvoiced / syllabic)\n", "(voiced / unvoiced / syllabic) !glide\n")]),
    "zo_y": (
        "ZO skips hesitation (y) like a space, so it quotes the word after it "
        "(upstream ZO_pre <- pre_clause ZO spaces? any_word spaces?). Spaces "
        "never start with y (upstream spaces <- !Y initial_spaces): `zoyy` "
        "quotes yy.",
        [("spaces          <- (initial_spaces / Y_clause)+",
          "spaces          <- initial_spaces (initial_spaces / Y_clause)*"),
         ("ZO_clause       <- pre_clause ZO initial_spaces? any_word",
          "ZO_clause       <- pre_clause ZO spaces? any_word"),
         ("quote_word      <- ZO initial_spaces? any_word",
          "quote_word      <- ZO spaces? any_word")]),
    "zei_word": (
        "ZEI takes any single word on its right, even ZEI or a quoting word "
        "(upstream zei_tail <- (ZEI_clause any_word)+). SI, SA and FAhO "
        "never start a ZEI or BU compound (upstream pre_zei_bu), and FAhO ends "
        "the text before ZEI and BU (upstream FAhO_clause has no post_clause). "
        "SU before ZEI or BU is an ordinary word (upstream !SU_clause, whose "
        "post_clause rejects ZEI and BU).",
        [("(ZEI spaces? (quote_word / !ZEI !ZO !ZOI !LOhU any_word))+", "(ZEI spaces? any_word)+"),
         ("zei_base        <- quote_word / !ZEI !BU ",
          "zei_base        <- quote_word / !ZEI !BU !SI !SA !FAhO "),
         ("erasable_clause <- !SI !SU (", "erasable_clause <- !SI !(SU post_clause) ("),
         ("FAhO_clause     <- pre_clause FAhO post_clause",
          "FAhO_clause     <- pre_clause FAhO spaces?")]),
    "y_bu": (
        "Hesitation (y) before BU is the letter name y, never a space (upstream "
        "initial_spaces has !ybu Y, ybu <- Y space_char* BU). The letter name is "
        "one word, BU included (upstream BY <- &cmavo (ybu / ...)).",
        [("Y_clause        <- y+ !h !BU &pause", "Y_clause        <- y+ !h !(space_char* BU) &pause"),
         ("any_word        <- (lojban_word ", "any_word        <- (ybu / lojban_word "),
         ("ybu             <- Y_clause BU_clause", "ybu             <- y+ !h space_char* BU")]),
    "operator_bo": (
        "BO never joins mekso operators (upstream operator_1 tries operator_2 "
        "alone before the alternative with BO, so that one never succeeds).",
        [("operator_1      <- operator_2 ((jek / joik) stag? BO_clause free* operator_1)?",
          "operator_1      <- operator_2")]),
}

# The differences that the parser's camxes mode follows so far (#96). Until it
# follows all of them, the mode is specified by `camxes_mode_source`, not by
# grammar/camxes.peg.
CAMXES_MODE = ("digit_pa", "consonant_glide", "eof_comma", "intro_si_erasure",
               "tag_selbri", "gek_termset", "zo_y", "zei_word",
               "y_bu")


def camxes_mode_source():
    """The grammar that the parser's camxes mode implements."""
    source = (CAMXES_PEG.parent / "lojban.peg").read_text(encoding="utf-8")
    return patched_source(source, CAMXES_MODE)


def patched_source(source, names):
    for name in names:
        for old, new in PATCHES[name][1]:
            if source.count(old) != 1:
                raise ValueError(f"patch {name} no longer applies: {old[:40]!r}")
            source = source.replace(old, new)
    return source


_RP_TAIL = 'rp_expression_tail <- rp_expression operator rp_expression_tail / ""'


def upstream_grammar(path=CAMXES_PEG):
    """camxes.peg for peg_oracle: AST-only annotations dropped, `""` rewritten."""
    source = open(path, encoding="utf-8").read()
    if source.count(_RP_TAIL) != 1:
        raise ValueError("camxes.peg: the rp_expression_tail rewrite no longer applies")
    source = source.replace(
        _RP_TAIL, "rp_expression_tail <- (rp_expression operator rp_expression_tail)?")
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
