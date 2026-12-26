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
    "erasure": (  # the AST has one childless node for each erased part
        "SA, SI and SU as upstream. SA restarts a particular construct (upstream "
        "term_sa, sentence_sa, ...) and the words from that construct to SA are "
        "erased; SI erases the word before it, SA included; SU erases back to "
        "NIhO, LU, TUhE or TO. A paragraph may consist of NIhO alone, and the "
        "statement after I_clause BO and the text in TUhE may be missing.",
        [("# AST atomic rules: any_word,",
          "# AST atomic rules: sa_clause, si_clause, su_clause, any_word,"),
         ("sa_clause       <- ( &BRIVLA sa_word+ SA spaces? &BRIVLA\n"
          "                   / &CMEVLA sa_word+ SA spaces? &CMEVLA\n"
          "                   / &LE     sa_word+ SA spaces? &LE\n"
          "                   / &LA     sa_word+ SA spaces? &LA\n"
          "                   / &KOhA   sa_word+ SA spaces? &KOhA\n"
          "                   / &I      sa_word+ SA spaces? &I\n"
          "                   / &NIhO   sa_word+ SA spaces? &NIhO\n"
          "                   / &NU     sa_word+ SA spaces? &NU\n"
          "                   / &NOI    sa_word+ SA spaces? &NOI\n"
          "                   / &GOI    sa_word+ SA spaces? &GOI\n"
          "                   / &FA     sa_word+ SA spaces? &FA\n"
          "                   / &PU     sa_word+ SA spaces? &PU\n"
          "                   / &BAI    sa_word+ SA spaces? &BAI\n"
          "                   / &A      sa_word+ SA spaces? &A\n"
          "                   / &JA     sa_word+ SA spaces? &JA\n"
          "                   / &GIhA   sa_word+ SA spaces? &GIhA\n"
          "                   / &JOI    sa_word+ SA spaces? &JOI\n"
          "                   / &GA     sa_word+ SA spaces? &GA\n"
          "                   / &KE     sa_word+ SA spaces? &KE\n"
          "                   / &TO     sa_word+ SA spaces? &TO\n"
          "                   / &SEI    sa_word+ SA spaces? &SEI\n"
          "                   / &LU     sa_word+ SA spaces? &LU\n"
          "                   / &ZO     sa_word+ SA spaces? &ZO\n"
          "                   / &ZOI    sa_word+ SA spaces? &ZOI\n"
          "                   / &LOhU   sa_word+ SA spaces? &LOhU\n"
          "                   / &COI    sa_word+ SA spaces? &COI\n"
          "                   / &PA     sa_word+ SA spaces? &PA\n"
          "                   / &LI     sa_word+ SA spaces? &LI\n"
          "                   / &PEhO   sa_word+ SA spaces? &PEhO\n"
          "                   / &VEI    sa_word+ SA spaces? &VEI\n"
          "                   / &NUhI   sa_word+ SA spaces? &NUhI\n"
          "                   / &FIhO   sa_word+ SA spaces? &FIhO\n"
          "                   / &TUhE   sa_word+ SA spaces? &TUhE )+\n",
          ""),
         ("su_stop         <- &(NIhO / LU / TUhE / TO / FAhO) !zei_clause !bu_clause\n",
          ""),
         ("paragraphs      <- paragraph (NIhO_clause+ free* (after_su+ paragraphs? / paragraphs))?",
          "paragraphs      <- paragraph (NIhO_clause+ free* after_su* paragraphs?)? / NIhO_clause+ free* after_su* paragraphs?"),
         ("(su_clause+ free* text_1? / free* text_1)",
          "su_clause* free* text_1?"),
         ("zei_clause      <- zei_base (bu_tail? zei_tail)+",
          "zei_clause      <- zei_base (zei_tail? bu_tail)* zei_tail"),
         ("bu_clause       <- zei_base (zei_tail? bu_tail)+",
          "bu_clause       <- zei_base (bu_tail? zei_tail)* bu_tail"),
         ("stag? BO_clause free* statement_2)?",
          "stag? BO_clause free* statement_2?)?"),
         ("text_1? si_clause? faho_clause",
          "text_1? faho_clause"),
         ("pre_clause      <- sa_clause? si_clause? BAhE_clause*",
          "pre_clause      <- BAhE_clause*"),
         ("post_clause     <- spaces? !ZEI_clause",
          "post_clause     <- spaces? si_clause? !ZEI_clause"),
         ("su_clause       <- (&su_stop si_clause / !su_stop (erasable_clause / !SU_clause any_word))* SU_clause",
          "su_clause       <- (erasable_clause / su_word)* SU_clause\n"
          "su_word         <- !zoi_start !NIhO_clause !LU_clause !TUhE_clause !TO_clause !SU_clause !FAhO_clause word_unit"),
         ("sa_word         <- !SA !SU erasable_clause\n",
          "sa_word         <- zei_base\n"
          "SA_clause       <- pre_clause SA spaces?\n"
          "SI_clause       <- spaces? SI spaces?\n"
          "zoi_start       <- !quote_word ZOI\n"
          "word_unit       <- pre_clause &(BRIVLA / A / BAI) any_word / quote_word / any_word\n"),
         ("si_clause       <- (erasable_clause si_clause? SI spaces?)+",
          "si_clause       <- ((erasable_clause / zei_base / SA_clause) si_clause? SI_clause)+"),
         ("erasable_clause <- !SI !(SU post_clause) (zei_clause !BU / bu_clause / quote_word / !ZO !ZOI !LOhU any_word)",
          "erasable_clause <- (bu_clause / zei_clause) post_clause"),
         ("zei_base        <- quote_word / !ZEI !BU !SI !SA !FAhO !ZO !ZOI !LOhU any_word",
          "zei_base        <- !zoi_start !(pre_clause BU) !ZEI_clause !SI_clause !SA_clause !SU_clause !FAhO_clause word_unit si_clause?"),
         ("NIhO_clause     <- pre_clause NIhO post_clause",
          "NIhO_clause     <- sentence_sa* pre_clause NIhO spaces? su_clause* post_clause"),
         ("TUhE_clause     <- pre_clause TUhE post_clause",
          "TUhE_clause     <- pre_clause TUhE spaces? su_clause* post_clause"),
         ("I_clause        <- pre_clause I post_clause",
          "I_clause        <- sentence_sa* pre_clause I post_clause\n"
          "sentence_start  <- pre_clause (I / NIhO) spaces?\n"
          "sentence_sa     <- sentence_start (!sentence_start (sa_word / SA_clause !sentence_start))* SA_clause &text_1"),
         ("sentence        <- (terms CU_elidable? free*)? bridi_tail\n",
          "sentence        <- (terms bridi_tail_sa* CU_elidable? free*)? bridi_tail_sa* bridi_tail\n"
          "bridi_tail_sa   <- bridi_tail_start (term / !bridi_tail_start (sa_word / SA_clause !bridi_tail_start))* SA_clause &bridi_tail\n"
          "bridi_tail_start <- ME_clause / NUhA_clause / NU_clause / NA_clause !KU_clause / NAhE_clause !BO_clause / selbri / tag bridi_tail_start / KE_clause bridi_tail_start / bridi_tail\n"),
         ("terms_1         <- terms_2 (PEhE_clause",
          "terms_1         <- terms_2 (pehe_sa* PEhE_clause"),
         ("terms_2         <- !(!sumti !gek tag !tag selbri) term (CEhE_clause",
          "terms_2         <- &(term_sa* term_abs) term (cehe_sa* CEhE_clause"),
         ("term            <- term_1\n",
          "term            <- term_sa* term_1\n"
          "term_abs        <- !(!sumti !gek tag !tag selbri) term_1\n"
          "term_start      <- term_abs / LA_clause / LE_clause / LI_clause / LU_clause / LAhE_clause / quantifier term_start / gek sumti gik / FA_clause / tag term_start\n"
          "term_sa         <- term_start (!term_start (sa_word / SA_clause !term_start))* SA_clause &term_abs\n"
          "pehe_sa         <- PEhE_clause (!PEhE_clause (sa_word / SA_clause !PEhE_clause))* SA_clause\n"
          "cehe_sa         <- CEhE_clause (!CEhE_clause (sa_word / SA_clause !CEhE_clause))* SA_clause\n"),
         ("relative_clause  <- GOI_clause",
          "relative_clause  <- relative_clause_sa* relative_clause_1\n"
          "relative_clause_start <- GOI_clause / NOI_clause\n"
          "relative_clause_sa <- relative_clause_start (!relative_clause_start (sa_word / SA_clause !relative_clause_start))* SA_clause &relative_clause_1\n"
          "relative_clause_1 <- GOI_clause"),
         ("linkargs        <- BE_clause",
          "linkargs        <- linkargs_sa* linkargs_1\n"
          "linkargs_sa     <- BE_clause (!BE_clause (sa_word / SA_clause !BE_clause))* SA_clause &linkargs_1\n"
          "linkargs_1      <- BE_clause"),
         ("links           <- BEI_clause",
          "links           <- links_sa* links_1\n"
          "links_sa        <- BEI_clause (!BEI_clause (sa_word / SA_clause !BEI_clause))* SA_clause &links_1\n"
          "links_1         <- BEI_clause"),
         ("mex             <- mex_1",
          "mex             <- mex_sa* mex_0\n"
          "mex_start       <- FUhA_clause / PEhO_clause / operand_start\n"
          "mex_sa          <- mex_start (!mex_start (sa_word / SA_clause !mex_start))* SA_clause &mex_0\n"
          "mex_0           <- mex_1"),
         ("operator        <- operator_1",
          "operator        <- operator_sa* operator_0\n"
          "operator_start  <- guhek / KE_clause / SE_clause? NAhE_clause / SE_clause? MAhO_clause / SE_clause? VUhU_clause\n"
          "operator_sa     <- operator_start (!operator_start (sa_word / SA_clause !operator_start))* SA_clause &operator_0\n"
          "operator_0      <- operator_1"),
         ("operand         <- operand_1",
          "operand         <- operand_sa* operand_0\n"
          "operand_start   <- quantifier / lerfu_word / NIhE_clause / MOhE_clause / JOhI_clause / gek / LAhE_clause / NAhE_clause\n"
          "operand_sa      <- operand_start (!operand_start (sa_word / SA_clause !operand_start))* SA_clause &operand_0\n"
          "operand_0       <- operand_1"),
         ("gihek           <- NA_clause?",
          "gihek           <- gihek_sa* gihek_1\n"
          "gihek_sa        <- gihek_1 (!gihek_1 (sa_word / SA_clause !gihek_1))* SA_clause &gihek\n"
          "gihek_1         <- NA_clause?"),
         ("joik_ek         <- joik",
          "joik_ek         <- joik_ek_sa* joik_ek_1\n"
          "joik_ek_sa      <- joik_ek_1 (!joik_ek_1 (sa_word / SA_clause !joik_ek_1))* SA_clause &joik_ek\n"
          "joik_ek_1       <- joik")]),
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
               "y_bu", "erasure")

# Patches whose old texts are results of other patches.
REQUIRES = {"erasure": ("tag_selbri", "zo_y", "zei_word", "y_bu", "intro_si_erasure")}

# The rules of the camxes mode whose AST node has another name.
CAMXES_AST_NAMES = {f"{name}_sa": "sa_clause" for name in (
    "sentence", "bridi_tail", "term", "pehe", "cehe", "relative_clause", "linkargs",
    "links", "mex", "operator", "operand", "gihek", "joik_ek")}


def camxes_mode_source():
    """The grammar that the parser's camxes mode implements."""
    source = (CAMXES_PEG.parent / "lojban.peg").read_text(encoding="utf-8")
    return patched_source(source, CAMXES_MODE)


def patched_source(source, names):
    names = list(names)
    for name in names[:]:
        names[:0] = [other for other in REQUIRES.get(name, ()) if other not in names]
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
