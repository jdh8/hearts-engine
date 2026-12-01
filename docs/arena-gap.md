# The Hearts Bot Arena gap — moons against a field that shoots

**Status: OPEN (2026-11-25).**  `rusty-hearts` v2 (commit `309faf6`,
`mc` capped at 1024 worlds, win-only payoff) sits 11th of 18 at 2327,
85–110 points under a pack at 2410–2440 and about 200 under the top two.
The site's own game records say the gap is moons: we complete
a third as many as the field, and the seat we pass to shoots more often
than it does behind anyone else's pass.  Ordinary card play is not the
problem.  P0 (an attempt census) is built and measured, and adds a third
finding larger than either: we start a shot on 5.4% of hands and land
about one in five.  P1 (the anti-feed pass, re-priced against a
field that shoots) is a measured null.  P2's calibration is measured
too: the rollouts' moon share says nothing about a shot's chances here
until it is unanimous — but the unanimous bar lost `win` by 12.9 SE
against the local field, which cannot price it.  That is the second
proposal to die on the instrument rather than on its merits, so the
campaign turns to P5: defenders calibrated to the site's pooled moon
statistics, first as the local field and then in the rollouts.  Siblings:
[cfr-gap.md](cfr-gap.md), whose closed proposals this doc re-reads under
a different gate, and [passing-shape.md](passing-shape.md).

## Goal and non-goals

**Goal.**  Win more games on the site.  Its rating counts wins only —
2nd, 3rd and 4th are one result — so the gate here is the arena example's
`win` column, not `rank`.  That is the one licence this campaign has to
reopen anything [cfr-gap.md](cfr-gap.md) closed: several of its
proposals died on `rank` with `win` flat or ahead.

**Non-goals.**  Nothing here changes the default engine.  `rank` stays
the gate for everything a library user gets; a change that wins on `win`
alone ships behind `MonteCarloBot::win_only` or in `arena/`, the way the
win-only payoff did.  No modeling of other authors' bots beyond what
their public games show — and, since 2026-11-30, what an author has
published as source: Killer Hearts is a local field (see Instruments),
never a rollout opponent.

## The record

All 11,070 games stored between our first (40881) and 51947, pulled
2026-11-24 from the public `GET /api/games/export`; 5,464 are v2.  Tables
with a house bot are left out of every comparison.  Each game carries all
four hands, every pass and every play, so the numbers below are counts,
not estimates.

Moons are the ecology: about 15% of passing hands and 8% of hold hands
end in one.

| bot | win % | pts / plain hand | shoots, % of hands | shot at, % of hands | recipient ÷ other |
| --- | ---: | ---: | ---: | ---: | ---: |
| Ava v3 | 35.9 | 5.11 | 3.69 | 10.28 | 1.12 |
| Wren v5 | 31.7 | 7.11 | 4.71 | 9.17 | 0.82 |
| Nightjar v1 | 28.0 | 7.05 | 3.24 | 8.81 | 0.98 |
| Moonwarden v4 | 27.6 | 8.78 | 7.35 | 8.65 | 0.63 |
| Killer-Hearts v3 | 27.6 | 6.66 | 3.81 | 8.46 | 0.96 |
| Brooke v2 | 25.2 | 5.48 | 2.51 | 11.58 | 1.03 |
| DEEP-CFR-JR v1 | 24.8 | 6.68 | 5.33 | 10.23 | 0.94 |
| Cleo v2 | 23.8 | 5.76 | 2.43 | 9.77 | 0.91 |
| Tafuta v1 | 23.1 | 6.52 | 3.58 | 10.75 | 1.03 |
| **RUSTY-HEARTS v2** | **21.9** | **6.03** | **1.50** | **11.60** | **1.17** |
| Kivuli v3 | 21.8 | 6.47 | 3.50 | 9.36 | 0.95 |
| Chui v1 | 18.6 | 7.44 | 3.44 | 7.81 | 1.03 |

"Plain hand" is one nobody mooned.  "Recipient ÷ other" is how often the
seat that received this bot's pass completed a moon, over the rate of
each of the other two opponents on the same hands.

**Ordinary play is fine.**  Fourth-lowest points on plain hands and the
highest share of zero-point hands (33.5%).

**We do not complete moons.**  1.50% of hands against 2.4–7.4% for every
other rated bot.  The same build completes about 5.6% of rounds against
our local `mc:128` and `greedy` fields, so the local fields flatter the
shot by a factor of nearly four.  P0 says where the difference goes: we
try, and fail.

**Moons against us decide our games.**  v2 wins 38.4% of games with no
moon against it, 21.7% with one, 9.8% with two, 1.4% with three or more;
73.6% of its games have at least one.

**The leak is the pass.**  The recipient of our pass shoots 1.17 times as
often as the other two opponents — the worst ratio on the board, in all
three directions (left 5.07 vs 4.15/4.12 per 100 hands, right 4.62 vs
4.28/4.04, across 4.67 vs 4.17/3.82).  What we pass explains it:

| passer | aces | A/K/Q | low ♥ (2–9) | 2–6 any suit |
| --- | ---: | ---: | ---: | ---: |
| **RUSTY-HEARTS v2** | **0.71** | **1.92** | **0.14** | **0.22** |
| Nightjar v1 | 0.60 | 1.70 | 0.10 | 0.32 |
| Tafuta v1 | 0.47 | 1.43 | 0.33 | 0.42 |
| Killer-Hearts v3 | 0.43 | 1.31 | 0.39 | 0.55 |
| Ava v3 | 0.37 | 1.22 | 0.31 | 0.43 |
| Wren v5 | 0.40 | 1.11 | 0.30 | 0.62 |
| Moonwarden v4 | 0.22 | 0.78 | 0.56 | 1.00 |

Cards per three-card pass.  We hand over more top cards than anyone and
fewer low ones, which is `pass_score` doing what it says: base rank.  The
recipient's moon rate climbs with the aces and kings in a pass (ours:
3.4%, 4.9%, 5.7%, 6.4% for zero to three; everyone else's: 2.4%, 3.6%,
4.5%, 5.1%) and halves when the pass holds a low heart (ours 5.4% → 2.6%;
others' 3.9% → 1.8%).

**It is not late defence.**  Counting moons in which a seat ducked a
trick it could have won after the shooter already held 13 or more points
and every point taken: we did so in 0.6% of the moons against us, the
best on the board (others 4.5–11.3%).

**We close worse.**  Entering the final hand with the lowest score we win
77.7% (Ava 83.2, Nightjar 86.1, Moonwarden 88.8); from second, 9.0%
(Killer-Hearts 13.4, Wren 19.8, Moonwarden 22.5).

## Priors this doc re-reads

Every row of [cfr-gap.md](cfr-gap.md)'s priors table stands as measured.
What changes is the question asked of four of them.

| Prior | Its verdict | Why it is open here |
| --- | --- | --- |
| anti-moon pass penalty (P4) | `rank −0.0165 ± 0.0053`, `win −0.0036 ± 0.0023` at confirm | priced against three `greedy`, which rarely shoot — its own text says the stage "could price only the ordinary-play cost".  The benefit side is now measured on the site. |
| decision-conditional moon bar (P2) | `rank +0.0000 ± 0.0026`, `win +0.0056 ± 0.0010` | failed `rank` only; `win` was +5.6 SE.  But see P0 before lowering any bar. |
| flat 45% majority bar | `win` +1.6 SE, `rank` flat | same |
| opponent-moon rollout model | `rank −0.0256 ± 0.0073` vs greedy | "worlds must not out-inform the field" — true of a field that does not shoot.  This one does. |

The win-only payoff itself is the precedent: `win +3.6/+5.3 SE` bought
with `rank −8.1/−2.7 SE`, shipped for this site alone, worth about +7
rating (2320 → 2327).

## Instruments

- **Site games** — the export above.  Free, exact, and the only
  measurement of the real field; it sees outcomes, not our intentions.
- **`scripts/arena-export.py`** — mirrors that export (`fetch`,
  resumable, a request a second), flattens it to one line per hand
  (`hands`) for `examples/field.rs` to replay through the real rules, and
  tabulates what each bot burns (`fuel`): fuel is metered per seat and
  public on every play, so it shows who searches.
- **`scripts/arena-census.py`** — replays our seat's public transcript
  through the arena wasm and reads the `shoot M/N` line `arena/` now
  prints on stderr (the shot completed in M of N sampled worlds).  It
  also counts each shot's *losers* at its first play: cards held that are
  not sure winners against the cards still out.  The wasm is deterministic in the `INIT` seed and the fuel
  figures on each prompt, and a replay whose replies differ from the
  transcript is dropped.  About 1.5 CPU-seconds a game.
- **The `mc:128` field** — unlike `greedy`, it shoots (about 5.5% of
  rounds a seat), so it can price a pass that feeds a shooter.  It is
  still a far softer defence than the site's.
- **The `kh` field** (2026-11-30; V8 from 2026-12-01) — Killer Hearts
  V8, Brian Berns' F# continuation of Gerald Berns' program
  (`Hearts.Heuristic` on `Improvement`, commit `0d66fc9`; Gerald Berns'
  copyright, allowed here as a local practice opponent only, compiled in
  place), behind `tournament/KhShim` (rules, limits and protocol in
  [tournament/README.md](../tournament/README.md)).  Brian names V8 as
  his entry, rated 2440 on the site against our 2383.  It is the only
  local field that is nobody's knob on our own bot, which is what
  `rstop` could not be read against: the instrument below is `mc:128`
  with `stop=true`, and `rstop` won there by 17.7 SE and lost to plain
  `mc:128` by 11.0.  Four `kh` seats complete a moon on 0.030 of rounds
  a seat over 300 game blocks (V7.1: 0.035–0.041; the site's field:
  0.040; the instrument's: 0.021–0.024); three `kh` against one `greedy`
  moon on 0.036–0.041 a seat (and 0.039–0.046 in a 60-block preview
  against `mc:1024,win=true,rstop=true`).  By its own description V8
  never shoots when a moon would end the game with someone else winning,
  and shoots more readily when it trails the low score by 10 or more.
  The `kh-rstop` result of 2026-12-01 (+6.5 SE on `win`) was read
  against V7.1 and is not paired with V8 runs; `kh8-rstop` re-measured
  it on V8 (+5.9 SE) and is the baseline of later `kh` screens.  It is deterministic and costs almost nothing beside
  a search.  One opponent of fifteen, at one commit of a moving branch:
  a second leg for a verdict, not a gate.
- **Practice games** (`POST /api/practice`, needs the API key) — seat a
  draft against other authors' live bots at a chosen seed.  The only
  paired A/B against the real field, and it runs on someone else's server:
  ask the site's owner before scripting more than a handful, and use it
  for moon counts (hundreds of games), not `win` (thousands).

## Proposals

| # | Proposal | Touches | State |
| --- | --- | --- | --- |
| P0 | attempt census on site games | `arena/` stderr + a script | measured on 1,500 games |
| P1 | anti-feed pass, priced against shooters | pass policy | null twice (2026-11-25, 2026-11-29); low heart null again on `kh` (2026-12-02, under P7); closed on every field |
| P2 | the moon bar against real defenders | selection rule | calibrated; unanimous bar fails the local gate (`win` −12.9 SE), unpriced on the site |
| P3 | closing the last hand | win-only payoff | fitted mid-game win model fails on `kh` (2026-12-02, `win` +0.9 SE, `points` −11.2 SE); knob deleted |
| P4 | paired practice games | instrument | needs the owner's leave |
| P5 | calibrated defenders | instrument, then rollout defenders | stages 0–1 done (2026-11-26); stage 2: trigger null, `stop=true` field within 0.004 of target, two stop fields queued |
| P6 | clean-room behaviours B1–B4 | pass policy, shot gate, defenders | built 2026-11-26, all off; unpriced |

### P0 — attempt census

**Status: MEASURED (2026-11-25), on 1,500 games.**

The 1,500 most recent v2 games, 14,642 hands, replayed with no divergence:

| | count | rate |
| --- | ---: | ---: |
| hands with a shot started in play | 796 | 5.4% of hands |
| … completed | 167 | 21.0% of shots |
| … failed | 629 | mean 19.0 points taken |
| shoot passes chosen | 399 | 2.7% of hands |
| … ending in our moon | 72 | 18.0% of shoot passes |
| moons completed with no shot logged | 38 | |

We do shoot — as often as the board's keenest shooters complete — and
one shot in five lands.  The strict-majority bar admits a shot only when
it completes in more than half of the sampled worlds, and the same build
completes about 70% of its attempts against the local fields, so the
rollouts' defenders are far softer than the site's.  Shots started on
the first three tricks are the worst: 86 of 471 (18%).

The cost is large.  A completed moon is a 26-point swing on each
opponent; a failed shot leaves us about 19 points against 6 on an
ordinary hand.  Over the 796 shots the realized margin
(`mean(others) − own`) is −7.3 points a shot, on 5.4% of hands — about
0.4 points a hand, four points a game.  Break-even in points is near 40%
completion.  This, not timidity, is why our moon count is the lowest on
the board, and it is the largest single leak this doc has found.

```console
python3 scripts/arena-census.py fetch  ab-results/arena-census --limit 1500
python3 scripts/arena-census.py replay ab-results/arena-census ab-results/arena-census/share.wasm
```

### P1 — anti-feed pass, priced against shooters

**Status: NULL (2026-11-25).  No `win` signal at either weight, and the
heavier one costs placement; the knob is deleted.**

The mechanism was cfr-gap P4's, rebuilt as an experimental knob:
`HeuristicConfig::feed_penalty` (doc-hidden, default 0; arena spec
`feed=N`) subtracted from `pass_score` for any queen, king or ace and for
T♥/J♥.  The spade tiers (+100/+90/+80) still moved an unguarded Q♠ and
her catchers at any weight tried, and the shoot-pass ballast was ranked
with the penalty off so a shooter kept its controls.  Through
`pass_model` it also reached the rollout opponents' passes and the
incoming-pass likelihood, as P4's did.

What was new was the field and the gate.  2,000 games, seed 21, paired,
against three `mc:128`:

```console
scripts/queue-ab.sh feed7-mcfield --games 2000 --seed 21 \
    --ab mc:1024,win=true,feed=7 mc:1024,win=true mc:128 mc:128 mc:128
scripts/queue-ab.sh feed4-mcfield --games 2000 --seed 21 \
    --ab mc:1024,win=true,feed=4 mc:1024,win=true mc:128 mc:128 mc:128
```

Weight 7 is P4's retention knee (it kept 54% of the cards CFR was fed);
4 was a milder arm in case 7 paid too much ordinary play.

**Gate.**  `win ≥ +2 SE` at either weight would have advanced the better
one to a fresh-seed confirmation of 6,000 games, with a greedy-field leg
holding `win ≥ −2 SE`.  Anything less: delete the knob, the ballast split
and the arena key, and record the null here.

**Result.**  Challenger minus baseline, paired over the same blocks:

| | `feed=7` | `feed=4` |
| --- | --- | --- |
| `win` | −0.0023 ± 0.0062 (−0.4 SE) | −0.0003 ± 0.0061 (−0.0 SE) |
| `rank` | −0.0389 ± 0.0159 (−2.4 SE) | −0.0158 ± 0.0156 (−1.0 SE) |
| `not-last` | −0.0211 ± 0.0062 (−3.4 SE) | −0.0094 ± 0.0063 (−1.5 SE) |
| `points` | −0.1201 ± 0.0566 (−2.1 SE) | −0.0325 ± 0.0541 (−0.6 SE) |
| `moons` (own) | +0.0040 ± 0.0011 (+3.6 SE) | +0.0001 ± 0.0010 (+0.1 SE) |

Neither arm clears the gate.  The dose-response runs the wrong way on
everything but the seat's own moons: weight 7 is worse than weight 4 on
`rank`, `not-last` and `points`, and its extra moons (the kept top cards
are a shooter's own controls) do not reach `win`.

**What the null does not say.**  The arena prints the challenger's own
`moons`, not the moons completed against it, so this cannot tell a pass
that failed to starve the `mc:128` shooters from one that starved them
at too high a price.  The plan was to add that column if the screen
landed within ±1 SE on `win`, which it did; the column was skipped
because the answer could not change the decision — a penalty that
already costs −2.4 SE of `rank` at the weight that retains the cards has
no arm left to ship.  The column is still owed if feeding is priced
again by another mechanism.

**Not tried yet.**  The site data points at a second, cheaper rule — put
one low heart in the pass — which halves the recipient's moon rate for
every bot on the board.  It is a different mechanism from a penalty on
top cards and was to get its own arm only if P1's knob showed the field
can price feeding at all.  The knob did not show that, so the arm stayed
unqueued until the field was calibrated: it is P5 stage 3's `lowh` run,
with the moons-against column it needed — and it read null there
(2026-11-29), `against` not falling at all.  Restored once for the
`kh` field, it read null again (2026-12-02, under P7).

### P2 — the moon bar against real defenders

P0 turns the inherited question around.  cfr-gap's P2 and the 45% bar
asked whether to shoot *more*; on this site the shipped bar already
shoots four times too often for what lands.  The local arena cannot
price a fix, because its fields let the same shots through, so the steps
are ordered by what each can be measured with:

1. **Calibrate** — done, below.
2. **Decide the arena build's rule** from that curve — done: the
   unanimous bar.  Arena-only, like `win_only`.
3. **Check it where it can be checked**: locally it must not lose `win`
   by more than 2 SE against the `mc:128` field (it will give up cheap
   moons there; the point is to bound the price), and on the site by
   P4's practice games or the next version's census.  Local check
   failed (below); the site check waits on P4.

#### Calibration (2026-11-25)

The census wasm rebuilt to print the share (`shoot M/N`), same 1,500
games, still no divergence.  Realized completion against the share of
worlds the shot completed in:

| in-world share | shots | landed | rate | mean points |
| --- | ---: | ---: | ---: | ---: |
| 50–60% | 237 | 28 | 11.8% | 15.7 |
| 60–70% | 166 | 27 | 16.3% | 15.4 |
| 70–80% | 120 | 26 | 21.7% | 15.1 |
| 80–90% | 112 | 23 | 20.5% | 16.0 |
| 90–99.9% | 83 | 18 | 21.7% | 16.7 |
| 100% | 78 | 45 | 57.7% | 8.5 |

The curve is flat where the bar lives.  From 70% to just under 100% the
rollouts' confidence buys nothing, and a shot they call nine in ten
lands one time in five.  Only unanimity carries information: one world
in a thousand with a defender who stops the shot is the difference
between 22% and 58%.  The 718 shots short of unanimous landed 17.0%.

Shoot *passes* never get there.  Their share tops out below 100%, and no
band lands above 29% (50–60%: 32 of 213; 60–70%: 22 of 114; 70–80%: 10
of 44; 80–90%: 7 of 24; above: 1 of 4).

#### The boss-card rule, priced on the same shots

Moonwarden, a bot of our own design, shoots most on the board (7.4% of
hands) by a rule its author describes as running a moon "only from
strong hands, and only … while its cards are still boss".  A proxy for
it, read off the public record at each shot's first play — *losers*,
the cards held that are neither above every outstanding card of their
suit nor long enough to outlast them:

| losers | shots | landed | rate | mean points |
| --- | ---: | ---: | ---: | ---: |
| 0 | 8 | 8 | 100.0% | 0.0 |
| 1 | 37 | 18 | 48.6% | 10.6 |
| 2 | 61 | 21 | 34.4% | 13.2 |
| 3 | 78 | 20 | 25.6% | 13.5 |
| 4–5 | 205 | 44 | 21.5% | 14.9 |
| 6+ | 407 | 56 | 13.8% | 16.3 |

Monotone, and "at most one loser" clears break-even on both halves of
the games (8 of 15 on even game ids, 18 of 30 on odd).  But it is the
weaker of the two filters, and most of what it knows the unanimous
rollouts know too:

| | shots | landed | rate |
| --- | ---: | ---: | ---: |
| unanimous, at most 2 losers | 45 | 34 | 75.6% |
| unanimous, 3 or more | 33 | 11 | 33.3% |
| short of unanimous, at most 2 losers | 61 | 13 | 21.3% |
| short of unanimous, 3 or more | 657 | 109 | 16.6% |

A boss hand the rollouts are not unanimous about is no better than any
other shot.  So the rule is one knob, not two: `MonteCarloBot::moon_bar`
(arena spec `bar=X`; default 0.5, the strict majority), set to 1.0.  The
losers term would lift 58% to 76% by refusing 33 more shots in 1,500
games that land a third of the time — near break-even, not worth a
second mechanism until the bar is on the site.

**What the bar gives up.**  On these games it keeps 45 of the 167 logged
moons (and the 38 that arrive unplanned), and refuses 718 shots that
took 15.7 points each with their 122 moons counted as zero.  It also
ends shoot passes, none of which reach 100%.  What those hands score
played straight is the one number the census cannot give.

**Queued (2026-11-25).**  2,000 games, seed 21, paired:

```console
scripts/queue-ab.sh bar1-mcfield --games 2000 --seed 21 \
    --ab mc:1024,win=true,bar=1 mc:1024,win=true mc:128 mc:128 mc:128
scripts/queue-ab.sh bar1-greedyfield --games 2000 --seed 21 \
    --ab mc:1024,win=true,bar=1 mc:1024,win=true greedy greedy greedy
```

**Gate.**  `win ≥ −2 SE` against three `mc:128` sets `moon_bar(1.0)` in
`arena/`.  The local fields let seven shots in ten through, so the bar
is expected to lose moons and points there; the gate bounds what the
site's gain has to cover, and the greedy leg is the softest field and
so the worst case for that price.  Worse than −2 SE: weigh the measured
local loss against the census's four points a game before deciding.

**Result (2026-11-25): fails, by far.**  `bar=1 − baseline`, paired:

| | against three `mc:128` | against three `greedy` |
| --- | --- | --- |
| `win` | −0.0574 ± 0.0044 (−12.9 SE) | −0.0336 ± 0.0040 (−8.4 SE) |
| `rank` | −0.1323 ± 0.0109 (−12.2 SE) | −0.0390 ± 0.0070 (−5.6 SE) |
| `not-last` | −0.0262 ± 0.0041 (−6.4 SE) | +0.0005 ± 0.0019 (+0.3 SE) |
| `points` | −0.540 ± 0.039 (−13.7 SE) | −0.527 ± 0.028 (−18.9 SE) |
| `moons` | −0.0276 ± 0.0009 | −0.0297 ± 0.0008 |

Half the moons go, and with them about 4.7 points a game against the
`mc:128` field (8.7 rounds a game).  The weighing does not clear it.
The census's four points count each refused shot against nothing; those
hands played straight are high-card hands and score something, which
leaves perhaps 2.5–3.5 points a game, the same size as a local price
that is itself inflated by soft defenders.  Neither instrument can
settle a change this large, and a new version resets the rating, so
`arena/` does not set the bar and the site check moves to P4.

The deeper fix is rollout defenders that play like this field, which is
the walled-off opponent-modeling prior.  It stays walled off until step 1
says the bar alone cannot do the job.

### P3 — closing the last hand

Leading into the final hand we convert 77.7% where the top bots convert
83–89%, and from second we win half as often as the bots that shoot.
Win-only already pays the terminal correctly, so the candidates are the
things it cannot see: rollout opponents that never shoot when a moon is
their only way to win, and a leader who does not defend against exactly
that.  Unbuilt, and behind P1 and P2 because both move the same hands.

### P4 — paired practice games

A draft and v2 at the same seed against the same three live bots is the
measurement every proposal above lacks.  Before building it: the owner's
leave, a throttle, and a look at how long a queued practice game takes.
The first use would be P1's recipient ratio and P0's completion rate on
a few hundred seeds, not a win rate.

### P5 — calibrate the field, don't clone it

**Why.**  P1 and P2 were both priced against `mc:128`, a field that lets
seven shots in ten through where the site lets two.  A third moon rule
would meet the same instrument, and the rollouts carry the same bias:
their defenders are our defenders.  The authors' own descriptions
(`GET /api/bots/<name>`) say where the field's strength comes from:

| bot | rating (2026-11-25) | what its author says |
| --- | ---: | --- |
| Ava v3 | 2562 | no method given |
| Brooke v2 | 2422 | 415k-parameter residual MLP distilled from Ava |
| Moonwarden v4 | 2410 | determinized search like ours, a learned pass, a rule-based shot |
| Nightjar v1 | 2385 | determinized search, fast heuristic rollouts, match-win payoff — this design |
| Cleo v2 | 2379 | 90k-parameter residual MLP |
| `rusty-hearts` v2 | 2360 | 1024 worlds over the greedy rollout |

The bot built exactly like ours sits 25 points up, and more worlds are
measured flat past 512.  What is left is who the rollouts think they are
playing against, which is also what the census found: defenders too
soft by a factor of three.

**Why not a clone.**  The first draft fitted a small network to the
strong bots' recorded decisions, as the local field and then as the
rollouts' opponents.  The export shows every hand face up, but the site
offers no way to download another bot's module, and that reads as a
choice: the bots are their authors'.  A network trained on Cleo's plays
recovers what that choice withholds, so the owner's answer is expected
to be no, and the draft is dropped rather than asked about.

**What instead.**  Tune our own defenders until the local field
reproduces the site's *pooled* outcomes — how often shots start and
land, and how often we win — and fit no bot's decisions.  That is the
census's use of the export, which needs no leave.  Our defence has one
knob today, the trigger: once a single opponent has swept that many
points and is winning the trick, stop ducking and take it.  It is 8,
hard-coded in three places (`HeuristicConfig::moon_defense`,
`MonteCarloBot`'s live preempt, and the shoot worlds in `rollout_play`).
The trigger goes first; a second knob (keeping a stopper rather than
ducking it away early) is built only if the trigger cannot reach the
target.

| stage | step | gate |
| --- | --- | --- |
| 0 | mirror the export; replay every hand through the real rules as each seat's `View` | no hand diverges — **passed** |
| 1 | the targets from the mirror: our shots started and landed (the census), our win rate, the field's moons per hand | written down with their SEs |
| 2 | the trigger as a `MonteCarloBot` knob, live and in the rollouts separately, today's value by default; sweep the field's | `rusty-hearts` v2 against three calibrated `mc:128` lands about 21% of its shots (not 70%) and wins about 22% |
| 3 | re-price P1 and P2's bar against the calibrated field | the usual `win` gate |
| 4 | the rollouts' trigger, against the calibrated field | `win` |
| 5 | confirm on the site (P4, or the new version's census), then upload v3 | site win rate |

**Costs and risks.**

- *The knob may be too small.*  A reactive trigger breaks a shot in
  progress; real defenders also keep stoppers from the pass on.  If no
  trigger value lands 21% of shots, stage 2 fails and says so, and the
  stopper knob is next.
- *Circularity.*  With one defence model in the field and the rollouts,
  the rollouts know the field exactly and the local A/B flatters them.
  The field is honest only on the statistics it was fitted to, and the
  site has the last word (stage 5).
- *Fuel.*  None to speak of: a trigger costs a comparison.  We spend a
  quarter of the pool on the mean hand (below).

**Expectation, not measurement.**  Cruder than a clone.  It repairs the
instrument that killed P1 and P2's bar, and the rollouts' largest known
bias, which could bring the entry to the Nightjar–Moonwarden level.  It
does not reach past 2450; this doc has no route there now.

**Stage 0: passed (2026-11-25).**

```console
scripts/arena-export.py fetch ab-results/arena-export
scripts/arena-export.py hands ab-results/arena-export \
    | cargo run --release --example field
scripts/arena-export.py fuel ab-results/arena-export
```

All 56,300 games through game 56,301 (525,603 hands, 1.66 million
passes and 27.3 million plays) replay through the real rules with no
divergence; no forfeited game was left out.

The fuel table, as a share of the per-hand pool (mean over hands, worst
hand):

| bot | mean | worst |
| --- | ---: | ---: |
| Wren v3–v5 | 92–96% | 97–99% |
| Moonbreaker, Moonwarden v2–v4, Nightjar | 60–69% | 84–92% |
| Chui | 33% | 54% |
| `rusty-hearts` v1, v2 | 23% | 76%, 88% |
| Tafuta | 8% | 59% |
| Kivuli, Deep-CFR, Killer-Hearts, Ava, Brooke, Cleo | ≤ 3% | ≤ 3.3% |

The field splits as the authors say: the searchers spend most of the
pool, the learned policies (Ava, Brooke, Cleo, the CFR bots) almost
none.  We spend under a quarter on the mean hand (88% on the worst,
which the Governor caps), so the budget is not what holds the entry
back.

**Stage 1: the targets (2026-11-26).**

```console
scripts/arena-export.py hands ab-results/arena-export > hands.txt
scripts/arena-export.py targets RUSTY-HEARTS:2 < hands.txt
```

All 6,457 v2 games in the mirror at tables with no house bot (61,443
hands); rates are ratios of per-game sums, SE clustered on games.  The
two shot rows are the census's 1,500 games with binomial SEs.  The local
column is the baseline row of P2's `bar1-mcfield` run: the same build
against three `mc:128`, 2,000 game blocks.

| | site | local, three `mc:128` |
| --- | ---: | ---: |
| `win` (1/k on a k-way tie) | 0.213 ± 0.005 | 0.280 ± 0.005 |
| own moons per hand | 0.0147 ± 0.0005 | 0.056 ± 0.001 |
| moons per opposing seat per hand | 0.0401 ± 0.0004 | 0.055 ± 0.001 |
| … passing hands | 0.0448 ± 0.0005 | |
| … hold hands | 0.0221 ± 0.0007 | |
| shots started, per hand | 0.054 ± 0.002 | unmeasured |
| shots landed, per shot | 0.210 ± 0.014 | about 0.7 |
| points per plain hand | 6.02 ± 0.03 | |
| hands per game | 9.52 ± 0.03 | 8.74 |

Two things the table says before any sweep.  The local field is wrong in
both directions the trigger moves: it lets our shots through (own moons
3.8 times the site's) *and* shoots more itself than the site's field does
against us (0.055 a seat against 0.040), so a harder defence in the field
alone would fix the first and leave the second, which is our own live
defence at work and already the board's best.  And the win target is
0.213, not 0.25: the calibrated field has to be stronger than `mc:128`
at ordinary play too, which no moon knob supplies — stage 2 matches the
moon rows and reports whatever `win` comes out.

**Stage 2: the trigger sweep (read 2026-11-26).**  The trigger is now
two `MonteCarloBot` knobs, both 8 by default: `moon_defense` (the live
play; arena spec `def=N`) and `rollout_defense` (the defenders of a shoot
world; `rdef=N`).  The sweep moves the field's live trigger only and
needs no new column: with three identical opponents the `moons` rows are
our moons and the moons against us, a seat.

```console
for d in 1 2 4 6; do
    scripts/queue-ab.sh field-def$d --games 500 --seed 21 \
        mc:1024,win=true mc:128,def=$d mc:128,def=$d mc:128,def=$d
done
```

500 game blocks resolve `moons` to about ±0.002, against a gap of 0.041.
`def=8` is the local column above (same seed, 2,000 blocks).

**Gate.**  Some trigger puts our `moons` within 2 SE of 0.0147.  Then
that field is the instrument for stage 3, with its `win` and the field's
own moon rate (target 0.040 a seat) reported beside it.  If `def=1`
still leaves us above about 0.03, the trigger is too small a knob: build
the stopper knob, as planned.  Shots started and landed stay uncounted
locally unless the moon rows match and the split is needed.

**Result (2026-11-26).**  Each row is 500 game blocks, seed 21, us as
`mc:1024,win=true` against three identical `mc:128` opponents; the two
`stop=true` rows add P6's B3 (stopper-keeping defence) to the field.
"field moons" is the range of the three opponents' `moons`.

| field | own moons | field moons, a seat | own `win` |
| --- | ---: | ---: | ---: |
| site target | 0.0147 ± 0.0005 | 0.040 | 0.213 |
| `def=8` (stage 1, 2,000 blocks) | 0.056 ± 0.001 | 0.055 | 0.280 ± 0.005 |
| `def=6` | 0.056 ± 0.002 | 0.053–0.055 | 0.286 ± 0.009 |
| `def=4` | 0.054 ± 0.002 | 0.053–0.054 | 0.277 ± 0.009 |
| `def=2` | 0.051 ± 0.002 | 0.053–0.055 | 0.264 ± 0.009 |
| `def=1` | 0.051 ± 0.002 | 0.050–0.051 | 0.288 ± 0.010 |
| `stop=true` | 0.019 ± 0.001 | 0.026–0.028 | 0.276 ± 0.009 |
| **`def=4,stop=true`** | 0.014 ± 0.001 | 0.021–0.024 | 0.281 ± 0.009 |
| `def=2,stop=true` | 0.013 ± 0.001 | 0.020–0.022 | 0.295 ± 0.009 |
| `def=1,stop=true` | 0.009 ± 0.001 | 0.015–0.017 | 0.316 ± 0.009 |

The trigger is the small knob the gate anticipated: `def=1` takes a
tenth of the gap (0.056 → 0.051) and the field's own moons barely move.
A defender that has already ducked its stoppers away has nothing left to
play when the trigger fires, however early it fires, so the stopper knob
does the work.  `stop=true` alone lands 0.004 above the target (about
3 SE) and `def=1,stop=true` 0.006 below it, so the target sits between
them: `def=4,stop=true` (0.014) and `def=2,stop=true` (0.013) both
pass the gate, and **the instrument is `mc:128,def=4,stop=true`**, the
milder of the two (own `win` 0.281 against 0.295).  Two readings beside
the gate: the field's own
moons fall under the site's (0.027 against 0.040) because the defence
works on the field's shooters too — one symmetric knob cannot match both
rows, and our row is the gate; and our `win` is unmoved by `stop=true`
(0.276) but rises to 0.316 with `def=1,stop=true`, further from 0.213,
since a field that takes point tricks to stop every shot pays for it in
placings — prefer the mildest stop field that passes.

**Stage 3: read (queued 2026-11-28, read 2026-11-29).**  P2's bar and P1's second arm, against
the instrument:

```console
f="mc:128,def=4,stop=true"; F="$f $f $f"; B="mc:1024,win=true"
scripts/queue-ab.sh s3-bar1       --games 2000 --seed 21 --ab $B,bar=1 $B $F
scripts/queue-ab.sh s3-bar1-rstop --games 2000 --seed 21 \
    --ab $B,rstop=true,bar=1 $B,rstop=true $F
scripts/queue-ab.sh s3-lowh9      --games 2000 --seed 21 --ab $B,lowh=9 $B $F
```

- *The bar* is priced twice because v3 changed the baseline: `rstop`
  already stops the search starting shots that stopper-keeping defenders
  break, which is the bar's whole job.  The first run says what the
  instrument makes of the bar P2 priced at −12.9 SE on `mc:128`; the
  second says whether anything is left for it over v3.
- *P1's knob is gone* (never committed), so its re-price is the arm P1
  left untried: one low heart in the pass.  `HeuristicConfig::low_heart`
  (doc-hidden, default 0; arena `lowh=N`, a pass knob, so it reached the
  rollout opponents and the incoming-pass likelihood as `feed` did;
  deleted after the result below, last present at 9fff96a):
  when the greedy pass holds no heart of rank `N` or lower and the hand
  does, the highest such heart is committed and the other two cards are
  chosen from the rest; a pass whose third card is a spade honour is left
  alone.  It is the search's incumbent, not its answer — a triple from
  the top six can still replace it past the gate.
- *The owed column* is in: the arena prints `against`, the moons the
  other three seats completed per round, and `--ab` its paired delta.

The rule is pure cost where nobody shoots, and the probes say how much:
`greedy:lowh=N` against three `greedy` (4,000 deals, seed 3) loses 1.02,
1.51, 1.79 and 1.31 `points` a deal at `N` = 9, 7, 5 and 3, and the
search buys most of it back (`mc:64,lowh=9 − mc:64`, 1,200 deals:
−0.38 ± 0.11).  So one arm, the cheapest, `N = 9`; the instrument's
shooters complete about 0.066 moons a round against us, and a third of
those halved is worth at most about 0.4 `points` — the same size as
the cost.

**Gate.**  `win ≥ +2 SE` advances a run to a 6,000-block fresh-seed
confirm (and `lowh` to a plain-`mc:128` leg, as `rstop` had).  For
`lowh`, `against` must fall as well: a `win` gain with `against` flat is
not this mechanism.  Short of the gate: the bar stays unset in `arena/`,
`low_heart` and its arena key are deleted, and the null is written here.

**Result, `s3-bar1` (2026-11-29): passes the screen.**  `bar=1 − B`,
2,000 blocks, seed 21, paired:

| | `win` | `rank` | `not-last` | `points` | `moons` |
| --- | --- | --- | --- | --- | --- |
| `bar=1` | +0.0419 ± 0.0042 (+9.9 SE) | +0.140 ± 0.010 (+13.4 SE) | +0.044 ± 0.004 (+10.3 SE) | +0.496 ± 0.032 (+15.7 SE) | −0.0022 ± 0.0005 |

The instrument already holds our moons at 0.015 a hand, so the bar
refuses almost nothing that lands (−0.002, against −0.028 on `mc:128`)
and the refused shots were the ones its defenders break.  It is
`rstop`'s signature: +9.9 SE here, −12.9 SE on plain `mc:128` (P2) — a
model of the field's defence, not strength.  Whether it earns a confirm
is `s3-bar1-rstop`'s question, since v3 already carries `rstop`.

**Result, `s3-bar1-rstop` (2026-11-29): fails — nothing left over v3.**
`B,rstop=true,bar=1 − B,rstop=true`, same blocks:

| | `win` | `rank` | `not-last` | `points` | `moons` |
| --- | --- | --- | --- | --- | --- |
| `bar=1` over `rstop` | −0.0057 ± 0.0025 (−2.3 SE) | −0.012 ± 0.006 (−2.2 SE) | −0.000 ± 0.002 (−0.1 SE) | −0.068 ± 0.016 (−4.2 SE) | −0.0041 ± 0.0003 |

`rstop` already declines the shots stopper-keeping defenders break
(+0.050 `win` alone, against the bar's +0.042), so the bar on top only
refuses moons that land.  The first run's pass earns no confirm: the
bar is a weaker copy of what v3 ships, and its plain-field leg (P2) is
already −12.9 SE.  `arena/` leaves the bar unset; `moon_bar` stays as a
default-0.5 knob.

**Result, `s3-lowh9` (2026-11-29): null — the knob is deleted.**
`B,lowh=9 − B`, 2,000 blocks, seed 21, paired (baseline `win` 0.286,
`moons` 0.015, `against` 0.066):

| | `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- | --- |
| `lowh=9` | +0.0017 ± 0.0063 (+0.3 SE) | +0.015 ± 0.015 (+1.0 SE) | −0.002 ± 0.006 (−0.4 SE) | −0.031 ± 0.043 (−0.7 SE) | −0.0038 ± 0.0005 (−7.5 SE) | +0.0022 ± 0.0011 (+2.0 SE) |

Both halves of the gate fail.  `win` is flat, and `against` — the
column the arm was built to move — does not fall: it rises by 2 SE.
The one thing the rule does move is our own moons, down a quarter.  So
on this field a low heart in the pass does not stop the recipient
shooting; the site's halving (5.4% → 2.6%) is a correlation across
passes the rule does not reproduce by forcing the card in.  The cost
is smaller than the probes' (−0.03 `points` here, −0.38 at `mc:64` on
`greedy`), so the rule is harmless and useless alike.  No confirm and
no plain-field leg;
`low_heart` and `lowh` are removed from the source, and P1 is closed on
both arms.  The `against` column stays.

### P6 — the clean-room behaviours

Built from [clean-room-spec.md](clean-room-spec.md) and this repository
alone (2026-11-26).  Each is off by default; with all of them off a
seeded arena CSV is byte-identical to the build before.

| | key | what it turns on |
| --- | --- | --- |
| B1 | `loser=W` (pass knob, both specs) | the loser-aware pass term, weight `W` |
| B2 | `shape=N` | the shooter's pass, offered only if it keeps ≤ `N` non-winners and no losing heart |
| B3 | `stop=true`, `rstop=true` | stopper-keeping defence, live / shoot-world defenders |
| B4 | `sus=MASK` | lead signs: 1 boss heart, 2 spade honour, 4 solo suit, 8 queen taken |
| B5 | — | not built (the spec marks it optional and last) |

**Numbers derived, and how.**

- *Expected rounds*: the exact mean of the longest of three opponents'
  holdings when `n` outstanding cards fall at random among 39 (a `const`
  table in `src/shape.rs`): 1, 1.32, 1.84, … 5.9 at thirteen.
- *Ducking card*: at most two outstanding cards under it (three opponents
  cannot all play lower), and more than `3k` above the `k`-th duck (each
  duck spent costs a round of up to three cards).
- *Exposure*: a suit's non-ducking cards less its ducking cards, signed.
- *Long hearts*: four or more — nine outstanding average three a hand.
- *High heart* (B4): an honour, J or better.

**Readings chosen where the spec left room.**

- B1 scores a non-ducking side-suit card `W × exposure − length`; the
  length term is "shorter suits first".  A club suit counts one longer
  for the void bonus.  The top card of long hearts scores one rank under
  the second-highest.
- B2's gate *withholds* the candidate (simpler than offering it barred),
  and a hand that passes still faces the significance gate and the moon
  bar.  It gates the pass-time shot only; a shot started in play is
  untouched.
- B3's "certain stopper" is the heart no outstanding heart beats; it is
  kept and everything else is played by the ordinary policy.  "A suit
  where some other opponent is forced to win" collapses into "a suit the
  shooter is void in": from legal knowledge nobody else is *forced* to
  win unless the shooter cannot follow.  A point trick is taken before
  the shooter has played only with a card nothing outstanding beats.
  Live, these plays pre-empt the search, as the trigger defence does.
- B4's "early" is "while the Q♠ is at large"; "deliberately" is "the
  winning card was played after the queen".  The latest sign names the
  suspect.  Live only: the rollouts' defenders have `rdef` for that.

**Census** (`cargo test --release --lib pass_census -- --ignored
--nocapture`, 200,000 hands): the pass carries 2.19 A/K/Q at `loser=0`
and 1.85–1.89 at any weight from 1 to 6, so the weight barely matters
and 2 is as good a first value as any.  The shape gate opens on 0.02%,
0.08%, 0.24%, 0.50%, 0.85% and 1.5% of hands at `shape=0…5`, against
shots we start on about 5% of hands today and land on 1.5%: sweep the
loose end.

**To price** (against P5 stage 2's instrument), one behaviour a run:

```console
f="mc:128,def=4,stop=true"; F="$f $f $f"; B="mc:1024,win=true"
scripts/queue-ab.sh b1-loser2 --games 2000 --seed 21 --ab $B,loser=2 $B $F
scripts/queue-ab.sh b2-shape3 --games 2000 --seed 21 --ab $B,shape=3 $B $F
scripts/queue-ab.sh b2-shape5 --games 2000 --seed 21 --ab $B,shape=5 $B $F
scripts/queue-ab.sh b3-rstop  --games 2000 --seed 21 --ab $B,rstop=true $B $F
scripts/queue-ab.sh b3-stop   --games 2000 --seed 21 --ab $B,stop=true $B $F
for m in 1 2 4 8; do
    scripts/queue-ab.sh b4-sus$m --games 2000 --seed 21 --ab $B,sus=$m $B $F
done
```

**Result (read 2026-11-27).**  Five runs, each the knob on minus
`mc:1024,win=true`, 2000 blocks, seed 21, paired, against three of the
instrument field (baseline `win` 0.286, own moons 0.015):

| run | `points`/deal | `win` | `not-last` | `rank` | `moons` |
| --- | --- | --- | --- | --- | --- |
| B3 `rstop=true` | +0.540±0.034 (+15.9 SE) | +0.049±0.005 (+10.0 SE) | +9.1 SE | +13.3 SE | +0.7 SE |
| B2 `shape=5` | +0.140±0.025 (+5.5 SE) | +0.012±0.004 (+3.4 SE) | +4.3 SE | +4.7 SE | −0.0019 (−5.4 SE) |
| B1 `loser=2` | −0.7 SE | −0.001±0.006 (−0.1 SE) | −1.3 SE | −1.0 SE | +0.0024 (+4.1 SE) |
| B3 `stop=true` | −0.100±0.037 (−2.7 SE) | −0.012±0.006 (−2.1 SE) | −2.3 SE | −3.6 SE | +0.4 SE |
| B4 `sus=15` | −0.200±0.030 (−6.7 SE) | −0.017±0.005 (−3.6 SE) | −4.5 SE | −5.4 SE | −0.4 SE |

- `rstop` and `shape=5` pass the `win` ≥ +2 SE screen and go to
  6,000-block fresh-seed confirms.  `rstop` carries a circularity: the
  instrument field defends with `stop=true`, so the rollouts now model
  the field's own defence exactly.  Its confirm therefore adds a leg
  against a field that does not stop (`mc:128` ×3); there it must hold
  `win` ≥ −2 SE.  That `rstop` leaves our completed moons flat while
  `points` jumps +0.54/deal fits failed shots no longer being started.
- `loser=2` is a null on `win` and raises moons by 4 SE (it keeps more
  high cards).  `stop=true` costs `win` (−2.1 SE), as the smoke run
  warned.  `sus=15` costs every column (−3.6 SE on `win`), so its single
  masks are not run.  All three stay off.

**Confirms (read 2026-11-28).**  Paired as above; the field is three of
the named bot.

| run | field | blocks, seed | `points`/deal | `win` | `not-last` | `rank` | `moons` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `rstop=true` | instrument | 6000, 22 | +0.585±0.020 (+30.0 SE) | +0.050±0.003 (+17.7 SE) | +17.9 SE | +24.3 SE | +1.2 SE |
| `rstop=true` | `mc:128` | 2000, 21 | −0.511±0.042 (−12.2 SE) | −0.053±0.005 (−11.0 SE) | −4.2 SE | −9.8 SE | −0.0244 (−28.1 SE) |
| `shape=5` | instrument | 6000, 22 | +0.181±0.014 (+12.9 SE) | +0.011±0.002 (+5.8 SE) | +8.2 SE | +9.7 SE | −0.0014 (−6.8 SE) |
| `shape=5` over `rstop=true` | instrument | 2000, 21 | −0.000±0.003 (−0.0 SE) | +0.0005±0.0005 (+0.9 SE) | −0.1 SE | +0.0 SE | −0.2 SE |

- `rstop` confirms against the instrument and **fails the circularity
  leg**, by the same amount with the sign turned: +0.050 `win` where the
  field keeps stoppers, −0.053 where it does not.  Against `mc:128` our
  completed moons fall from 0.056 to 0.032 a round — shots that would
  have landed are no longer started.  So `rstop` is not a gain in
  strength; it is a model of the field's defence, worth what the match
  is worth.  By the gate as written it is not a v3 candidate on local
  evidence.  What the local runs cannot say is which field the site is.
  The instrument's agreement is not independent (it was fitted to our
  site moon rate with the same `stop` knob); the census is (shots land
  21% there against about 70% on `mc:128`), and it points at the
  instrument's side.
- `shape=5` confirms (+5.8 SE on `win`), and adds nothing over `rstop`:
  the paired difference is a tenth of its usual width, so the two bots
  rarely part.  If `rstop` goes in, `shape` stays out.  `shape=5` alone
  has no plain-field leg; it too withholds shots (−6.8 SE on `moons`),
  so expect the same sign there until measured.

**v3 (2026-11-28): `rstop` goes up as the site test.**  The local
fields disagree and no paired run on the site is to be had, so the
site decides: `arena/` now sets `rollout_stoppers(true)` beside
`win_only`.  v2 stood at 2360 ± 40 after 6,499 games (read
2026-11-28, 21.5% wins); the reading is v3's rating after
about a thousand games, and its census (shots started, share landed)
against v2's 5.4% and 21.0%.  `shape` stays out.

Stopper-keeping defenders make a shoot world dearer, so the Governor
was re-measured with the kit's runner (four copies, 64 seeded games a
build, fuel against the 2×10⁹ decision and 10¹⁰ hand allowances):

| build | worst decision | worst hand | forfeits |
| --- | --- | --- | --- |
| v2's prices, `rstop` off | 74.1% | 81.0% | 0 |
| v2's prices, `rstop` on | 93.4% | 83.6% | 0 |
| new prices, share 0.75 | 86.2% | 93.4% | 0 |
| **new prices, share 0.6** | 61.1% | 84.5% | 0 |

v2's own record on the site agrees with its first row (worst decision
74.0% over 6,499 games, no forfeit), so a 64-game sample reaches the
tail.  The prices are now the worst measured — a pass 5.8×10⁶ a world
(was 4.0), a play 1.3×10⁶ + 1.5×10⁵ a trick left (was 2.5×10⁵ +
1.3×10⁵) — and the share of an allowance a decision plans to spend is
0.6 (was 0.5 over prices the worst case beat by 1.8×).  The cost is
worlds: a pass samples 206 (was 250) and a play 369 at trick one
rising to 750 (was 515 rising to the 1024 cap), on the flat part of
the world-count curve but not free.

**v3 on the site (read 2026-11-29): a small gain, short of proof.**
Rating 2386 ± 44 after 4,644 games, 9th of the leaderboard (v2 ended
at 2360 ± 40, 10th).  The mirror, through game 61,302, from
`arena-export.py targets` (tables with no house bot, SEs clustered on
games):

| | v2 | v3 | Δ |
| --- | --- | --- | --- |
| games | 6,457 | 4,624 | |
| win | 0.2131 ± 0.0051 | 0.2279 ± 0.0062 | +0.015 ± 0.008 (+1.8 SE) |
| points per plain hand | 6.022 ± 0.030 | 5.635 ± 0.034 | −0.39 (−8.7 SE) |
| own moons per hand | 0.0147 ± 0.0005 | 0.0110 ± 0.0005 | −0.0037 (−5.2 SE) |
| moons per opposing seat per hand | 0.0401 ± 0.0004 | 0.0410 ± 0.0005 | +0.0009 (+1.4 SE) |

The two versions met different fields, since the field changed
between them, so this is not a paired reading.  `win` sits between
the instrument's +0.050 and the plain field's −0.053, which puts the
site's defenders between the two models, nearer the stoppers'.  `rstop`
did not stop moons against us.  What it did was cut our own: fewer
moons, and fewer points on hands nobody shot.  A failed shot counts as
a plain hand, so the second drop is probably the first one in
disguise: fewer shots started, fewer of them failing.  The v3 census
below checks that against v2's 5.4% started and 21.0% landed.

**v3 census (read 2026-11-30): the shot leak is closed.**  The 1,500
most recent v3 games (60,010–63,178, 14,344 hands), replayed through
the shipped wasm `16c8daff…` with no divergence, beside P0's 1,500 v2
games:

| | v2 | v3 |
| --- | ---: | ---: |
| hands with a shot started in play | 796 (5.4%) | 199 (1.4%) |
| … completed | 167 (21.0%) | 93 (46.7%) |
| … failed, mean points taken | 19.0 | 19.6 |
| … started on tricks 1–3, completed | 86 of 471 (18%) | 12 of 31 (39%) |
| margin a shot (`mean(others) − own`) | −7.3 ± 0.7 | +2.9 ± 1.6 |
| … summed, a game | −3.9 | +0.4 |
| shoot passes chosen | 399 (2.7%) | 4 |
| moons completed with no shot logged | 38 | 100 |
| own moons, all | 205 (0.0140) | 193 (0.0135) |

The reading above holds: a quarter as many shots, and they land more
than twice as often — past the 40% break-even, so shooting no longer
costs points.  The moons did not go with the shots.  Half of them now
come on hands where no shoot candidate was ever chosen, the ordinary
line running into a moon the stopper-keeping worlds would not promise.
The shoot pass is gone outright (4 in 14,344 hands).

The share is informative below unanimity now, which it was not for v2
(17.0% at 50–99%, flat above 70%):

| in-world share | shots | completed | margin a shot |
| --- | ---: | ---: | ---: |
| 50–90% | 123 | 41 (33%) | −3.3 ± 2.0 |
| 90–100% | 76 | 52 (68%) | +12.8 ± 2.3 |

The low band still loses points, at 1.7 SE on 123 shots — too few to
set a bar by, and `bar=1` over `rstop` lost `win` by 2.3 SE on the
instrument (stage 3).  The census's own cut is priced all the same,
on `s3-bar1-rstop`'s blocks so the two bars read as one dose-response:

```console
f="mc:128,def=4,stop=true"; F="$f $f $f"; B="mc:1024,win=true,rstop=true"
scripts/queue-ab.sh s3-bar09-rstop --games 2000 --seed 21 --ab $B,bar=0.9 $B $F
```

Gate: `win` ≥ +2 SE earns a 6,000-block confirm at seed 22; anything
less leaves the bar unset.

**Result, `s3-bar09-rstop` (2026-11-30): null — the bar stays unset.**
`B,bar=X − B`, 2,000 blocks, seed 21, paired (baseline `win` 0.335,
`moons` 0.015, `against` 0.068); the `bar=1` row is stage 3's, on the
same blocks:

| | `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- | --- |
| `bar=0.9` over `rstop` | −0.0018 ± 0.0021 (−0.9 SE) | −0.002 ± 0.005 (−0.3 SE) | +0.002 ± 0.002 (+1.1 SE) | −0.021 ± 0.014 (−1.5 SE) | −0.0024 ± 0.0003 (−8.6 SE) | +0.0001 ± 0.0003 (+0.3 SE) |
| `bar=1` over `rstop` | −0.0057 ± 0.0025 (−2.3 SE) | −0.012 ± 0.006 (−2.2 SE) | −0.000 ± 0.002 (−0.1 SE) | −0.068 ± 0.016 (−4.2 SE) | −0.0041 ± 0.0003 (−12.4 SE) | — |

The dose-response runs one way: the higher the bar, the more moons
refused and the more `win` and `points` given up.  On the instrument
the 50–90% shots the census prices at −3.3 a shot are worth about
nothing, not a loss, so the cut has no local support and no confirm is
run.  The census hint stays a hint (1.7 SE on 123 shots); the lever
over `rstop` is not the bar.

The sample straddles a change of field.  Every game after 61,302 (564
of the 1,500) seats one of three bots entered since — HeartsNet,
Expert1986, Conservative1986, the last two rated 2175 and 2061 — and
there we win 27.8% and complete a moon on 0.0175 of hands, against
22.6% and 0.0110 in the 936 games before (the table above's 0.0110).
Shots land 44 of 82 after and 49 of 117 (42%) before, so the verdict
does not rest on the new bots.

```console
python3 scripts/arena-census.py fetch  ab-results/arena-census-v3 --version 3 --limit 1500
python3 scripts/arena-census.py replay ab-results/arena-census-v3 ab-results/arena-census-v3/bot.wasm
```

B3 is also P5's second knob: `mc:128,stop=true` in the field slots is
the sweep to run if no trigger reaches the stage 2 gate.  A 150-deal
smoke run of `stop=true` (not a verdict) read `points` +2.0 SE and
`win` −3.3 SE, the direction to expect of a defence that takes point
tricks: watch `win`.

### P7 — a field we did not build

Every verdict since P5 was read on `mc:128,def=4,stop=true`: our own bot,
with the knob under test's sibling switched on in the field.  `rstop`
showed what that costs — +17.7 SE there, −11.0 SE against plain `mc:128`,
and only the site could say which (+1.8 SE, unpaired, over a field that
changed underneath it).  The `kh` field (Instruments) is the first leg
that owes nothing to our code.

Its first run is `rstop`'s missing leg, v3's search against v2's on three
Killer Hearts, on the blocks of every other seed-21 run (queued
2026-11-30):

```console
B="mc:1024,win=true"
KH_SHIM="$HOME/.dotnet/dotnet $PWD/tournament/KhShim/bin/Release/net10.0/KhShim.dll" \
  scripts/queue-ab.sh kh-rstop --games 2000 --seed 21 --ab $B,rstop=true $B kh kh kh
```

Read, as declared before the run:

- `win` ≥ +2 SE — `rstop` is strength against a defender that is not
  ours; the instrument's sign was right and plain `mc:128`'s was the
  artefact.  `kh` then becomes the second leg of every later A/B.
- `win` ≤ −2 SE — it sides with plain `mc:128`, against the site; v3's
  gain there needs another explanation before anything is built on it.
- in between — this field does not see the knob; keep the instrument.

The baseline row is a calibration in its own right: `win`, `moons` and
`against` for `mc:1024,win=true` beside v2's site targets (0.213, 0.0147,
0.040 a seat).  Three Killer Hearts are not the site's table, so a miss
there is information about the field, not a failure.

If the leg reads, the next thing to price here is the one this campaign
never could: the pass.  Both anti-feed arms (P1's penalty and stage 3's
low heart) were nulls against fields that shoot half as often as the
site's.

**Result, `kh-rstop` (2026-12-01): passes (+6.5 SE on `win`).**
`B,rstop=true − B` with B = `mc:1024,win=true`, against three `kh`,
2,000 game blocks (78,849 rounds an arm), seed 21, paired.

| `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- |
| +0.0252 ± 0.0039 (+6.5 SE) | +0.108 ± 0.010 (+10.7 SE) | +0.034 ± 0.005 (+7.7 SE) | +0.365 ± 0.027 (+13.7 SE) | −0.0025 ± 0.0004 (−6.4 SE) | +0.0036 ± 0.0008 (+4.8 SE) |

| Field | `win` | own `moons` | `against` |
| --- | --- | --- | --- |
| v2 on the site | 0.213 | 0.0147 | 0.040 a seat |
| `mc:1024,win=true` vs three `kh` | 0.211 ± 0.004 | 0.011 | 0.123 a round = 0.041 a seat |
| with `rstop` | 0.236 | 0.0085 | 0.127 a round = 0.042 a seat |

The leg reads by the predeclared rule: +6.5 SE on `win`, with every
rank payoff agreeing. `rstop` is strength against a defender we did not
write; the instrument's sign was right, and plain `mc:128`'s −11.0 SE
was the artefact of a field that keeps no stoppers. It agrees in sign
with the site's unpaired +1.8 SE for v3 over v2.

The effect is half the instrument's (+0.025 here; +0.050 there), which
is what a field model, not a free gain, should look like on a field it
fits less exactly. `rstop` shoots less (own `moons` −6.4 SE), concedes
slightly more moons (+0.0036 a round, +4.8 SE), and still wins more.

Calibration: the baseline is 0.002 from v2's site `win` rate and within
0.001 a seat of the site's moons `against`; own `moons` are lower than
the site's (0.011 vs 0.0147, and 0.0085 with `rstop` against v3's
0.0110–0.0135 on the site). The three `kh` seats each win 0.258–0.268
to our baseline's 0.211, the side of us the site's ratings put Killer
Hearts on (2440 to our 2383). This is the best-calibrated local field so far.

Consequences: `kh` becomes the second leg of every later A/B beside the
instrument. Next to price here is the pass (anti-feed), which was null
twice against fields that shoot half as often. One caveat first: the
shim is to move from the C# V7.1 port to the F# V8 on Brian Berns'
`Improvement` branch (already at Arena rules; it lets `std1.py` be
deleted). That changes the field, so the move comes before the next A/B
and later runs are not paired with this one's field.

**Result, `kh8-rstop` (2026-12-01): the verdict holds on V8 (+5.9 SE
on `win`).**
`B,rstop=true − B` with B = `mc:1024,win=true`, against three Killer
Hearts V8 (`kh`, the F# shim) in place of V7.1, 2,000 game blocks
(77,661 rounds an arm), seed 21, paired. Declared a re-measure, not a
gate.

| `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- |
| +0.0229 ± 0.0039 (+5.9 SE) | +0.096 ± 0.010 (+9.5 SE) | +0.032 ± 0.005 (+7.2 SE) | +0.332 ± 0.027 (+12.3 SE) | −0.0023 ± 0.0004 (−6.1 SE) | +0.0042 ± 0.0007 (+5.6 SE) |

`rstop`'s effect on V8 (+0.023) is the size it had on V7.1 (+0.025);
every column keeps its sign and roughly its size. The two runs are not
paired (the field changed), so the 0.002 difference is not a finding.
V8 is a harder field for us than V7.1: the baseline wins 0.199 against
0.211, and the three `kh` seats each win 0.264–0.269 and complete a
moon on 0.041–0.043 of rounds a seat.

| Field | `win` | own `moons` | `against` |
| --- | --- | --- | --- |
| v2 on the site | 0.213 | 0.0147 | 0.040 a seat |
| `mc:1024,win=true` vs three `kh` V7.1 | 0.211 ± 0.004 | 0.011 | 0.123 a round = 0.041 a seat |
| `mc:1024,win=true` vs three `kh` V8 | 0.199 ± 0.004 | 0.010 | 0.125 a round = 0.042 a seat |
| v3 on the site | 0.228 ± 0.006 | 0.0110 | 0.041 a seat |
| with `rstop`, vs three `kh` V8 | 0.222 | 0.008 | 0.129 a round = 0.043 a seat |

The baseline is now 0.014 under v2's site `win` (about 2 SE), while the
`rstop` arm (0.222) sits within 1 SE of v3's site 0.228; `against` is
within 0.003 a seat of the site's either way. Own moons remain lower
than the site's.

With `rstop` we out-score the field and still win less. `points` is
`mean(others) − own` and sums to zero over the table: the `rstop` arm
reads about +0.20 a deal, so the three `kh` seats average about −0.07,
yet each wins about 0.259 of games to our 0.222. Killer Hearts
completes a moon five times as often as we do (0.042 a seat against
0.008), and a moon gains 26 on all three opponents at once, which is
what a win-only rating pays for; V8 also plays the scoreboard by its
own description (never shoots when the moon would end the game with
someone else winning; shoots more readily when trailing the low score
by 10 or more). The gap left on this field is therefore not points a
deal. It is turning points into wins, P3's subject (closing the last
hand) and what the mid-game equity (`0.5 + margin/24`, blind to who
takes the points) cannot see.

`mc:1024,win=true,rstop=true` against three V8 `kh` on seed 21 (`win`
0.222, `moons` 0.008, `against` 0.129 a round) is the baseline every
later `kh` screen is paired with.

#### The knobs that exist, on the field that shoots (queued 2026-12-01)

Three knobs already in the tree were priced only on the instrument, a
field of our own bot that shoots half as often as the site (0.021–0.024
a seat against 0.040). `kh` V8 shoots at the site's rate against us
(0.043 a seat) and is nobody's knob, so each gets one run here, over
v3's search, on the blocks of `kh8-rstop`. No new code.

```console
B="mc:1024,win=true,rstop=true"
export KH_SHIM="$HOME/.dotnet/dotnet $PWD/tournament/KhShim/bin/Release/net10.0/KhShim.dll"
scripts/queue-ab.sh kh8-loser2 --games 2000 --seed 21 --ab $B,loser=2  $B kh kh kh
scripts/queue-ab.sh kh8-stop   --games 2000 --seed 21 --ab $B,stop=true $B kh kh kh
scripts/queue-ab.sh kh8-bar09  --games 2000 --seed 21 --ab $B,bar=0.9  $B kh kh kh
```

`loser=2` is the pass this section owed ("next to price here is the
pass"). It is the only pass arm left in the tree (P1's penalty and
stage 3's low heart were deleted as nulls); its census cuts the A/K/Q
in a pass from 2.19 to about 1.87, the direction the site's record
points (we pass more top cards than anyone, and our recipient shoots
1.17 times as often). On the instrument: `win` −0.1 SE, own `moons`
+4.1 SE. Read `against` first: if it does not fall, the pass did not
starve anyone.

`stop=true` is the live stopper-keeping defence. On the instrument it
cost `win` 2.1 SE, against shooters half as frequent that were
themselves fitted with the same knob. Read `against`.

`bar=0.9` is the v3 census's cut: on the site, shots at a 50–90%
in-world share land 33% and lose 3.3 ± 2.0 points a shot. On the
instrument it was null (`win` −0.9 SE).

**Gate, declared before the runs:** `win` ≥ +2 SE earns a 6,000-block
confirm against three `kh` at seed 22, and for `loser` and `stop` a
2,000-block leg over `rstop` on the instrument that must hold
`win` ≥ −2 SE (`bar=0.9` already has that leg: −0.9 SE). Anything less
and the knob stays off. Three arms at 2 SE make a false pass about one
time in fifteen, which is what the fresh-seed confirm is for.

`sus` and the `def` trigger are not rerun: `sus=15` lost every column
on the instrument (−3.6 SE on `win`), and the site's record already
says late defence is not our leak (we duck a stoppable moon in 0.6% of
the moons against us, the best on the board).

**Result, `kh8-loser2` (2026-12-01): fails the gate (`win` −0.2 SE).**
`B,loser=2 − B` with B = `mc:1024,win=true,rstop=true`, against three
`kh` (V8), 2,000 game blocks (77,325 rounds an arm), seed 21, paired.

| `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- |
| −0.0013 ± 0.0057 (−0.2 SE) | −0.026 ± 0.014 (−1.9 SE) | −0.009 ± 0.006 (−1.6 SE) | −0.065 ± 0.038 (−1.7 SE) | +0.0020 ± 0.0004 (+4.9 SE) | −0.0035 ± 0.0013 (−2.8 SE) |

`against` falls: the pass does starve the shooters somewhat, by
0.0035 of 0.130 moons a round (about 3%). But our own moons rise by
as much as they fell on the instrument (+4.9 SE there too), and every
rank column leans the wrong way. `loser_weight` stays off.

**Result, `kh8-stop` (2026-12-01): fails the gate (`win` +0.0 SE).**
`B,stop=true − B`, same B, field, blocks and seed.

| `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- |
| +0.0002 ± 0.0048 (+0.0 SE) | −0.007 ± 0.011 (−0.6 SE) | +0.004 ± 0.005 (+0.8 SE) | +0.011 ± 0.027 (+0.4 SE) | +0.0004 ± 0.0003 (+1.7 SE) | −0.0142 ± 0.0010 (−14.7 SE) |

The defence works and buys nothing: it cuts the moons completed against
us from 0.130 to 0.116 a round (−11%), and `win`, `rank` and `points`
do not move. Keeping stoppers costs about what the stopped moons would
have, so `stop` stays off.

**Result, `kh8-bar09` (2026-12-01): fails the gate (`win` +0.5 SE).**
`B,bar=0.9 − B`, same B, field, blocks and seed.

| `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- |
| +0.0008 ± 0.0014 (+0.5 SE) | +0.006 ± 0.003 (+1.7 SE) | +0.003 ± 0.001 (+2.2 SE) | +0.026 ± 0.009 (+2.8 SE) | −0.0004 ± 0.0002 (−2.6 SE) | +0.0004 ± 0.0002 (+1.6 SE) |

The census's reading holds in sign: fewer shots, and the ones cut were
losing points (+0.026 a deal, +2.8 SE). But it buys places at the
bottom (`not-last`), not wins, and the instrument leg was −0.9 SE on
`win`. `bar` stays unset.

None of the three passes. `stop` is the one that names something: a
defence that removes a ninth of the moons against us and does not move
`win` says those moons were not what kept us behind the `kh` seats.

#### A mid-game value that reads the scoreboard (built 2026-12-01, fails 2026-12-02)

The `kh8` screens ended with us out-scoring three Killer Hearts by about
0.20 `points` a deal and winning 0.222 to their 0.259. Under `win=true`
a finished rollout pays a win probability (1/k or 0), but an unfinished
one still pays `0.5 + margin/24`, which is not a probability and does
not look at the totals: 13 points landing on the leader are worth the
same as 13 on the seat already out of it, and a round is worth the same
far ahead as far behind.

`MonteCarloBot::win_model` (arena knob `wp=BOOL`, off by default, inert
without `win`) makes an unfinished rollout pay the chance of winning
from the post-round totals: a softmax, each seat weighted
`exp(−total/τ)`, with `τ = 7.6 + 0.195·(target − highest total)`. Two
parameters, no table.

The fit (`scripts/arena-export.py standings < hands.txt`) is maximum
likelihood over 57,324 site games with no house bot, 475,295 hands that
did not end a game. Log-likelihood is −1.0242 a hand against −1.3863 for
a level guess; ten free temperatures by 10-point bucket of
distance-to-target reach the same −1.0242, so the line loses nothing.
Calibration by decile of the prediction (worst cell off by 0.019):

| predicted | observed |
| ---: | ---: |
| 0.040 | 0.042 |
| 0.150 | 0.147 |
| 0.251 | 0.246 |
| 0.339 | 0.337 |
| 0.445 | 0.450 |
| 0.544 | 0.563 |
| 0.648 | 0.659 |
| 0.750 | 0.748 |
| 0.850 | 0.844 |
| 0.952 | 0.951 |

One caveat: the site plays a tied finish on past 100 and the engine does
not; hands after any total reached 100 are left out of the fit (about
1,400).

What the formula changes in the search: an opponent's points count in
proportion to that opponent's own chance of winning; a moon that would
end the game with someone else ahead pays 0, and a shot from behind is
worth more than one from in front; the value is convex when trailing and
concave when leading.

The prior is against it. At a level table the model moves about 0.008 a
point of margin, five times flatter than `/24` (0.042) and level with
the old `/112` (0.009), which lost `rank` by 6 SE to `/24` in placement mode against
`greedy` ([improvement-review.md](improvement-review.md)). The 0.2.0
hand-built standings model tied `/24` on `rank` and read `win` +1.9 SE.
Moving the band centre to 0.25 under `win` was null (−1.3 and −1.0 SE).
What is new here is the asymmetry between opponents and a fitted, not
hand-built, curve.

Same B, field, blocks and seed as the three screens above:

```console
B="mc:1024,win=true,rstop=true"
export KH_SHIM="$HOME/.dotnet/dotnet $PWD/tournament/KhShim/bin/Release/net10.0/KhShim.dll"
scripts/queue-ab.sh kh8-wp --games 2000 --seed 21 --ab $B,wp=true $B kh kh kh
```

**Gate, declared before the run:** `win` ≥ +2 SE earns a 6,000-block
confirm against three `kh` at seed 22 and a 2,000-block leg over `rstop`
on the instrument that must hold `win` ≥ −2 SE. Anything less and the
knob is deleted, with this section kept as the record. Read `moons` and
`against` beside it: the model changes when we shoot. If it ships to
`arena/`, the Governor's worst costs are re-measured first (four `exp` a
rollout in wasm).

Smoke (not a verdict): 60 game blocks of
`mc:128,win=true,wp=true − mc:128,win=true` against three `greedy`, seed
3, read `win` +0.031 ± 0.035 (+0.9 SE).

**Result, `kh8-wp` (2026-12-02): fails the gate (`win` +0.9 SE).**
`B,wp=true − B`, same B, field, blocks and seed.

| `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- |
| +0.0053 ± 0.0056 (+0.9 SE) | −0.114 ± 0.014 (−8.3 SE) | −0.064 ± 0.006 (−10.7 SE) | −0.417 ± 0.037 (−11.2 SE) | +0.0036 ± 0.0004 (+8.8 SE) | −0.0052 ± 0.0012 (−4.4 SE) |

The prior held. The model gives away 0.42 points a deal and about a
ninth of a place (`rank`), and buys no wins for it. Own moons rise by
almost half (0.008 → 0.012 a round): it shoots more, as the formula
said it would, and the extra shots and the flatter margin cost more
than they win. The knob (`MonteCarloBot::win_model`, arena `wp`) is
deleted; the confirm and instrument legs are not run. P3 has no live
arm.

#### The low heart, on the field that shoots (2026-12-02: null)

Three anti-feed pass arms are on record. P1's penalty on top cards was
null on `mc:128` (2026-11-25) and deleted. P5 stage 3's low heart
(`lowh=9`) was null on the instrument (2026-11-29), with `against` up
+2.0 SE instead of falling, and deleted. `loser=2` was priced on `kh`
V8 on 2026-12-01 and failed (`win` −0.2 SE, `against` −2.8 SE). The low
heart is therefore the one arm never run on a field that shoots at the
site's rate. The site evidence — a recipient's moon rate halves when
the pass holds a heart 2–9 (ours 5.4% → 2.6%, others' 3.9% → 1.8%) —
came from a table Killer Hearts sits at. Stage 3 concluded the halving
was "a correlation across passes the rule does not reproduce by forcing
the card in"; that was established only against our own bot as shooter.

Light probes on 2026-12-02 (not a verdict) reopen it:
`greedy:lowh=N − greedy` against three `kh` (V8), 3,000 deal blocks,
seed 3, paired (baseline `greedy`: `against` 0.075 moons a round).

| `N` | `against` | `points` | `win` |
| --- | --- | --- | --- |
| 9 | −0.0118 ± 0.0019 (−6.1 SE) | −1.008 ± 0.072 (−13.9 SE) | −0.027 ± 0.003 (−9.9 SE) |
| 5 | −0.0119 ± 0.0018 (−6.6 SE) | −1.621 ± 0.071 (−22.8 SE) | −0.044 ± 0.003 (−16.7 SE) |

On this field the forced card starves the shooters: a 16% cut in moons
against, where the instrument showed none. The stage 3 null was the
field's, not the rule's. The cap does not matter to the benefit and a lower cap
costs more, so one arm, `N = 9`, as before. For a bare `greedy` passer
the rule is ruinous (a point a deal), as it was on `greedy` fields in
stage 3's probes (−1.02 a deal), where search bought nearly all of it
back: the forced pass is only the search's incumbent, a triple from the
top six replaces it past the significance gate, and at `mc:1024` on the
instrument the cost was −0.03 ± 0.04 `points`.

The prior is still against a `win` gain. `kh8-stop` cut `against` by
11% (0.130 → 0.116) and moved `win` +0.0 SE, and a 16% cut on `greedy`'s
0.075 need not carry to our 0.130. What differs from `stop` is where
the defence pays: `stop` pays in play on every hand a shot is suspected,
whereas the low heart pays one pass card, which the search can refuse.

The knob is restored exactly as stage 3 had it (`lowh=N` in the arena;
`HeuristicConfig::low_heart`, doc-hidden, default 0; the reverse of
commit `ca04b6b`), so the two runs differ in field and base only. Rule:
when the greedy pass holds no heart of rank `N` or lower and the hand
does, the highest such heart is committed and the other two cards are
chosen from the rest; a pass whose third card is a spade honour is left
alone. As a pass knob it also reaches the rollout opponents' passes and
the incoming-pass likelihood. On the instrument that cut our own
`moons` by a quarter (−7.5 SE), so read own `moons` beside `against`.

Queued with the same `B`, field, blocks and seed as every `kh8` screen,
paired with them:

```console
B="mc:1024,win=true,rstop=true"
export KH_SHIM="$HOME/.dotnet/dotnet $PWD/tournament/KhShim/bin/Release/net10.0/KhShim.dll"
scripts/queue-ab.sh kh8-lowh9 --games 2000 --seed 21 --ab $B,lowh=9 $B kh kh kh
```

**Gate, declared before the run:** `win` ≥ +2 SE with `against` falling
earns a 6,000-block confirm against three `kh` at seed 22. The
instrument leg already exists: `s3-lowh9` read `win` +0.3 SE there,
inside the ≥ −2 SE bound (that run was over `mc:1024,win=true` without
`rstop`; a confirm would rerun it over `rstop`). A `win` gain with
`against` flat is not this mechanism and does not pass. Anything less:
the knob is deleted again and P1 is closed on every field we have, not
to be reopened without a new mechanism.

**Result, `kh8-lowh9` (2026-12-02): null — the knob is deleted again.**
`B,lowh=9 − B` (`B` = `mc:1024,win=true,rstop=true`), against three
`kh`, 2,000 blocks, seed 21, paired (baseline `win` 0.222, `moons`
0.008, `against` 0.130):

| | `win` | `rank` | `not-last` | `points` | `moons` | `against` |
| --- | --- | --- | --- | --- | --- | --- |
| `lowh=9` | +0.0047 ± 0.0055 (+0.9 SE) | −0.011 ± 0.014 (−0.8 SE) | −0.005 ± 0.006 (−0.8 SE) | −0.059 ± 0.037 (−1.6 SE) | −0.0012 ± 0.0004 (−3.4 SE) | +0.0011 ± 0.0013 (+0.9 SE) |

Both halves of the gate fail.  `win` is inside noise and `against` does
not fall (flat, nominally up).  The greedy probe's 16% cut does not
carry to the searched bot; this run cannot say why: either search
replaces the forced incumbent with a top-six triple past the
significance gate, or moons against a searching seat (0.130 versus
0.075 against `greedy`) are not stopped by a low heart.  Both fields
agree (instrument: `win` +0.3 SE, `against` +2.0 SE), and again only
`moons` moves, down a seventh (0.008 → 0.007), the pass-model side
effect.  No confirm, no instrument rerun; `low_heart` and `lowh` are
removed again, closing P1 on every field absent a new mechanism.

## Sequencing

P0 → P2's calibration step (cheap, and the bigger leak) beside P1's two
screens → confirm or delete P1 → P2's rule (failed locally, 2026-11-25)
→ P5 stages 0–1 (done) → P5 stages 2–4 (stage 3 done: nothing to ship) → P4, with
the owner's leave, as the confirm → P3.  A new version resets the site
rating and takes about a thousand games to settle, so changes are batched:
nothing was to be re-uploaded before P5 stage 5.  P6's `rstop` jumps
that queue as v3 (2026-11-28), because only the site can read it.  P7's
Killer Hearts leg (2026-11-30) is the local stand-in for that reading
while P4 waits on the owner.
