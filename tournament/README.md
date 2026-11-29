# Cross-engine tournament vs brianberns/Hearts (Deep CFR)

`CfrShim` bridges this crate's driver to the Deep CFR model of
[brianberns/Hearts](https://github.com/brianberns/Hearts), the strongest
open-source Hearts player we know of.  The Rust side is
[`examples/vs_cfr.rs`](../examples/vs_cfr.rs), which mirrors Brian's own
benchmark methodology (`Hearts/Tournament.fs`): duplicate 2v2 deals scored
by the per-deal zero-sum payoff `mean(others' points) − own points`.

## Setup

Brian's repo is **GPL3**, so it is referenced in place as a sibling
clone and never vendored or redistributed (keeping the copyleft off this
tree):

```sh
cd ../..   # the directory containing hearts-engine
git clone --recurse-submodules https://github.com/brianberns/Hearts.git brianberns-Hearts
cd hearts-engine/tournament/CfrShim
dotnet build -c Release          # .NET SDK 10+; clone path overridable with -p:HeartsRepo=...
```

Without a system .NET, Microsoft's script installs one under `~/.dotnet`
(then call `~/.dotnet/dotnet`):

```sh
curl -sSL https://dot.net/v1/dotnet-install.sh | bash -s -- --channel 10.0 --install-dir ~/.dotnet
```

## Running

```sh
# polite smoke test against Brian's live server (default endpoint)
cargo run --release --example vs_cfr -- --deals 4 --throttle-ms 500

# full run against a locally hosted model (needs AdvantageModel.pt; run
# Brian's Hearts.Web.Harness, then point the shim at it)
cargo run --release --example vs_cfr -- --deals 10000 --throttle-ms 0 \
    --shim "dotnet tournament/CfrShim/bin/Release/net10.0/CfrShim.dll http://localhost:8080"
```

The trained model is not published; the default endpoint is Brian's
personal server at <https://www.bernsrite.com>.  **Keep runs against it
small and throttled.**

CSV runs retain compact pass traces in North/East/South/West order and
seat-tagged public plays grouped by trick, enough to audit pass-fed moons
and defense timing without another live-server replay.  Analyze a checkpoint
or completed run with `ruby tournament/analyze_csv.rb run.csv`.

## Protocol

One JSON request per line on the shim's stdin; one response per line on
stdout.  The shim replays the public history through Brian's own library
to rebuild his `InformationSet`, so nothing about his wire format is
reimplemented:

```json
{"kind":"play","seat":"N","dir":"left","hand":["QS","TH"],
 "outgoing":["2C","3C","4C"],"incoming":["AH","KH","QH"],
 "plays":[["E","2C"],["S","5C"]]}
{"card":"QS","legal":["2C","QS"]}
```

`legal` echoes Brian's legal-action set; `vs_cfr` compares it with ours on
every decision and aborts on any mismatch, so rules drift between the two
engines cannot silently skew results.  Seat letters, pass-direction names,
and card codes (rank char + `CDHS`) map one-to-one between the engines;
deal-level rules were verified identical (game-to-100, L/R/A/Hold
rotation, 2♣ leads, no first-trick penalties, add-26 moon scoring) with
one exception the drift detector caught: in Brian's engine the **Q♠ also
breaks hearts**; in ours only a heart does.  The shim overrides his
`HeartsBroken` flag to our semantics — it feeds only his legality mask,
not the model's input encoding — so both sides play under identical
rules, at the cost of denying his model a heart lead it was trained to
consider legal after a bare Q♠.  Results should note this caveat.

## Killer Hearts as a local field

`KhShim` puts [Killer Hearts](https://mark.random-article.com/hearts/on_hearts.txt),
Gerald Berns' rule-based program, behind the arena example as the bot spec
`kh`.  It compiles the engine sources of Brian's C# port (`KHearts/KHearts`
in the same sibling clone) in place; nothing is copied into this tree.
Unlike the Deep CFR model it runs entirely on this machine, so there is no
server to be polite to.

```sh
cd tournament/KhShim && dotnet build -c Release   # also needs python3
export KH_SHIM="dotnet $PWD/bin/Release/net10.0/KhShim.dll"
cargo run --release --all-features --example arena -- --games 40 kh kh kh kh
```

`KH_SHIM` is the command that starts the shim; unset, the example looks
for `dotnet` on `PATH` and the DLL under its own checkout.  A run queued
with `scripts/queue-ab.sh` builds in a fresh worktree that has no DLL, so
set `KH_SHIM` to an absolute path before queueing (pueue keeps the
environment of `pueue add`).

The four-`kh` table above is the check: the engine is deterministic, so the
arena must print `0.000±0.000` in every constant-sum column.

**Rules.**  Killer Hearts lets the Q♠ break hearts; this crate and the
Hearts Bot Arena do not.  Brian patches the Visual Basic source for the
arena in three places (`ARENA_PATCHES` in `KHearts/Transpiler/vb2rs.py`),
but neither that source nor the Rust he generates from it is published.
`std1.py` makes the same three edits to the generated `Playing.g.cs` at
build time, into `obj/`, and fails the build if any no longer matches
exactly once; the shim itself keeps hearts unbroken after a bare Q♠.  The
example panics, printing the request, if the engine ever answers with an
illegal card.

**What it is not.**  The port in the clone is Killer Hearts V7.1 and the
arena's entry says V8, and each seat is rebuilt from its own view on every
request (Brian measures that one-seat player at 99.98% agreement with an
exact four-seat table).  It is a strong shooting field we did not build,
not a copy of the bot on the site.

Protocol, in Killer Hearts' own numbering (seats West, North, East, South
= 0–3; directions left, right, across, hold = 0–3; card
`4 * (rank - 2) + suit` with suits spades, hearts, clubs, diamonds):

```text
pass SEAT DIR SCORE*4 | DEALT*13                                      ->  CARD CARD CARD
play SEAT DIR SCORE*4 | DEALT*13 | PASSED*3 | RECEIVED*3 | (SEAT CARD)*  ->  CARD
```

## Results

Recorded results and the campaign to close the measured gap live in
[docs/cfr-gap.md](../docs/cfr-gap.md).  The harness's `--csv` rows count
our own moon attempts via `MonteCarloBot`'s lifetime counters; Deep
CFR's *attempts* are unobservable through the shim — the wire carries
his card choices, not his intent — so only his completed moons are
counted, and no proxy is reported.
