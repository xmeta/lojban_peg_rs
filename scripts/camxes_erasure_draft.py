import sys; sys.path.insert(0,'scripts')
def sa(name, start, after):
    return (f"{name:<15} <- {start} (!{start} (sa_word / SA_clause !{start}))* SA_clause" + (f" &{after}" if after else ""))
ERASURE=[
 ("paragraphs      <- paragraph (NIhO_clause+ free* (after_su+ paragraphs? / paragraphs))?",
  "paragraphs      <- paragraph (NIhO_clause+ free* after_su* paragraphs?)? / NIhO_clause+ free* after_su* paragraphs?"),
 ("(su_clause+ free* text_1? / free* text_1)","su_clause* free* text_1?"),
 ("zei_clause      <- zei_base (bu_tail? zei_tail)+","zei_clause      <- zei_base (zei_tail? bu_tail)* zei_tail"),
 ("bu_clause       <- zei_base (zei_tail? bu_tail)+","bu_clause       <- zei_base (bu_tail? zei_tail)* bu_tail"),
 ("stag? BO_clause free* statement_2)?","stag? BO_clause free* statement_2?)?"),
 ("text_1? si_clause? faho_clause","text_1? faho_clause"),
 ("pre_clause      <- sa_clause? si_clause? BAhE_clause*","pre_clause      <- BAhE_clause*"),
 ("post_clause     <- spaces? !ZEI_clause","post_clause     <- spaces? si_clause? !ZEI_clause"),
 ("su_clause       <- (&su_stop si_clause / !su_stop (erasable_clause / !SU_clause any_word))* SU_clause",
  "su_clause       <- (erasable_clause / su_word)* SU_clause\n"
  "su_word         <- !zoi_start !NIhO_clause !LU_clause !TUhE_clause !TO_clause !SU_clause !FAhO_clause word_unit"),
 ("sa_word         <- !SA !SU erasable_clause\n","""sa_word         <- zei_base
SA_clause       <- pre_clause SA spaces?
SI_clause       <- spaces? SI spaces?
zoi_start       <- !quote_word ZOI
word_unit       <- pre_clause (BRIVLA / A / BAI) spaces? / BAhE spaces? / quote_word / any_word
"""),
 ("si_clause       <- (erasable_clause si_clause? SI spaces?)+","si_clause       <- ((erasable_clause / zei_base / SA_clause) si_clause? SI_clause)+"),
 ("erasable_clause <- !SI !(SU post_clause) (zei_clause !BU / bu_clause / quote_word / !ZO !ZOI !LOhU any_word)",
  "erasable_clause <- (bu_clause / zei_clause) post_clause"),
 ("zei_base        <- quote_word / !ZEI !BU !SI !SA !FAhO !ZO !ZOI !LOhU any_word",
  "zei_base        <- !zoi_start !(pre_clause BU) !ZEI_clause !SI_clause !SA_clause !SU_clause !FAhO_clause word_unit si_clause?"),
 ("NIhO_clause     <- pre_clause NIhO post_clause","NIhO_clause     <- sentence_sa* pre_clause NIhO spaces? su_clause* post_clause"),
 ("TUhE_clause     <- pre_clause TUhE post_clause","TUhE_clause     <- pre_clause TUhE spaces? su_clause* post_clause"),
 ("I_clause        <- pre_clause I post_clause","I_clause        <- sentence_sa* pre_clause I post_clause\n"
   "sentence_start  <- pre_clause (I / NIhO) spaces?\n"+sa("sentence_sa","sentence_start","text_1")),
 ("sentence        <- (terms CU_elidable? free*)? bridi_tail\n",
  "sentence        <- (terms bridi_tail_sa* CU_elidable? free*)? bridi_tail_sa* bridi_tail\n"
  "bridi_tail_sa   <- bridi_tail_start (term / !bridi_tail_start (sa_word / SA_clause !bridi_tail_start))* SA_clause &bridi_tail\n"
  "bridi_tail_start <- ME_clause / NUhA_clause / NU_clause / NA_clause !KU_clause / NAhE_clause !BO_clause / selbri / tag bridi_tail_start / KE_clause bridi_tail_start / bridi_tail\n"),
 ("terms_1         <- terms_2 (PEhE_clause","terms_1         <- terms_2 (pehe_sa* PEhE_clause"),
 ("terms_2         <- !(!sumti !gek tag !tag selbri) term (CEhE_clause","terms_2         <- &(term_sa* term_abs) term (cehe_sa* CEhE_clause"),
 ("term            <- term_1\n","term            <- term_sa* term_1\n"
   "term_abs        <- !(!sumti !gek tag !tag selbri) term_1\n"
   "term_start      <- term_abs / LA_clause / LE_clause / LI_clause / LU_clause / LAhE_clause / quantifier term_start / gek sumti gik / FA_clause / tag term_start\n"
   +sa("term_sa","term_start","term_abs")+"\n"+sa("pehe_sa","PEhE_clause","")+"\n"+sa("cehe_sa","CEhE_clause","")+"\n"),
 ("relative_clause  <- GOI_clause","relative_clause  <- relative_clause_sa* relative_clause_1\n"
   "relative_clause_start <- GOI_clause / NOI_clause\n"+sa("relative_clause_sa","relative_clause_start","relative_clause_1")+"\nrelative_clause_1 <- GOI_clause"),
 ("linkargs        <- BE_clause","linkargs        <- linkargs_sa* linkargs_1\n"+sa("linkargs_sa","BE_clause","linkargs_1")+"\nlinkargs_1      <- BE_clause"),
 ("links           <- BEI_clause","links           <- links_sa* links_1\n"+sa("links_sa","BEI_clause","links_1")+"\nlinks_1         <- BEI_clause"),
 ("mex             <- mex_1","mex             <- mex_sa* mex_0\nmex_start       <- FUhA_clause / PEhO_clause / operand_start\n"+sa("mex_sa","mex_start","mex_0")+"\nmex_0           <- mex_1"),
 ("operator        <- operator_1","operator        <- operator_sa* operator_0\n"
   "operator_start  <- guhek / KE_clause / SE_clause? NAhE_clause / SE_clause? MAhO_clause / SE_clause? VUhU_clause\n"+sa("operator_sa","operator_start","operator_0")+"\noperator_0      <- operator_1"),
 ("operand         <- operand_1","operand         <- operand_sa* operand_0\n"
   "operand_start   <- quantifier / lerfu_word / NIhE_clause / MOhE_clause / JOhI_clause / gek / LAhE_clause / NAhE_clause\n"+sa("operand_sa","operand_start","operand_0")+"\noperand_0       <- operand_1"),
 ("gihek           <- NA_clause?","gihek           <- gihek_sa* gihek_1\n"+sa("gihek_sa","gihek_1","gihek")+"\ngihek_1         <- NA_clause?"),
 ("joik_ek         <- joik","joik_ek         <- joik_ek_sa* joik_ek_1\n"+sa("joik_ek_sa","joik_ek_1","joik_ek")+"\njoik_ek_1       <- joik"),
]
import re
def source():
    import grammar_variants as g
    s=g.camxes_mode_source()
    s=re.sub(r"^sa_clause +<-.*(?:\n +/.*)*\n","",s,flags=re.M)
    s=re.sub(r"^su_stop .*\n","",s,flags=re.M)
    for a,b in ERASURE:
        assert s.count(a)==1,(a,s.count(a)); s=s.replace(a,b)
    return s
