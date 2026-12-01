//! Bot-vs-bot Hearts tournaments over duplicate deals.
//!
//! ```console
//! cargo run --release --example arena -- --blocks 2000 mc:128 greedy greedy greedy
//! cargo run --release --example arena -- --games 200 --ab mc:1024 mc:128 greedy greedy greedy
//! cargo run --release --example arena -- --blocks 500 --csv mc:64 greedy greedy greedy > a.csv
//! ```
//!
//! The unit of measurement is a **block**: one deal — or one game seed —
//! played four times with the lineup rotated, so every bot plays all four
//! hands of it.  That is duplicate bridge in the only form a four-player
//! free-for-all admits, and it is what turns a 26-point deal swing into a
//! contrast small enough to see a skill edge through.
//!
//! Deal seeds are a pure function of `(--seed, block)` and every bot is
//! built inside its trial, seeded from the deal rather than from the deal
//! stream.  So two runs at the same seed are paired card for card — even
//! across rebuilds — blocks are independent enough to carry a standard
//! error, and they can be played in parallel.

use anyhow::{Context as _, Result, bail};
use hearts_engine::hearts::{Card, Game, Hand, PassDirection, Rank, RoundResult, Rules, Suit};
use hearts_engine::{HeuristicBot, HeuristicConfig, MonteCarloBot, Strategy, Table, View};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rayon::prelude::*;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{ChildStdin, ChildStdout, Command, Stdio};
use std::time::Instant;

/// SplitMix64's stride, decorrelating adjacent seeds (as in `examples/tune.rs`).
const STRIDE: u64 = 0x9E37_79B9_7F4A_7C15;

/// The reported columns, each with the value a block's four entries must
/// sum to — `None` for the two moon counts, which are not constant-sum.
///
/// The three rank columns are the payoffs a four-player game leaves open
/// where a two-player one does not: with two players "seek the win" and
/// "avoid the loss" are the same sentence, with four they are different
/// objectives with different optimal play.  They cost nothing to report
/// once the cards are played, and their disagreement is the interesting
/// part — a change that lifts `points` while dropping `win` is reducing
/// variance in a way the game does not reward.
const COLS: [(&str, Option<f64>); 6] = [
    ("points", Some(0.0)),   // mean(others) − own, the search signal
    ("win", Some(1.0)),      // 1-0-0-0, the shipped rule; 1/k on a shared win
    ("not-last", Some(3.0)), // 1-1-1-0, loss aversion
    ("rank", Some(6.0)),     // 3-2-1-0 matchpoints, tied ranks averaged
    ("moons", None),         // completed moons per round
    ("against", None),       // moons the other three completed, per round
];
/// Index of the `points` column: the paired zero-sum search signal.
const POINTS: usize = 0;

struct Config {
    blocks: u32,
    games: bool,
    bots: [String; 4],
    /// Spec to substitute into slot 1, run over the same blocks.
    ab: Option<String>,
    csv: bool,
    seed: u64,
}

fn usage() {
    println!(
        "Usage: arena [--blocks N | --games N] [--seed N] [--ab SPEC] [--csv] [BOT BOT BOT BOT]\n\
         BOT is greedy[:V,H,G[,knob=value...]], newbie, mc[:samples[,knob=value...]] or kh.\n\
         kh is Killer Hearts behind tournament/KhShim (see tournament/README.md);\n\
         KH_SHIM overrides the command that starts the shim.\n\
         greedy:V,H,G sets void_weight,heart_weight,spade_guards positionally;\n\
         both specs then take named pass knobs void/heart/guards/two/insure/loser/lowh,\n\
         two being the flat bonus for passing the forced 2♣ lead, insure\n\
         the malus on spades below a queen the hand lacks, loser the\n\
         weight of the loser-aware term (0 = off), and lowh the rank cap of\n\
         the heart every pass must carry (0 = off).\n\
         mc's knobs set the pass model the search ranks, samples its rollout\n\
         opponents, and reads the incoming pass with.  mc also takes win=BOOL,\n\
         bar=X, def=N and rdef=N (live and rollout moon-defense triggers),\n\
         stop=BOOL and rstop=BOOL (stopper-keeping defense, live and rollout),\n\
         sus=MASK (lead signs that start the live defense: 1 boss heart,\n\
         2 spade honour, 4 solo suit, 8 queen taken) and shape=N (offer the\n\
         pass-time shot only when it keeps at most N non-winners).\n\
         N counts blocks, each one deal (or game seed) played four times rotated.\n\
         --ab reruns the same blocks with SPEC in slot 1 and reports the paired delta.\n\
         --csv writes one row per block per bot instead of the summary."
    );
}

fn parse_args() -> Result<Option<Config>> {
    let mut config = Config {
        blocks: 200,
        games: false,
        bots: std::array::from_fn(|_| "greedy".into()),
        ab: None,
        csv: false,
        seed: 0,
    };
    let mut positional = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().with_context(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--blocks" => {
                config.blocks = value()?.parse()?;
                config.games = false;
            }
            "--games" => {
                config.blocks = value()?.parse()?;
                config.games = true;
            }
            "--seed" => config.seed = value()?.parse()?,
            "--ab" => config.ab = Some(value()?),
            "--csv" => config.csv = true,
            "--help" | "-h" => return Ok(None),
            other if other.starts_with('-') => {
                bail!("unknown flag {other:?} (--blocks/--games/--seed/--ab/--csv)")
            }
            spec => positional.push(spec.to_string()),
        }
    }
    if positional.len() > 4 {
        bail!("expected at most four bot specs, got {}", positional.len());
    }
    if config.blocks == 0 {
        bail!("--blocks/--games must be positive");
    }
    for (slot, spec) in config.bots.iter_mut().zip(positional) {
        *slot = spec;
    }
    Ok(Some(config))
}

/// Build one bot, seeded so its search noise is a function of the deal and
/// its slot alone — never of the deal stream or of who else is at the table.
/// The named pass knobs both bot specs accept, for their error messages.
const PASS_KNOBS: &str = "void/heart/guards/two/insure/loser/lowh";

/// Apply one `knob=value` pass setting, or report the key as unknown so the
/// caller can name its own spec in the error
///
/// Shared by the `greedy` and `mc` specs: they configure the same
/// [`HeuristicConfig`], and a knob that reached only one of them would make
/// the two legs of a pass campaign measure different things.
fn pass_knob(config: &mut HeuristicConfig, key: &str, value: &str) -> Result<bool> {
    match key {
        "void" => config.void_weight = value.parse()?,
        "heart" => config.heart_weight = value.parse()?,
        "guards" => config.spade_guards = value.parse()?,
        "two" => config.two_of_clubs_bonus = value.parse()?,
        "insure" => config.queen_insurance = value.parse()?,
        "loser" => config.loser_weight = value.parse()?,
        "lowh" => config.low_heart = value.parse()?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn make_bot(spec: &str, deal_seed: u64, slot: usize) -> Result<Box<dyn Strategy>> {
    let (kind, suffix) = match spec.split_once(':') {
        Some((kind, suffix)) => (kind, Some(suffix)),
        None => (spec, None),
    };
    match kind {
        "greedy" => {
            let Some(suffix) = suffix else {
                return Ok(Box::new(HeuristicBot::new()));
            };
            // greedy:V,H,G[,knob=value...] — the positional triple keeps its
            // meaning, because every recorded invocation types it that way;
            // knobs added since are named, as `mc:` already takes them.  Two
            // rules keep a typo from parsing into a different measurement: a
            // bare component after a named one would silently re-set a knob
            // the spec already spelled out, and a partial triple would take
            // the shipped default for whichever knob it left off.
            // `HeuristicConfig` is non-exhaustive, so start from Default.
            let mut heuristic = HeuristicConfig::default();
            let mut positional = 0;
            let mut named = false;
            for knob in suffix
                .split(',')
                .map(str::trim)
                .filter(|knob| !knob.is_empty())
            {
                match knob.split_once('=') {
                    None if named => bail!(
                        "greedy takes V,H,G before any named knob; got a bare {knob:?} in {spec:?}"
                    ),
                    None => {
                        let value = knob.parse()?;
                        match positional {
                            0 => heuristic.void_weight = value,
                            1 => heuristic.heart_weight = value,
                            2 => heuristic.spade_guards = value,
                            _ => bail!("greedy takes three positional knobs V,H,G, got {spec:?}"),
                        }
                        positional += 1;
                    }
                    Some((key, value)) => {
                        named = true;
                        if !pass_knob(&mut heuristic, key, value)? {
                            bail!("unknown greedy knob {key:?} in {spec:?} ({PASS_KNOBS})");
                        }
                    }
                }
            }
            if positional != 0 && positional != 3 {
                bail!(
                    "greedy takes its positional knobs as the whole triple V,H,G \
                     (void,heart,guards), got {spec:?}"
                );
            }
            Ok(Box::new(HeuristicBot::with_config(heuristic)))
        }
        "newbie" if suffix.is_none() => {
            // The web UI's Easy tier: no moon defense, no void bonus.
            // `HeuristicConfig` is non-exhaustive, so start from Default.
            let mut heuristic = HeuristicConfig::default();
            heuristic.moon_defense = u8::MAX;
            heuristic.void_weight = 0;
            Ok(Box::new(HeuristicBot::with_config(heuristic)))
        }
        "mc" => {
            // mc:SAMPLES[,knob=value...] — the bare count keeps its old
            // meaning; named knobs configure the pass model the search
            // ranks, samples opponents and reads the incoming pass with.
            // Named rather than positional because a sweep wants to move
            // one knob without restating the rest, and because the set is
            // open — the sample count is a `u32` beside `u8` pass weights.
            let mut samples = 32;
            // `HeuristicConfig` is non-exhaustive, so start from Default.
            let mut pass = HeuristicConfig::default();
            let mut win_only = false;
            let mut bar = 0.5;
            let (mut def, mut rdef) = (8, 8);
            let (mut stop, mut rstop) = (false, false);
            let mut sus = 0;
            let mut shape = None;
            for (index, knob) in suffix
                .unwrap_or_default()
                .split(',')
                .map(str::trim)
                .filter(|knob| !knob.is_empty())
                .enumerate()
            {
                match knob.split_once('=') {
                    // Only the leading component may be bare.  A second one
                    // would silently reset the width — `mc:128,64` quietly
                    // running 64 worlds invalidates the measurement it was
                    // typed for, so it is an error, not a last-one-wins.
                    None if index == 0 => samples = knob.parse()?,
                    None => bail!(
                        "mc takes one sample count, then named knobs; got a bare {knob:?} in {spec:?}"
                    ),
                    Some(("win", value)) => win_only = value.parse()?,
                    Some(("bar", value)) => bar = value.parse()?,
                    Some(("def", value)) => def = value.parse()?,
                    Some(("rdef", value)) => rdef = value.parse()?,
                    Some(("stop", value)) => stop = value.parse()?,
                    Some(("rstop", value)) => rstop = value.parse()?,
                    Some(("sus", value)) => sus = value.parse()?,
                    Some(("shape", value)) => shape = Some(value.parse()?),
                    Some((key, value)) => {
                        if !pass_knob(&mut pass, key, value)? {
                            bail!(
                                "unknown mc knob {key:?} in {spec:?} (win, bar, def, rdef, stop, rstop, sus, shape, {PASS_KNOBS})"
                            );
                        }
                    }
                }
            }
            let seed = deal_seed ^ (slot as u64 + 1).wrapping_mul(STRIDE);
            Ok(Box::new(
                MonteCarloBot::new(StdRng::seed_from_u64(seed))
                    .samples(samples)
                    .win_only(win_only)
                    .moon_bar(bar)
                    .moon_defense(def)
                    .rollout_defense(rdef)
                    .stoppers(stop)
                    .rollout_stoppers(rstop)
                    .suspicion(sus)
                    .shot_shape(shape)
                    .pass_model(pass),
            ))
        }
        "newbie" => bail!("newbie does not take a suffix"),
        "kh" if suffix.is_none() => Ok(Box::new(KillerHearts)),
        other => {
            bail!(
                "unknown bot {other:?} \
                 (greedy[:V,H,G[,knob=value]] | newbie | mc[:samples[,knob=value]] | kh)"
            )
        }
    }
}

/// Killer Hearts, Gerald Berns' rule-based program, through the `KhShim`
/// subprocess of `tournament/`.  Deterministic, so it needs no seed.
struct KillerHearts;

thread_local! {
    /// The shim is stateless, so every `kh` seat a worker thread plays
    /// shares one process; it exits when this one closes its stdin.
    static KH_SHIM: RefCell<Option<(ChildStdin, BufReader<ChildStdout>)>> =
        const { RefCell::new(None) };
}

/// Killer Hearts' card number: `4 * (rank - 2) + suit`, suits in the
/// order spades, hearts, clubs, diamonds.
fn kh_code(card: Card) -> u8 {
    4 * (card.rank.get() - 2) + [2, 3, 1, 0][card.suit as usize]
}

fn kh_card(code: u8) -> Card {
    Card {
        suit: [Suit::Spades, Suit::Hearts, Suit::Clubs, Suit::Diamonds][usize::from(code % 4)],
        rank: Rank::new(code / 4 + 2),
    }
}

impl KillerHearts {
    /// One request line, up to and including the dealt hand.  Killer
    /// Hearts seats run West, North, East, South, one on from ours, and
    /// its pass directions are numbered as `PassDirection` is.
    fn request(view: &View<'_>, kind: &str, dealt: Hand) -> String {
        let me = (view.seat() as usize + 1) % 4;
        let mut scores = [0; 4];
        for (offset, score) in view.game_scores().into_iter().enumerate() {
            scores[(me + offset) % 4] = score;
        }
        let mut line = format!("{kind} {me} {}", view.direction() as u8);
        for score in scores {
            let _ = write!(line, " {score}");
        }
        Self::cards(&mut line, dealt);
        line
    }

    fn cards(line: &mut String, cards: impl IntoIterator<Item = Card>) {
        line.push_str(" |");
        for card in cards {
            let _ = write!(line, " {}", kh_code(card));
        }
    }

    /// The shim's answer to one request, as cards.
    fn ask(request: &str) -> Vec<Card> {
        let answer = KH_SHIM.with_borrow_mut(|shim| {
            let (stdin, stdout) = shim.get_or_insert_with(|| {
                let command = std::env::var("KH_SHIM").unwrap_or_else(|_| {
                    concat!(
                        "dotnet ",
                        env!("CARGO_MANIFEST_DIR"),
                        "/tournament/KhShim/bin/Release/net10.0/KhShim.dll"
                    )
                    .into()
                });
                let mut words = command.split_whitespace();
                // Never reaped: it outlives every block and exits on our EOF.
                #[allow(clippy::zombie_processes)]
                let mut child = Command::new(words.next().expect("KH_SHIM is empty"))
                    .args(words)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .spawn()
                    .expect("cannot start the Killer Hearts shim (see tournament/README.md)");
                (
                    child.stdin.take().expect("stdin is piped"),
                    BufReader::new(child.stdout.take().expect("stdout is piped")),
                )
            });
            let mut answer = String::new();
            writeln!(stdin, "{request}")
                .and_then(|()| stdout.read_line(&mut answer))
                .expect("the Killer Hearts shim went away");
            answer
        });
        answer
            .split_whitespace()
            .map(|code| code.parse().map(kh_card))
            .collect::<Result<_, _>>()
            .unwrap_or_else(|_| {
                panic!("Killer Hearts shim: {} (request: {request})", answer.trim())
            })
    }
}

impl Strategy for KillerHearts {
    fn pass_cards(&mut self, view: &View<'_>) -> [Card; 3] {
        let request = Self::request(view, "pass", view.hand());
        Self::ask(&request).try_into().unwrap_or_else(|_| {
            panic!("Killer Hearts did not pass three cards (request: {request})")
        })
    }

    fn play_card(&mut self, view: &View<'_>) -> Card {
        let passed = view.passed().unwrap_or_default();
        let received = view.received().unwrap_or_default();
        let tricks = view.tricks().iter().copied().chain(view.current_trick());
        let plays: Vec<_> = tricks.flat_map(|trick| trick.plays()).collect();

        // The dealt hand: what is held, was played or was passed, less what came in.
        let mut dealt = view.hand();
        for &(seat, card) in &plays {
            if seat == view.seat() {
                dealt.insert(card);
            }
        }
        for card in received {
            dealt.remove(card);
        }
        for card in passed {
            dealt.insert(card);
        }

        let mut request = Self::request(view, "play", dealt);
        Self::cards(&mut request, passed);
        Self::cards(&mut request, received);
        request.push_str(" |");
        for (seat, card) in plays {
            let _ = write!(request, " {} {}", (seat as usize + 1) % 4, kh_code(card));
        }
        match Self::ask(&request)[..] {
            [card] if view.legal_plays().contains(card) => card,
            ref other => panic!("Killer Hearts played {other:?} (request: {request})"),
        }
    }

    fn name(&self) -> &str {
        "kh"
    }
}

/// The four constant-sum payoffs of one score vector, in [`COLS`] order:
/// the zero-sum margin `mean(others) − own`, win-seeking `1-0-0-0`,
/// loss-averse `1-1-1-0`, and matchpoints `3-2-1-0`.
///
/// Lowest wins, matching [`FinalScore::winners`](hearts::FinalScore).  Ties
/// share their band — `1/k` for a k-way win in `win`, tied ranks averaged
/// in `rank` (the crate's own equity payoff) — so every column keeps its
/// constant sum exactly.
fn payoffs(scores: [u16; 4]) -> [[f64; 4]; 4] {
    let sum: u16 = scores.iter().sum();
    let low = *scores.iter().min().expect("four scores");
    let high = *scores.iter().max().expect("four scores");
    let share = |value: u16| scores.iter().filter(|&&s| s == value).count() as f64;
    [
        scores.map(|own| f64::from(sum - own) / 3.0 - f64::from(own)),
        scores.map(|own| if own == low { 1.0 / share(low) } else { 0.0 }),
        scores.map(|own| {
            if own == high {
                1.0 - 1.0 / share(high)
            } else {
                1.0
            }
        }),
        scores.map(|own| {
            let ahead = scores.iter().filter(|&&other| other < own).count() as f64;
            3.0 - ahead - (share(own) - 1.0) / 2.0
        }),
    ]
}

/// Seat the lineup for one rotation: seat `s` is played by bot `(s + r) % 4`.
fn seated(bots: &mut [Box<dyn Strategy>; 4], rotation: usize) -> [&mut dyn Strategy; 4] {
    let [zero, one, two, three] = bots;
    let (zero, one, two, three) = (&mut **zero, &mut **one, &mut **two, &mut **three);
    match rotation {
        0 => [zero, one, two, three],
        1 => [one, two, three, zero],
        2 => [two, three, zero, one],
        _ => [three, zero, one, two],
    }
}

/// Undo [`seated`]: reindex a per-seat vector by bot slot.
fn by_bot(per_seat: [f64; 4], rotation: usize) -> [f64; 4] {
    std::array::from_fn(|bot| per_seat[(bot + 4 - rotation) % 4])
}

/// One rotation's running tallies, indexed by seat.
#[derive(Default)]
struct Rotation {
    margin: [f64; 4],
    moons: [f64; 4],
    rounds: u32,
}

impl Rotation {
    fn fold(&mut self, result: RoundResult, rules: &Rules) {
        let round = payoffs(result.scores(rules));
        for (margin, seat) in self.margin.iter_mut().zip(round[POINTS]) {
            *margin += seat;
        }
        if let Some(shooter) = result.shooter() {
            self.moons[shooter as usize] += 1.0;
        }
        self.rounds += 1;
    }
}

/// One block's per-bot column values, in [`COLS`] order.
#[derive(Clone, Copy, Default)]
struct Block {
    cols: [[f64; 4]; COLS.len()],
    rounds: u32,
}

/// Play one block: the same deal — or the same game seed — four times with
/// the lineup rotated, so every bot plays every seat.
///
/// The pass direction is fixed for the whole block and varies with the
/// block index, so it cannot share a period with the rotation the way
/// `index % 4` once did.  In games mode the direction rotates within each
/// game as the rules dictate, and the block index only picks the deals.
fn play_block(
    specs: &[String; 4],
    rules: Rules,
    seed: u64,
    index: u32,
    games: bool,
) -> Result<Block> {
    let deal_seed = seed ^ u64::from(index).wrapping_mul(STRIDE);
    let direction = PassDirection::from_deal_index(index);
    let mut block = Block::default();

    for rotation in 0..4 {
        // Re-seeding from the same deal seed hands all four rotations
        // identical cards; only the seating changes.
        let mut rng = StdRng::seed_from_u64(deal_seed);
        let mut bots = [
            make_bot(&specs[0], deal_seed, 0)?,
            make_bot(&specs[1], deal_seed, 1)?,
            make_bot(&specs[2], deal_seed, 2)?,
            make_bot(&specs[3], deal_seed, 3)?,
        ];
        let mut tally = Rotation::default();

        // The score vector the rank columns read: final totals in games
        // mode, the single deal's points otherwise — where they are the
        // bridge matchpoint reading of that deal rather than of a game.
        let totals = if games {
            let mut game = Game::new(rules);
            while !game.is_over() {
                let mut table = Table::new(game.deal(&mut rng)).scores(game.scores());
                let result = table.play(seated(&mut bots, rotation))?;
                tally.fold(result, &rules);
                game.record(result)?;
            }
            game.final_score()
                .expect("a game that is over settles")
                .totals
        } else {
            let mut table = Table::deal(rules, direction, &mut rng);
            let result = table.play(seated(&mut bots, rotation))?;
            tally.fold(result, &rules);
            result.scores(&rules)
        };

        let per_round = f64::from(tally.rounds);
        let shot: f64 = tally.moons.iter().sum();
        let rank = payoffs(totals);
        let per_seat = [
            tally.margin.map(|value| value / per_round),
            rank[1],
            rank[2],
            rank[3],
            tally.moons.map(|value| value / per_round),
            tally.moons.map(|value| (shot - value) / per_round),
        ];
        for (accumulator, values) in block.cols.iter_mut().zip(per_seat) {
            for (total, value) in accumulator.iter_mut().zip(by_bot(values, rotation)) {
                *total += value / 4.0;
            }
        }
        block.rounds += tally.rounds;
    }

    // Every reported column but the two moon counts is constant-sum by construction, so
    // a wrong tie convention or a rotation that lost a bot shows up here
    // rather than as a plausible number three hours later.
    for (col, (name, expected)) in COLS.into_iter().enumerate() {
        if let Some(expected) = expected {
            let sum: f64 = block.cols[col].iter().sum();
            assert!(
                (sum - expected).abs() < 1e-9,
                "block {index} column {name} sums to {sum}, not {expected}"
            );
        }
    }
    Ok(block)
}

/// Play every block of one lineup.  Blocks are self-contained, so this is
/// order-preserving parallelism: the output does not depend on the schedule.
fn run(specs: &[String; 4], rules: Rules, config: &Config) -> Result<Vec<Block>> {
    (0..config.blocks)
        .into_par_iter()
        .map(|index| play_block(specs, rules, config.seed, index, config.games))
        .collect()
}

/// Mean and standard error of a sample; the block is the independent unit.
fn mean_se(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    let mean = values.iter().sum::<f64>() / n;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    (mean, (var / n).sqrt())
}

fn column(blocks: &[Block], col: usize, bot: usize) -> Vec<f64> {
    blocks.iter().map(|block| block.cols[col][bot]).collect()
}

fn report(blocks: &[Block], names: &[String; 4]) {
    let header: String = COLS.iter().map(|(name, _)| format!("{name:>16}")).collect();
    println!("{:<14}{header}", "bot");
    for (bot, name) in names.iter().enumerate() {
        let cells: String = (0..COLS.len())
            .map(|col| {
                let (mean, se) = mean_se(&column(blocks, col, bot));
                format!("{:>16}", format!("{mean:.3}±{se:.3}"))
            })
            .collect();
        println!("{name:<14}{cells}");
    }
}

/// The paired per-block delta of slot 1, challenger minus incumbent.  This
/// is the gate: a change is worth keeping when it clears two standard
/// errors here, on the same cards, in the same seats.
fn report_ab(base: &[Block], challenger: &[Block], spec: &str, incumbent: &str) {
    println!("\nΔ slot 1: {spec} − {incumbent}, paired over the same blocks");
    for (col, (name, _)) in COLS.into_iter().enumerate() {
        let deltas: Vec<f64> = base
            .iter()
            .zip(challenger)
            .map(|(a, b)| b.cols[col][0] - a.cols[col][0])
            .collect();
        let (mean, se) = mean_se(&deltas);
        println!("  {name:<10}{mean:+.4} ± {se:.4}  ({:+.1} SE)", mean / se);
    }
}

fn csv(blocks: &[Block], names: &[String; 4], lineup: char) {
    for (index, block) in blocks.iter().enumerate() {
        for (bot, name) in names.iter().enumerate() {
            let cells: String = (0..COLS.len())
                .map(|col| format!(",{}", block.cols[col][bot]))
                .collect();
            println!("{lineup},{index},{bot},{name}{cells}");
        }
    }
}

fn main() -> Result<()> {
    let Some(config) = parse_args()? else {
        usage();
        return Ok(());
    };
    let rules = Rules::new();
    let names: [String; 4] = std::array::from_fn(|i| format!("b{}={}", i + 1, config.bots[i]));
    let start = Instant::now();

    let base = run(&config.bots, rules, &config)?;
    let challenger = match &config.ab {
        Some(spec) => {
            let mut specs = config.bots.clone();
            specs[0] = spec.clone();
            Some(run(&specs, rules, &config)?)
        }
        None => None,
    };
    let elapsed = start.elapsed();

    if config.csv {
        let header: String = COLS.iter().map(|(name, _)| format!(",{name}")).collect();
        println!("lineup,block,bot,spec{header}");
        csv(&base, &names, 'a');
        if let Some(challenger) = &challenger {
            let mut names = names.clone();
            names[0] = format!("b1={}", config.ab.as_deref().unwrap_or_default());
            csv(challenger, &names, 'b');
        }
        return Ok(());
    }

    let rounds: u32 = base.iter().map(|block| block.rounds).sum();
    let played = rounds + challenger.iter().flatten().map(|b| b.rounds).sum::<u32>();
    println!(
        "{} blocks ({rounds} rounds{}), seed {}, in {:.2?} — {:.0} rounds/s",
        config.blocks,
        if config.ab.is_some() { " each" } else { "" },
        config.seed,
        elapsed,
        f64::from(played) / elapsed.as_secs_f64(),
    );
    let (_, se) = mean_se(&column(&base, POINTS, 0));
    println!("resolvable at 2 SE: ±{:.3} points/deal for b1\n", 2.0 * se);
    report(&base, &names);
    if let Some(challenger) = &challenger {
        let spec = config.ab.as_deref().unwrap_or_default();
        report_ab(&base, challenger, spec, &config.bots[0]);
    }
    Ok(())
}
