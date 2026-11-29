// Stateless bridge between hearts-engine and Killer Hearts, Gerald Berns'
// Hearts program, as ported to C# in brianberns/Hearts (KHearts/).  One request
// per line on stdin, one answer per line on stdout, everything in Killer
// Hearts' own numbering:
//
//   seat  0-3 = West, North, East, South (clockwise)
//   dir   0-3 = left, right, across, hold
//   card  4 * (rank - 2) + suit, suits spades, hearts, clubs, diamonds
//
//   in:  pass SEAT DIR SCORE*4 | DEALT*13
//   out: CARD CARD CARD
//   in:  play SEAT DIR SCORE*4 | DEALT*13 | PASSED*3 | RECEIVED*3 | (SEAT CARD)*
//   out: CARD
//
// SCORE is the game score before the deal, by seat.  PASSED and RECEIVED are
// empty on a hold.  A failure answers `ERR message` and the shim reads on.
//
// The engine is deterministic and one seat's view suffices (Observer.cs), so
// each request replays the deal from the top, as KillerHearts.cs does.

using KHearts;

string line;
while ((line = Console.ReadLine()) != null)
{
    try
    {
        Console.WriteLine(Answer(line));
    }
    catch (Exception e)
    {
        Console.WriteLine("ERR " + e.Message.ReplaceLineEndings(" "));
    }
}

static string Answer(string line)
{
    var parts = line.Split('|');
    var kind = parts[0].Split(' ', 2)[0];
    int[] Ints(string s) =>
        [.. s.Split(' ', StringSplitOptions.RemoveEmptyEntries).Select(int.Parse)];
    var head = Ints(parts[0][kind.Length..]);
    var (me, dir, score) = (head[0], head[1], head[2..6]);
    var first = score.All(s => s == 0);
    var dealt = Ints(parts[1]);
    var engine = new KhEngine();
    const int dealer = 0;                               // no decision reads it

    if (kind == "pass")
    {
        engine.StartObservedPassing(me, dealer, dir, score, dealt, first);
        return string.Join(' ', engine.ComputePass());
    }

    var plays = Ints(parts[4]).Chunk(2).ToArray();
    int[] PlayedBy(int seat) => [.. plays.Where(p => p[0] == seat).Select(p => p[1])];
    engine.StartObservedPlay(me, dealer, dir, score, dealt, Ints(parts[2]), Ints(parts[3]), PlayedBy, first);
    foreach (var play in plays)
    {
        if (engine.CurrentPlayer != play[0])
            throw new InvalidOperationException($"{play[0]} played, {engine.CurrentPlayer} expected");
        engine.Replay(play[1], play[0] == me);
    }
    if (engine.CurrentPlayer != me)
        throw new InvalidOperationException($"{engine.CurrentPlayer} to play, not {me}");
    return engine.ComputePlay().ToString();
}

namespace KHearts
{
    public partial class KhEngine
    {
        /// <summary>
        /// Replays one card of the deal.  The engine decides each of its own earlier turns again
        /// first, so its state evolves as it did.  Only a heart breaks hearts here; the original
        /// lets the Q♠ break them too.
        /// </summary>
        public void Replay(int card, bool own)
        {
            if (own)
                ComputePlay();
            var broken = can_lead_H;
            if (own)
                ApplyPlay(card);
            else
                ApplyObservedPlay(card);
            can_lead_H = broken || card % 4 == hearts;
        }
    }
}
