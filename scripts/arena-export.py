#!/usr/bin/env python3
"""arena-export.py — mirror the Hearts Bot Arena's public games, in full.

`GET /api/games/export` serves every stored game with its replay (all four
hands, the passes, every play), paged by cursor.  This keeps a local mirror
and flattens it into one line per hand for `examples/field.rs`, which
replays each hand through the real rules.

    scripts/arena-export.py fetch DIR     # resumable; one request a second
    scripts/arena-export.py hands DIR     # one line per hand, on stdout
    scripts/arena-export.py fuel  DIR     # what each bot burns per hand
    scripts/arena-export.py targets BOT:VERSION < hands   # its pooled outcomes
    scripts/arena-export.py standings < hands   # fit a win chance to the totals

DIR holds `pages/FIRSTID.json.gz` (full pages, never refetched), `tail.json.gz`
(the last, partial page, refetched every run) and `cursor`.  A hand's line is

    GAME HAND PASS  BOT:VERSION x4  SCORE-BEFORE x4  DEALT x4  PASSED x4
    PLAYS  POINTS x4  SHOOTER

space-separated fields, seats North East South West, hands as concatenated
card codes, PASSED and SHOOTER `-` when there is none, and PLAYS as 52
`<seat><card>` triples in the order played.  Forfeited games are left out.
"""

import argparse
import glob
import gzip
import json
import math
import os
import sys
import time
import urllib.request

SITE = "https://hearts-arena.snowfrog.dev/api"


def get(path):
    request = urllib.request.Request(
        SITE + path, headers={"User-Agent": "arena-export", "Accept-Encoding": "gzip"}
    )
    for attempt in range(5):
        try:
            with urllib.request.urlopen(request, timeout=120) as response:
                body = response.read()
                if response.headers.get("Content-Encoding") == "gzip":
                    body = gzip.decompress(body)
                return json.loads(body)
        except OSError as error:
            print(f"retry {path}: {error}", file=sys.stderr)
            time.sleep(10 * (attempt + 1))
    sys.exit(f"gave up on {path}")


def write(path, value):
    with gzip.open(path + ".part", "wt") as out:
        json.dump(value, out)
    os.replace(path + ".part", path)


def fetch(args):
    os.makedirs(f"{args.dir}/pages", exist_ok=True)
    cursor = f"{args.dir}/cursor"
    after = open(cursor).read().strip() if os.path.exists(cursor) else ""
    while True:
        page = get("/games/export?limit=100" + (f"&after={after}" if after else ""))
        if page["next"] is None:
            # A partial page comes back again next time, so it is kept apart.
            write(f"{args.dir}/tail.json.gz", page["items"])
            break
        # Named by its first game, so a crash before the cursor moves only
        # rewrites the same file.
        write(f"{args.dir}/pages/{page['items'][0]['gameId']:08}.json.gz", page["items"])
        after = page["next"]
        with open(cursor + ".part", "w") as out:
            out.write(after)
        os.replace(cursor + ".part", cursor)
        print(f"through game {page['items'][-1]['gameId']}", file=sys.stderr, flush=True)
        time.sleep(1)
    print(len(os.listdir(f"{args.dir}/pages")), "full pages on disk", file=sys.stderr)


def games(directory):
    """Every mirrored game that was played out, oldest first, once each."""
    skipped = 0
    for path in sorted(glob.glob(f"{directory}/pages/*.json.gz")) + [f"{directory}/tail.json.gz"]:
        if not os.path.exists(path):
            continue
        with gzip.open(path, "rt") as file:
            page = json.load(file)
        for game in page:
            if game["forfeit"] is not None or game["replay"]["forfeit"] is not None:
                skipped += 1
            else:
                yield game
    print(f"{skipped} forfeited games left out", file=sys.stderr)


def hands(args):
    for game in games(args.dir):
        bots = [f"{seat['bot']}:{seat['version']}" for seat in game["seats"]]
        plays, index, scores = [], 0, [0, 0, 0, 0]
        for entry in game["replay"]["log"]["entries"]:
            if entry["ev"] == "play":
                plays.append(f"{entry['seat']}{entry['card']}")
            elif entry["ev"] == "hand_end":
                cards = [seat[index] for seat in game["replay"]["cards"]]
                hand = game["hands"][index]
                shooter = hand["moonShooter"]
                print(
                    game["gameId"],
                    index,
                    cards[0]["pass"] or "hold",
                    *bots,
                    *scores,
                    *("".join(c["dealt"]) for c in cards),
                    *("".join(c["passed"] or []) or "-" for c in cards),
                    "".join(plays),
                    *hand["points"],
                    "-" if shooter is None else shooter,
                )
                scores = [a + b for a, b in zip(scores, hand["points"])]
                plays, index = [], index + 1
        assert index == len(game["hands"]), game["gameId"]
        assert scores == [seat["finalScore"] for seat in game["seats"]], game["gameId"]


def fuel(args):
    """Fuel is metered per seat and public on every play, so the table shows
    who searches: a bare network burns the same small amount every hand."""
    used = {}  # bot -> [hands, total, worst hand, worst decision]
    for game in games(args.dir):
        pool = game["replay"]["log"]["perHandPool"]
        bots = [f"{seat['bot']}:{seat['version']}" for seat in game["seats"]]
        left = [pool] * 4
        for entry in game["replay"]["log"]["entries"]:
            if entry["ev"] == "play":
                row = used.setdefault(bots[entry["seat"]], [0, 0, 0, 0])
                row[3] = max(row[3], left[entry["seat"]] - entry["fuelLeft"])
                left[entry["seat"]] = entry["fuelLeft"]
            elif entry["ev"] == "hand_end":
                for bot, rest in zip(bots, left):
                    row = used[bot]
                    row[0] += 1
                    row[1] += pool - rest
                    row[2] = max(row[2], pool - rest)
                left = [pool] * 4
    print(f"{'bot':<24}{'hands':>8}{'mean/hand':>12}{'worst hand':>12}{'worst play':>12}   (share of the hand pool)")
    for bot, (count, total, hand, play) in sorted(used.items(), key=lambda item: -item[1][1] / item[1][0]):
        print(f"{bot:<24}{count:>8}{total / count / pool:>12.2%}{hand / pool:>12.2%}{play / pool:>12.2%}")


HOUSE = {"lowball", "ducker", "highball", "dumper", "random"}


def targets(args):
    """What a local field has to reproduce: BOT's pooled outcomes at tables
    with no house bot, from `hands` lines on stdin.  Rates are ratios of
    per-game sums, with the standard error clustered on games."""
    table = {}  # game -> per-game sums, by column name
    for line in sys.stdin:
        f = line.split()
        bots, points, shooter = f[3:7], [int(x) for x in f[20:24]], f[24]
        if args.bot not in bots or HOUSE & {bot.split(":")[0].lower() for bot in bots}:
            continue
        me = bots.index(args.bot)
        game = table.setdefault(f[0], dict.fromkeys(COLUMNS, 0))
        final = [int(a) + b for a, b in zip(f[7:11], points)]
        game["games"], game["hands"] = 1, game["hands"] + 1
        game["win"] = (final[me] == min(final)) / final.count(min(final))  # last line wins
        kind = "hold" if f[2] == "hold" else "pass"
        game[f"{kind} hands"] += 1
        if shooter == "-":
            game["plain hands"] += 1
            game["plain points"] += points[me]
        else:
            who = "own" if int(shooter) == me else "against"
            game[f"moons {who}"] += 1
            game[f"{kind} moons {who}"] += 1

    def rate(label, top, bottom, scale=1.0):
        pairs = [(game[top], game[bottom]) for game in table.values()]
        total = sum(n for _, n in pairs)
        r = sum(x for x, _ in pairs) / total
        se = (len(pairs) / (len(pairs) - 1) * sum((x - r * n) ** 2 for x, n in pairs)) ** 0.5 / total
        print(f"{label:<44}{r * scale:>9.4f} ± {se * scale:.4f}")

    print(f"{args.bot}: {len(table)} games, {sum(game['hands'] for game in table.values())} hands, no house bot")
    rate("win (1/k on a k-way tie)", "win", "games")
    rate("hands per game", "hands", "games")
    rate("points per plain hand", "plain points", "plain hands")
    rate("own moons per hand", "moons own", "hands")
    rate("  passing hands", "pass moons own", "pass hands")
    rate("  hold hands", "hold moons own", "hold hands")
    rate("moons per opposing seat per hand", "moons against", "hands", 1 / 3)
    rate("  passing hands", "pass moons against", "pass hands", 1 / 3)
    rate("  hold hands", "hold moons against", "hold hands", 1 / 3)


def standings(_args):
    """Fit the chance each seat wins from the totals after a hand that
    did not end the game (arena-gap P7's `kh8-wp`), as a softmax over the
    totals at temperature A + B * (100 - highest total).  Maximum
    likelihood over `hands` lines on stdin, tables with a house bot left
    out, then predicted against observed by decile of the prediction."""
    games = {}
    for line in sys.stdin:
        f = line.split()
        if not HOUSE & {bot.split(":")[0].lower() for bot in f[3:7]}:
            games.setdefault(f[0], []).append(tuple(int(a) + int(b) for a, b in zip(f[7:11], f[20:24])))
    rows = {}  # (totals, winner's share by seat) -> count
    for totals in games.values():
        final = totals[-1]
        if max(final) < 100:
            continue  # the export caught it unfinished
        share = tuple((total == min(final)) / final.count(min(final)) for total in final)
        for after in totals[:-1]:
            if max(after) < 100:  # the site plays a tied finish on; the engine does not
                rows[after, share] = rows.get((after, share), 0) + 1

    def chances(after, a, b):
        tau = a + b * (100 - max(after))
        weights = [math.exp((min(after) - total) / tau) for total in after]
        return [weight / sum(weights) for weight in weights]

    def likelihood(a, b):
        return sum(
            count * sum(won * math.log(p) for won, p in zip(share, chances(after, a, b)) if won)
            for (after, share), count in rows.items()
        )

    a, b, da, db = 8.0, 0.2, 1.0, 0.02
    best = likelihood(a, b)
    while da > 0.001:  # coordinate ascent; the surface has one smooth peak
        for step_a, step_b in ((da, 0), (-da, 0), (0, db), (0, -db)):
            while (trial := likelihood(a + step_a, b + step_b)) > best:
                a, b, best = a + step_a, b + step_b, trial
        da, db = da / 2, db / 2
    hands = sum(rows.values())
    print(f"{len(games)} games, {hands} hands that did not end one, no house bot")
    print(f"tau = {a:.2f} + {b:.4f} * (100 - highest total); log-likelihood {best / hands:.4f} a hand (level: {math.log(0.25):.4f})")
    deciles = [[0, 0.0, 0.0] for _ in range(10)]
    for (after, share), count in rows.items():
        for p, won in zip(chances(after, a, b), share):
            cell = deciles[min(9, int(p * 10))]
            cell[0], cell[1], cell[2] = cell[0] + count, cell[1] + count * p, cell[2] + count * won
    for n, predicted, won in deciles:
        print(f"predicted {predicted / n:.3f}  observed {won / n:.3f}  seats {n}")


COLUMNS = ["games", "hands", "win", "pass hands", "hold hands", "plain hands", "plain points"] + [
    f"{kind}moons {who}" for kind in ("", "pass ", "hold ") for who in ("own", "against")
]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("fetch", "hands", "fuel"):
        commands.add_parser(name).add_argument("dir")
    commands.add_parser("targets").add_argument("bot")
    commands.add_parser("standings")
    args = parser.parse_args()
    {"fetch": fetch, "hands": hands, "fuel": fuel, "targets": targets, "standings": standings}[args.command](args)


if __name__ == "__main__":
    main()
