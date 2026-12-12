use lojban_peg_rs::{LojbanParser, StartRule};

const ALL_283_CASES: &[(&str, &str, bool, &str)] = &[
    ("Simple bridi", "mi klama le zarci", true, "lojban_text"),
    ("Name with cmevla", "la .lojban. cu bangu", true, "lojban_text"),
    ("Vocative", "coi ro do", true, "lojban_text"),
    ("Relative clause (poi)", "mi viska lo gerku poi barda", true, "lojban_text"),
    ("Negation (na)", "mi na klama le zarci", true, "lojban_text"),
    ("Tense (pu/ba)", "mi pu klama le zarci", true, "lojban_text"),
    ("Abstractor (nu...kei)", "mi djuno lo nu do klama kei", true, "lojban_text"),
    ("MEX (li...du)", "li pa su'i re du li ci", true, "lojban_text"),
    ("Lujvo", "mi sampli", true, "lojban_text"),
    ("ZO quote", "zo .lojban. valsi", true, "lojban_text"),
    ("LU quote", "lu mi klama li'u", true, "lojban_text"),
    ("Multiple sentences (.i)", "mi klama le zarci .i do vecnu lo plise", true, "lojban_text"),
    ("Gismu + SE", "le zarci cu se klama mi", true, "lojban_text"),
    ("Incomplete gadri (le without selbri)", "mi klama le", false, "lojban_text"),
    ("Invalid cluster in gismu-like word", "mi kxxama", false, "lojban_text"),
    ("Trailing cu without selbri", "le zarci cu", false, "lojban_text"),
    ("Non-Lojban digits", "mi klama 123", false, "lojban_text"),
    ("Non-Lojban symbols", "mi klama @@@", false, "lojban_text"),
    ("Prenex + quantifiers + ganai...gi", "ro da poi prenu ku'o zo'u ganai da prami de gi de prami da", true, "lojban_text"),
    ("Nested abstractors (nu/ka/du'u) + ce'u + be/bei/be'o", "mi djuno lo du'u do nelci lo ka ce'u tavla lo pendo be mi bei do be'o lo nu klama lo barda zarci kei kei", true, "lojban_text"),
    ("Complex tanru (ke...ke'e, bo, co, se, na'e)", "la .alis. cu viska lo mutce ke blanu je melbi ke'e bo gerku co na'e se ponse lo nanmu", true, "lojban_text"),
    ("Multiple relative clauses (zi'e + vu'o)", "mi pu lebna lo cukta poi mi te vecnu ku'o zi'e noi mutce vajni vau vu'o poi zvati le jubme", true, "lojban_text"),
    ("Complex tenses, space, aspect & fi'o...fe'u", "mi pu zi ba'o klama vi le rirxe fi'o kanla fe'u le tcadu ca lo nu le solri cu canci", true, "lojban_text"),
    ("Multi-paragraph (ni'o), .ije, sei...se'u, to...toi", "coi ro do ui .i mi cusku sei mi gleki se'u lu le tcima cu xamgu to ki'a toi li'u .ije ni'o do pu klama le zdani .inaja mi na viska do", true, "lojban_text"),
    ("Complex MEX with parentheses (vei...ve'o)", "li vei pa su'i re ve'o pi'i ci du li so", true, "lojban_text"),
    ("Termsets (nu'i...nu'u) + FA tags", "mi dunda nu'i fe lo plise fi la .alis. nu'u pe'e je nu'i fe lo badna fi la .bob. nu'u", true, "lojban_text"),
    ("Long lujvo (3-rafsi & y-hyphen) + fu'ivla", "mi citka lo cidjrspageti ca lo bavlamdei poi tolcitno", true, "lojban_text"),
    ("5-sentence narrative (265 chars, zoi/lu/.ije)", "ca lo pu zi nicte lo nixli poi se cmene zoi gy. Alice .gy. cu sanli vi lo rirxe .i lo ractu poi blabi cu bajra klama .i ri cusku lu .oi mi lerci li'u .i la .alis. cu jundi lo nu lo ractu cu nenri lo kevna kei .ije ri klama lo kevna mu'i lo nu facki lo du'u ma fasnu", true, "lojban_text"),
    ("Unquoted error-quote (lo'u...le'u) + lerfu", "lo'u mi klama le le'u cu se cusku la .lojban. .i abu bi'i cy. cu lerfu", true, "lojban_text"),
    ("ZEI compound + SI erasure", "mi viska lo blanu zei gerku .i mi klama si cadzu", true, "lojban_text"),
    ("A01. Compound cmavo", "lenu mi klama cu xamgu", true, "lojban_text"),
    ("A02. Chained cmavo (puziba'o)", "mi puziba'o klama lezarci", true, "lojban_text"),
    ("A03. Compound cmavo (sepi'o, rodo)", "rodo pilno lo skami sepi'o lo degji", true, "lojban_text"),
    ("A04. Uppercase penultimate stress", "mi KLAma le ZARci", true, "lojban_text"),
    ("A05. Lujvo with y-hyphen", "lo blanygerku cu rinsybakni", true, "lojban_text"),
    ("A06. Lujvo with r/n-hyphen", "lo nuntavla cu seljibri mi", true, "lojban_text"),
    ("A07. Stage-3 fu'ivla", "mi nelci lo cidjrspageti", true, "lojban_text"),
    ("A08. Stage-4 fu'ivla", "mi viska lo kangaruu", true, "lojban_text"),
    ("A09. Cmevla with dots", "la .djan. .e la .maris. cu pendo", true, "lojban_text"),
    ("A10. Multiple cmevla in name", "la .djan. .smit. cu xabju la .tokios.", true, "lojban_text"),
    ("B01. Sumti ek", "mi .e do .a ri cu klama", true, "lojban_text"),
    ("B02. Negated ek", "mi na .e do .e nai ri cu klama", true, "lojban_text"),
    ("B03. Grouped ek (bo + ke...ke'e)", "mi .e bo do .a ke ri .o ko'a ke'e cu klama", true, "lojban_text"),
    ("B04. Bridi-tail gihek", "mi citka lo plise gi'e pinxe lo djacu", true, "lojban_text"),
    ("B05. Grouped gihek", "mi klama le zarci gi'e ke vecnu lo plise gi'a lebna lo badna ke'e", true, "lojban_text"),
    ("B06. Tanru jek", "lo blanu je barda ja melbi gerku cu bajra", true, "lojban_text"),
    ("B07. Non-logical joik", "mi joi do cu bevri lo pipno .i lo plise ce lo badna cu grute", true, "lojban_text"),
    ("B08. Interval (ga'o bi'i ke'i)", "mi klama la .tokios. ga'o bi'i ke'i la .osakas.", true, "lojban_text"),
    ("B09. Forethought gek on sumti", "ge mi gi do cu klama", true, "lojban_text"),
    ("B10. Forethought guhek on tanru", "lo gu'e blanu gi barda gerku cu bajra", true, "lojban_text"),
    ("B11. Sentence connectives", "mi klama .ije do cadzu .inaja ri bajra", true, "lojban_text"),
    ("C01. Complex time", "mi pu zi ze'a ca'o tavla do", true, "lojban_text"),
    ("C02. Frequency + aspect", "mi re roi co'a klama le zarci", true, "lojban_text"),
    ("C03. Space + motion", "mi vi ne'i le zdani cu mo'i ri'u cadzu", true, "lojban_text"),
    ("C04. CAhA modality", "mi ka'e klama .i do pu'i viska", true, "lojban_text"),
    ("C05. BAI modal + SE", "mi klama le zarci se ri'a lo nu xagji", true, "lojban_text"),
    ("C06. Sticky tense (ki) + cu'e", "pu ki mi klama .i do cu'e cadzu", true, "lojban_text"),
    ("C07. JAI conversion with tag", "la .djan. cu jai gau gasnu lo nu mi gleki", true, "lojban_text"),
    ("C08. Sumti tcita with bare ku", "mi klama pu ku le zarci", true, "lojban_text"),
    ("D01. Quantified gadri", "ci lo mu gerku cu bajra", true, "lojban_text"),
    ("D02. LAhE / NAhE BO", "la'e di'u cu jetnu .i na'e bo mi cu klama", true, "lojban_text"),
    ("D03. ME...MEhU & MOI", "mi me la .lojban. .i do pa moi lo prenu", true, "lojban_text"),
    ("D04. GOhA + RAhO", "mi prami do .i do go'i ra'o", true, "lojban_text"),
    ("D05. Subscripts (xi)", "ko'a xi pa cu prami ko'a xi vei pa su'i pa ve'o", true, "lojban_text"),
    ("D06. Possessive relative clauses", "lo gerku pe mi cu citka lo cidja po'e do", true, "lojban_text"),
    ("D07. Mixed poi + noi + pe", "lo prenu pe la .tokios. poi klama ku'o noi pendo mi cu tavla", true, "lojban_text"),
    ("E01. Forethought MEX (pe'o...ku'e)", "li pe'o su'i pa re ci ku'e du li xa", true, "lojban_text"),
    ("E02. BIhE high-precedence", "li pa su'i re bi'e pi'i ci du li ze", true, "lojban_text"),
    ("E03. NIhE / MOhE", "li ni'e barda te'u du li mo'e lo tanxe te'u", true, "lojban_text"),
    ("E04. Vector (jo'i...te'u)", "li jo'i pa re ci te'u du lo lerfu", true, "lojban_text"),
    ("E05. NUhA (operator to selbri)", "li pa nu'a su'i li re", true, "lojban_text"),
    ("F01. SU erasure", "mi klama le zarci su do cadzu", true, "lojban_text"),
    ("F02. Multiple SI erasures", "mi klama cadzu si si bajra", true, "lojban_text"),
    ("F03. BAhE emphasis", "ba'e mi klama le zarci", true, "lojban_text"),
    ("F04. Multi-word ZEI compound", "mi viska lo blanu zei barda zei gerku", true, "lojban_text"),
    ("F05. BU lerfu (ybu / denpa bu)", "ybu .e denpa bu cu lerfu", true, "lojban_text"),
    ("F06. FAhO end-of-text", "mi klama fa'o @@@ 12345 not lojban", true, "lojban_text"),
    ("F07. SOI reciprocal", "mi prami do soi vo'a vo'e se'u", true, "lojban_text"),
    ("F08. MAI discourse numbering", "pa mai mi klama .i re mai do cadzu", true, "lojban_text"),
    ("F09. TUhE...TUhU scope", "pu tu'e mi klama .i do cadzu tu'u", true, "lojban_text"),
    ("F10. Attitudinal with CAI + NAI", "mi gleki ui cai .i do badri oi nai", true, "lojban_text"),
    ("X01. Forbidden pair: cx", "mi cxama", false, "lojban_text"),
    ("X02. Forbidden pair: kx", "mi kxama", false, "lojban_text"),
    ("X03. Forbidden pair: xc", "mi xcama", false, "lojban_text"),
    ("X04. Forbidden pair: xk", "mi xkama", false, "lojban_text"),
    ("X05. Forbidden pair: mz", "mi mzama", false, "lojban_text"),
    ("X06. Double consonant: bb", "mi bbama", false, "lojban_text"),
    ("X07. Double consonant: tt", "mi ttama", false, "lojban_text"),
    ("X08. Voiced+unvoiced: pb", "mi pbama", false, "lojban_text"),
    ("X09. Voiced+unvoiced: td", "mi tdama", false, "lojban_text"),
    ("X10. Voiced+unvoiced: sz", "mi szama", false, "lojban_text"),
    ("X11. Forbidden triple: ndj", "mi bandja", false, "lojban_text"),
    ("X12. Forbidden triple: ntc", "mi bantca", false, "lojban_text"),
    ("X13. Cmevla containing 'la'", "la .balan. cu prenu", false, "lojban_text"),
    ("X14. Cmevla containing 'lai'", "la .elain. cu prenu", false, "lojban_text"),
    ("X15. Cmevla containing 'doi'", "la .doid. cu prenu", false, "lojban_text"),
    ("X16. Invalid diphthong 'ae'", "mi klamae", false, "lojban_text"),
    ("X17. Non-penultimate uppercase stress", "mi klaMA", false, "lojban_text"),
    ("Y01. Bare cu at start", "cu mi klama", false, "lojban_text"),
    ("Y02. Double cu", "mi cu cu klama", false, "lojban_text"),
    ("Y03. Bare gi without gek", "mi klama gi do cadzu", false, "lojban_text"),
    ("Y04. Unmatched ke'e", "mi klama ke'e", false, "lojban_text"),
    ("Y05. Unmatched ku'o", "mi klama ku'o", false, "lojban_text"),
    ("Y06. Unmatched li'u", "mi klama li'u", false, "lojban_text"),
    ("Y07. Incomplete poi", "mi viska lo gerku poi", false, "lojban_text"),
    ("Y08. Incomplete nu", "mi djuno lo nu", false, "lojban_text"),
    ("Y09. Incomplete .e", "mi .e cu klama", false, "lojban_text"),
    ("Y10. Incomplete fi'o", "mi klama fi'o", false, "lojban_text"),
    ("T01. All Lojban metalanguage brivla", "lo gismu .e lo lujvo .e lo fu'ivla .e lo brivla .e lo cmevla .e lo cmavo .e lo rafsi .e lo selma'o .e lo tanru .e lo sumti .e lo selbri .e lo bridi cu valsi", true, "lojban_text"),
    ("T02. Observative (bare selbri)", "barda blanu gerku", true, "lojban_text"),
    ("T03. Empty string", "", true, "lojban_text"),
    ("T04. Whitespace only", "   \n\t  ", true, "lojban_text"),
    ("T05. Cmevla at EOF without trailing dot", "la .lojban", true, "lojban_text"),
    ("T06. Cmevla 'la' after consonant", "la .blan. cu prenu", true, "lojban_text"),
    ("T07. Cmevla 'lai' after consonant", "la .klaid. cu prenu", true, "lojban_text"),
    ("T08. Cmevla with 'au' (.laur.)", "la .laur. cu prenu", true, "lojban_text"),
    ("T09. Cmevla with 'y' and apostrophe", "la .merylin. .e la .sa'ar. cu pendo", true, "lojban_text"),
    ("T10. Commas as syllable separators", "mi kla,ma le zar,ci", true, "lojban_text"),
    ("T11. Hesitation .y. between words", "mi .y. klama .y. le zarci", true, "lojban_text"),
    ("T12. ZO quoting SI", "zo si cu cmavo", true, "lojban_text"),
    ("T13. ZO quoting SU", "mi cusku zo su", true, "lojban_text"),
    ("T14. ZO quoting FAhO", "zo fa'o cu cmavo", true, "lojban_text"),
    ("T15. ZO quoting ZO", "zo zo cu cmavo", true, "lojban_text"),
    ("T16. ZO quoting LU / LOhU / ZOI", "zo lu .e zo lo'u .e zo zoi cu cmavo", true, "lojban_text"),
    ("T17. LOhU...LEhU containing SI/SU/FAhO", "lo'u si su fa'o le'u cu se cusku", true, "lojban_text"),
    ("T18. Nested LU...LIhU", "mi cusku lu do cusku lu mi klama li'u li'u", true, "lojban_text"),
    ("T19. Nested TO...TOI", "mi klama to do to ri cadzu toi bajra toi le zarci", true, "lojban_text"),
    ("T20. SEI...SEhU with terms + cu", "mi klama sei la .djan. cu gleki se'u le zarci", true, "lojban_text"),
    ("T21. FUhE...FUhO attitudinal scope", "fu'e ui mi klama le zarci fu'o", true, "lojban_text"),
    ("T22. Indicators after every word", "mi ui klama cai le o'a zarci pei", true, "lojban_text"),
    ("T23. SA erasure (matching LE)", "mi klama le zarci sa le zdani", true, "lojban_text"),
    ("T24. ZEI + SI interaction", "mi viska lo blanu zei gerku si mlatu", true, "lojban_text"),
    ("T25. CEhE + PEhE termset grouping", "mi dunda fa mi ce'e fe lo plise pe'e je fa do ce'e fe lo badna", true, "lojban_text"),
    ("T26. Forethought termset", "mi dunda nu'i ge fe lo plise fi la .alis. nu'u gi fe lo badna fi la .bob. nu'u", true, "lojban_text"),
    ("T27. NA KU in terms", "na ku ro da prami de .i mi na ku klama", true, "lojban_text"),
    ("T28. Bare tag + cu", "mi pu cu klama le zarci", true, "lojban_text"),
    ("T29. Multiple NU joined by jek", "lo nu je ka do klama kei cu xamgu", true, "lojban_text"),
    ("T30. CEI pro-bridi assignment", "mi broda cei barda gerku", true, "lojban_text"),
    ("T31. GOI pro-sumti assignment", "mi viska lo gerku goi ko'a .i ko'a bajra", true, "lojban_text"),
    ("T32. Vocative COI + DOI + cmevla + DOhU", "coi doi .djan. do'u mi klama", true, "lojban_text"),
    ("T33. Vocative COI + selbri + DOhU", "coi ro pendo be mi do'u mi gleki", true, "lojban_text"),
    ("T34. Reverse Polish MEX (fu'a)", "li fu'a pa boi re su'i du li ci", true, "lojban_text"),
    ("T35. FA reordering + VAU", "fe le zarci fa mi klama vau", true, "lojban_text"),
    ("T36. Forethought guhek on operator", "li pa gu'e su'i gi vu'u re du li ci", true, "lojban_text"),
    ("T37. Stag on gihek (pu gi'e ba)", "mi klama pu gi'e ba cadzu", true, "lojban_text"),
    ("T38. LAhO non-Lojban quote", "la'o gy. Hello World .gy. cu valsi", true, "lojban_text"),
    ("T39. Deeply nested ke...ke'e in selbri", "mi viska lo ke mutce ke blanu je barda ke'e ke'e gerku", true, "lojban_text"),
    ("T40. TOSMABRU split", "mi viska lo to smabru toi gerku", true, "lojban_text"),
    ("U01. Cmevla ending in vowel", "la .a. cu prenu", false, "lojban_text"),
    ("U02. Cmevla ending in apostrophe", "la .dja'. cu prenu", false, "lojban_text"),
    ("U03. Cmevla with 'lain'", "la .lain. cu prenu", false, "lojban_text"),
    ("U04. Brivla starting with vowel", "mi viska lo aligato", false, "lojban_text"),
    ("U05. Brivla ending in y", "mi citka lo spagety", false, "lojban_text"),
    ("U06. Brivla cluster after 5th letter", "mi viska lo mamamamklama", false, "lojban_text"),
    ("U07. Cmavo leading apostrophe", "mi 'a klama", false, "lojban_text"),
    ("U08. Cmavo trailing apostrophe", "mi a' klama", false, "lojban_text"),
    ("U09. Cmavo double apostrophe", "ba''e mi klama", false, "lojban_text"),
    ("U10. Invalid vowel sequence 'ao'", "mi klao", false, "lojban_text"),
    ("U11. Invalid vowel sequence 'ea'", "mi klea", false, "lojban_text"),
    ("U12. Gismu with apostrophe", "mi k'ama", false, "lojban_text"),
    ("U13. Forbidden sibilant pair 'cs'", "mi csama", false, "lojban_text"),
    ("U14. Forbidden sibilant pair 'jz'", "mi jzama", false, "lojban_text"),
    ("U15. Forbidden triple 'ndz'", "mi bandza", false, "lojban_text"),
    ("U16. Forbidden triple 'nts'", "mi bantsa", false, "lojban_text"),
    ("U17. Digit in word", "mi klama1", false, "lojban_text"),
    ("U18. Non-Lojban 'h' as consonant", "mi hama", false, "lojban_text"),
    ("U19. Non-Lojban 'q'", "mi qama", false, "lojban_text"),
    ("U20. Non-Lojban 'w'", "mi wama", false, "lojban_text"),
    ("D1. Indicators at start", ".ui mi klama", true, "lojban_text"),
    ("D2. Bare cmevla at start", ".djan. mi klama", true, "lojban_text"),
    ("D3. SU after .i", "mi klama .i su do cadzu", true, "lojban_text"),
    ("D4. Multiple BEI", "lo pendo be mi bei do bei ko'a be'o cu gleki", true, "lojban_text"),
    ("D5. Stacked SE", "mi se te klama le zarci", true, "lojban_text"),
    ("D6. Stacked NAhE", "mi na'e to'e klama le zarci", true, "lojban_text"),
    ("D7. Stacked NA", "mi na na klama le zarci", true, "lojban_text"),
    ("D8. .ibo / .ijebo", "mi klama .ibo do cadzu .ijebo ri bajra", true, "lojban_text"),
    ("D9. VUhO + GOI", "mi .e do vu'o pe la .tokios. cu klama", true, "lojban_text"),
    ("D10. Medial clusters", "lo mlatu .e lo gerku cu xamgu", true, "lojban_text"),
    ("D11. zv/jb/jd initials", "lo zvati cu jbini lo jdini", true, "lojban_text"),
    ("D12. cm/ck/cf initials", "lo cmene cu ckaji lo cfila", true, "lojban_text"),
    ("D13. sk/sm/st initials", "lo skami cu smuni lo stura", true, "lojban_text"),
    ("D14. zd/zb/zm initials", "lo zdani cu zbasu lo zmadu", true, "lojban_text"),
    ("D15. tc/dj/xr initials", "lo tcadu cu djuno lo xragi", true, "lojban_text"),
    ("D16. ml/mr initials", "lo mlatu cu mrilu", true, "lojban_text"),
    ("D17. Tag + KE in bridi_tail", "mi klama pu gi'e ke ba cadzu gi'a ca bajra ke'e", true, "lojban_text"),
    ("D18. Quantifier + selbri", "ci gerku cu bajra", true, "lojban_text"),
    ("D19. Relative clause on KOhA", "mi noi prenu cu klama", true, "lojban_text"),
    ("D20. MEX lerfu + operator", "li xy. su'i ny. du li zy.", true, "lojban_text"),
    ("E1. Illegal initial 'dl'", "mi dlama", false, "lojban_text"),
    ("E2. Illegal initial 'tl'", "mi tlama", false, "lojban_text"),
    ("E3. Illegal initial 'zl'", "mi zlama", false, "lojban_text"),
    ("E4. Illegal initial 'jr'", "mi jrama", false, "lojban_text"),
    ("E5. Illegal initial 'nl'", "mi nlama", false, "lojban_text"),
    ("E6. Illegal initial 'bm'", "mi bmama", false, "lojban_text"),
    ("E7. Invalid 'iy' sequence", "mi kiya", false, "lojban_text"),
    ("E8. Invalid 'uy' sequence", "mi kuya", false, "lojban_text"),
    ("E9. Two consecutive bare CU", "mi cu cu klama", false, "lojban_text"),
    ("E10. Unclosed LOhU", "lo'u mi klama", false, "lojban_text"),
    ("tosmabru rejected as single lujvo", "tosmabru", false, "lujvo"),
    ("slinku'i rejected as fuhivla", "slinku'i", false, "fuhivla"),
    ("Unmatched SA (sa nu)", "mi klama sa nu", false, "lojban_text"),
    ("Unmatched SA (sa la .djan.)", "mi klama le zarci sa la .djan.", false, "lojban_text"),
    ("Matched SA BRIVLA (sa cadzu)", "mi klama le zarci sa cadzu", true, "lojban_text"),
    ("Matched SA LE (sa le zdani)", "mi klama le zarci sa le zdani", true, "lojban_text"),
    ("Fake on-glide lujvo (kiamabru)", "kiamabru", false, "lujvo"),
    ("ZOI mismatched delimiter", "zoi gy. hi .dy. cu valsi", false, "lojban_text"),
    ("ZOI normalized uppercase delimiter", "zoi gy. hi .GY. cu valsi", true, "lojban_text"),
    ("ZOI apostrophe/h normalized delimiter", "zoi ga'i. hi .gahi. cu valsi", true, "lojban_text"),
    ("SI01. SI at very end", "mi klama le zarci cadzu si", true, "lojban_text"),
    ("SI02. Double SI at very end", "mi klama le zarci si si", true, "lojban_text"),
    ("SI03. SI before FAhO", "mi klama cadzu si fa'o garbage", true, "lojban_text"),
    ("SI04. SI erasing ZOI quote", "zoi gy. hello world .gy. si mi klama", true, "lojban_text"),
    ("SI05. SI erasing LOhU...LEhU", "lo'u mi klama le le'u si mi cadzu", true, "lojban_text"),
    ("SI06. SI erasing ZO+word", "zo si si mi klama", true, "lojban_text"),
    ("SI07. SI erasing BU word", "a bu si by cu lerfu", true, "lojban_text"),
    ("SI08. SI inside LU...LIhU", "lu mi klama si cadzu li'u", true, "lojban_text"),
    ("SI09. SI after .y. hesitation", "mi .y. klama si cadzu", true, "lojban_text"),
    ("SI10. SI erasing first word", "klama si mi cadzu", true, "lojban_text"),
    ("SI11. Bare SI at start", "si mi klama", false, "lojban_text"),
    ("SI12. Bare SI alone", "si", false, "lojban_text"),
    ("SI13. Too many SIs (mi si si)", "mi si si", false, "lojban_text"),
    ("SI14. SI erasing .i", "mi klama .i si le zarci", true, "lojban_text"),
    ("G01. Leading .i", ".i mi klama le zarci", true, "lojban_text"),
    ("G02. Trailing .i", "mi klama le zarci .i", true, "lojban_text"),
    ("G03. Leading ni'o ni'o", "ni'o ni'o mi klama", true, "lojban_text"),
    ("G04. Vocative at end", "mi klama le zarci coi .djan.", true, "lojban_text"),
    ("G05. Vocative + .i + sentence", "coi .djan. .i mi klama", true, "lojban_text"),
    ("G06. TEI...FOI lerfu string", "tei a bu by foi cu lerfu", true, "lojban_text"),
    ("G07. LAU shift + BY", "lau by cu lerfu", true, "lojban_text"),
    ("G08. Decimal & fraction MEX", "li pa pi mu du li ci fi'u re", true, "lojban_text"),
    ("G09. broda + RAhO (GOhA)", "mi broda ra'o", true, "lojban_text"),
    ("G10. Bare ZOhU without terms", "zo'u mi klama", false, "lojban_text"),
    ("G11. Negated tense", "mi na'e pu klama", true, "lojban_text"),
    ("G12. PU + NAI", "mi pu nai klama", true, "lojban_text"),
    ("G13. SE on NU", "lo se nu do klama kei cu xamgu", true, "lojban_text"),
    ("G14. NU + NAI", "lo nu nai do klama kei cu xamgu", true, "lojban_text"),
    ("G15. Fragment: quantifier", "pa re ci", true, "lojban_text"),
    ("G16. Fragment: terms", "mi le zarci", true, "lojban_text"),
    ("G17. Unclosed VEI", "li vei pa su'i du li re", false, "lojban_text"),
    ("G18. Bad syntax inside TO...TOI", "mi to le cu toi klama", false, "lojban_text"),
    ("G19. Double NAI on PU", "mi pu nai nai klama", false, "lojban_text"),
    ("G20. Empty LU...LIhU", "lu li'u cu se cusku", true, "lojban_text"),
    ("G21. Ordinary gismu + RAhO", "mi klama ra'o", false, "lojban_text"),
    ("H01. VUhU 'ku'a'", "li pa ku'a re du li ci", true, "lojban_text"),
    ("H02. VUhU 'fa'i' / 'gei'", "li pa fa'i re gei ci du li vo", true, "lojban_text"),
    ("H03. BY 'ty.' / 'xy.' / 'y'y'", "ty. .e xy. .e y'y cu lerfu", true, "lojban_text"),
    ("H04. PA symbols", "li ma'u pa ki'o re pi ci ce'i du li ni'u vo", true, "lojban_text"),
    ("H05. UI evidentials", "mi pe'i za'a ju'o klama se'i", true, "lojban_text"),
    ("H06. FAhA directions", "mi vi ne'i le zdani cu ga'u klama", true, "lojban_text"),
    ("H07. ZAhO aspects", "mi pu'o ca'o klama", true, "lojban_text"),
    ("H08. Lujvo CVV+r-hyphen", "mi baurklama", true, "lojban_text"),
    ("H09. Lujvo CVV+n-hyphen before r", "mi baunrinka", true, "lojban_text"),
    ("H10. INVALID: r-hyphen before r", "mi baurrinka", false, "lojban_text"),
    ("H11. INVALID: n-hyphen before non-r", "mi baunklama", false, "lojban_text"),
    ("H12. INVALID: y-lujvo ending in bare CV", "mi citka lo spagyti", false, "lojban_text"),
    ("H13. INVALID: cmevla y+la", "la .mylan. cu prenu", false, "lojban_text"),
    ("H14. Valid cmevla C+la", "la .blan. cu prenu", true, "lojban_text"),
    ("H15. INVALID: cmevla forbidden 'mz'", "la .mamz. cu prenu", false, "lojban_text"),
    ("H16. Valid cmevla 'zm'", "la .mazm. cu prenu", true, "lojban_text"),
    ("H17. ZEI after BU", "mi viska lo a bu zei gerku", true, "lojban_text"),
    ("H18. BU after ZEI", "blanu zei gerku bu cu lerfu", true, "lojban_text"),
    ("H19. ZEI with cmevla", "mi viska lo .djan. zei prenu", true, "lojban_text"),
    ("H20. INVALID: SI erasing SU", "mi klama su si", false, "lojban_text"),
    ("H21. SU erasing across .i", "mi klama .i do cadzu su mi bajra", true, "lojban_text"),
    ("H22. Relative clause after KU", "mi viska lo gerku ku poi barda", true, "lojban_text"),
    ("H23. Relative clause before KU", "mi viska lo gerku poi barda ku", true, "lojban_text"),
    ("H24. Relative clauses before & after KU", "mi viska lo gerku poi blabi ku noi barda", true, "lojban_text"),
    ("H25. Space interval + FEhE + ROI", "mi vi ve'a fe'e ro roi klama", true, "lojban_text"),
    ("H26. Nested VEI...VEhO", "li vei vei pa su'i re ve'o pi'i ci ve'o du li so", true, "lojban_text"),
    ("H27. MAhO + NAhU + SE on VUhU", "li pa se su'i re du li ci .i li pa ma'o fy. te'u re du li pa na'u barda te'u re", true, "lojban_text"),
    ("H28. Chained CO in selbri", "mi viska lo gerku co barda co blanu", true, "lojban_text"),
    ("H29. NAhE + SE + BAI + NAI", "mi klama na'e se ri'a nai lo nu xagji", true, "lojban_text"),
    ("H30. XI on BY + MAI on BY", "by mai by xi pa cu lerfu", true, "lojban_text"),
    ("H31. Free modifier inside selbri", "mi klama to ui toi le zarci", true, "lojban_text"),
    ("H32. INVALID: bare ke...ke'e on sumti", "ke mi .e do ke'e cu klama", false, "lojban_text"),
    ("H33. INVALID: .i inside SEI", "mi klama sei .i do gleki se'u", false, "lojban_text"),
    ("H34. Empty ZOI body", "zoi gy. .gy. cu valsi", true, "lojban_text"),
    ("H35. Empty LOhU body", "lo'u le'u cu se cusku", true, "lojban_text"),
    ("H36. Multiple FA tags", "fu lo karce fo lo dargu fi lo zdani fe le zarci fa mi klama", true, "lojban_text"),
    ("H37. Quantifier + sumti_6 + poi", "ro lo gerku poi barda cu bajra", true, "lojban_text"),
    ("H38. LAhE + poi + ku'o + sumti", "la'e poi barda ku'o lo gerku lu'u cu xamgu", true, "lojban_text"),
    ("H39. Bare FA tags with KU", "fa ku fe ku klama", true, "lojban_text"),
    ("H40. GOhA 'du' identity", "mi du do", true, "lojban_text"),
];

#[test]
fn test_all_283_cases() {
    let mut parser = Box::new(LojbanParser::new());
    #[cfg(feature = "compact-memo-tag")]
    assert_eq!(parser.memo_bytes(), 16_384);
    #[cfg(not(any(
        feature = "compact-memo",
        feature = "compact-memo-packed",
        feature = "compact-memo-tag"
    )))]
    assert_eq!(parser.memo_bytes(), 32_768);
    #[cfg(all(
        any(feature = "compact-memo", feature = "compact-memo-packed"),
        not(feature = "compact-memo-tag")
    ))]
    assert_eq!(
        parser.memo_bytes(),
        if cfg!(all(
            feature = "compact-memo-half",
            not(feature = "compact-memo")
        )) {
            12_288
        } else {
            24_576
        }
    );
    for &(label, text, expect_ok, rule_name) in ALL_283_CASES {
        let rule = StartRule::from_name(rule_name).expect("valid start rule");
        let res = parser.parse(text, rule);
        let ok = if expect_ok {
            res == text.len() as i32
        } else {
            res < 0
        };
        assert!(
            ok,
            "Case failed: {} | input={:?} | expected_ok={} | got={} | max_pos={}",
            label,
            text,
            expect_ok,
            res,
            parser.max_pos()
        );
    }
}

#[test]
fn test_108kb_400_paragraphs_constant_memory() {
    let narr = "ca lo pu zi nicte lo nixli poi se cmene zoi gy. Alice .gy. cu sanli vi lo rirxe .i lo ractu poi blabi cu bajra klama .i ri cusku lu .oi mi lerci li'u .i la .alis. cu jundi lo nu lo ractu cu nenri lo kevna kei .ije ri klama lo kevna mu'i lo nu facki lo du'u ma fasnu";
    let mut doc = String::with_capacity(110_000);
    for i in 0..400 {
        if i > 0 {
            doc.push_str(" ni'o ");
        }
        doc.push_str(narr);
    }
    let mut parser = Box::new(LojbanParser::new());
    let res = parser.parse(&doc, StartRule::LojbanText);
    assert_eq!(res, doc.len() as i32);
    #[cfg(feature = "compact-memo-tag")]
    assert_eq!(parser.memo_bytes(), 16_384);
    #[cfg(not(any(
        feature = "compact-memo",
        feature = "compact-memo-packed",
        feature = "compact-memo-tag"
    )))]
    assert_eq!(parser.memo_bytes(), 32_768);
    #[cfg(all(
        any(feature = "compact-memo", feature = "compact-memo-packed"),
        not(feature = "compact-memo-tag")
    ))]
    assert_eq!(
        parser.memo_bytes(),
        if cfg!(all(
            feature = "compact-memo-half",
            not(feature = "compact-memo")
        )) {
            12_288
        } else {
            24_576
        }
    );
}

#[test]
fn test_bugfix_regressions() {
    let mut p = Box::new(LojbanParser::new());
    // 1. rafsi_string / slinku'i morphology fix
    assert_eq!(p.parse("bavlamdei", StartRule::Lujvo), 9);
    assert_ne!(p.parse("vlamdei", StartRule::LojbanText), 7);
    assert_ne!(p.parse("slinkuhi", StartRule::LojbanText), 8);
    assert_ne!(p.parse("tosmabru", StartRule::Lujvo), 8);
    // 2. .i zo si cu cmavo & UTF-8 zoi
    assert!(p.accepts(".i zo si cu cmavo"));
    assert!(p.accepts("zoi gy. こんにちは世界 .gy. cu valsi"));
    // 3. No duplicate gismu leak in AST for spaceless cmavo+brivla
    let s = "mi puziba'o klama lezarci";
    assert_eq!(
        p.parse_bytes_ast(s.as_bytes(), StartRule::LojbanText),
        s.len() as i32
    );
    let tape = p.ast_slice();
    let mut depth = 0i32;
    for chunk in tape.as_chunks::<2>().0 {
        if (chunk[0] & 1) == 0 {
            depth += 1;
        } else {
            depth -= 1;
        }
        assert!(depth >= 0);
    }
    assert_eq!(depth, 0);
}
