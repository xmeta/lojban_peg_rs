"""Frozen numeric classifier ABI from pre-generation main fc063c8.

Intentional ABI migrations must revise this contract and every numeric consumer.
"""
ABI_V1 = """A BAI BAhE BE BEI BEhO BIhE BIhI BO BOI BU BY CAI CAhA CEI CEhE CO COI CU CUhE DAhO DOI DOhU FA FAhA FAhO FEhE FEhU FIhO FOI FUhA FUhE FUhO GA GAhO GEhU GI GIhA GOI GOhA GUhA I JA JAI JOI JOhI KE KEI KEhE KI KOhA KU KUhE KUhO LA LAU LAhE LE LEhU LI LIhU LOhO LOhU LU LUhU MAI MAhO ME MEhU MOI MOhE MOhI NA NAI NAhE NAhU NIhE NIhO NOI NU NUhA NUhI NUhU PA PEhE PEhO PU RAhO ROI SA SE SEI SEhU SI SOI SU TAhE TEI TEhU TO TOI TUhE TUhU UI VA VAU VEI VEhA VEhO VIhA VUhO VUhU XI ZAhO ZEI ZEhA ZI ZIhE ZO ZOI ZOhU""".split()

def check_ids(ids):
    if ids != {name: i for i, name in enumerate(ABI_V1, 1)}:
        raise ValueError("selma'o numeric ABI changed; explicit ABI migration required")
