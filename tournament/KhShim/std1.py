#!/usr/bin/env python3
"""Patch Killer Hearts' generated play engine for rules where the Q♠ does not break hearts.

    std1.py SRC/Playing.g.cs DST/Playing.g.cs

These are the three ARENA_PATCHES of brianberns/Hearts' KHearts/Transpiler/vb2rs.py
(GPL-3.0, Copyright Brian Berns), which he applies to the Visual Basic source for
the Hearts Bot Arena.  That source is not published, so the same edits are made
here to the C# his transpiler generated from it:

1, 2. two leads assume a heart may be led once the Q♠ is out; guard them.
3.    a leader claiming the rest with no suit it may lead halts; let it claim.
      The notice after the halt names that missing suit.  His Rust drops
      interface calls unevaluated; C# evaluates the arguments, so drop it here.

Each must match exactly once, so an upstream change fails the build instead of
silently playing other rules.
"""
import sys

PATCHES = [
    ("if (((est_tr[hearts] > 0) & (LU[hearts] >= mini((double)(est_tr[hearts]), (double)(2)))))",
     "if (((est_tr[hearts] > 0) & (LU[hearts] >= mini((double)(est_tr[hearts]), (double)(2)))) & can_lead_H)"),
    ("else if (((((pts_sit == player) & (Playing_HU[hearts] < 2)) & (Playing_suit_len_H > Playing_HU[hearts]))"
     " & (mode != Equivocate)))",
     "else if ((((((pts_sit == player) & (Playing_HU[hearts] < 2)) & (Playing_suit_len_H > Playing_HU[hearts]))"
     " & (mode != Equivocate))) & can_lead_H)"),
    ('diagnose_and_halt("No suit with HU");', ";"),
    ('notice_board_cla(" leads with ", rank_abbrev[Playing_high_in[suit_with_HU]], suit_name[suit_with_HU]);', ";"),
]

src, dst = sys.argv[1:]
with open(src, encoding="utf-8") as f:
    text = f.read()
for old, new in PATCHES:
    if text.count(old) != 1:
        sys.exit(f"std1.py: {text.count(old)} matches, not 1, for: {old}")
    text = text.replace(old, new)
with open(dst, "w", encoding="utf-8", newline="\n") as f:
    f.write(text)
