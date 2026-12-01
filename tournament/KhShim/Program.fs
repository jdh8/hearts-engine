// Stateless bridge between hearts-engine and Killer Hearts V8, Brian Berns'
// F# continuation of Gerald Berns' Hearts program (Hearts.Heuristic on the
// Improvement branch of brianberns/Hearts).  One request per line on stdin,
// one answer per line on stdout, everything in Killer Hearts' own numbering:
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
// The player is a pure function of Brian's InformationSet, so each request
// rebuilds one by replaying the public plays through his own library.
module KhShim.Program

open System
open PlayingCards
open Hearts
open Hearts.Heuristic
open Hearts.Heuristic.KillerEngine.Basics

/// The Hearts Bot Arena's rules (only a heart breaks hearts, a moon always
/// adds 26 to the others), except that hearts-engine's games end on a tied
/// low score instead of playing on.
let private rules = { Rules.arena with TieGame = MultipleWinners }

let private card (code : int) = ({ Rank = code / 4 + 2; Suit = code % 4 } : KCard).ToCard()
let private code (card : Card) = KCard.Of(card).Index

let private answer (line : string) =
    let parts = line.Split '|'
    let kind = parts[0].Split(' ', 2)[0]
    let ints (s : string) =
        s.Split(' ', StringSplitOptions.RemoveEmptyEntries) |> Array.map int
    let cards i = ints parts[i] |> Array.map card |> set
    let head = ints (parts[0].Substring kind.Length)
    let me = enum<Seat> head[0]
    let dir = enum<ExchangeDirection> head[1]
    let score = Score.ofPoints head[2..5]
    let dealt = cards 1
    let deal = ClosedDeal.create Seat.West dir          // no decision reads the dealer
    if kind = "pass" then
        // he passes a card at a time, each leaving the hand at once
        (Set.empty, [ 1 .. Pass.numCards ])
            ||> List.fold (fun passed _ ->
                let infoSet =
                    InformationSet.create rules me (dealt - passed) (Some passed) None deal score
                passed.Add(Killer.player.Act infoSet))
            |> Seq.map (code >> string)
            |> String.concat " "
    else
        let plays = ints parts[4] |> Array.chunkBySize 2
        let leader =
            plays |> Array.tryHead |> Option.map (fun play -> enum<Seat> play[0]) |> Option.defaultValue me
        let deal =
            (ClosedDeal.startPlay leader deal, plays)
                ||> Array.fold (fun deal play ->
                    let player = ClosedDeal.currentPlayer deal
                    if int player <> play[0] then failwith $"{play[0]} played, {int player} expected"
                    ClosedDeal.addPlay rules (card play[1]) deal)
        if ClosedDeal.currentPlayer deal <> me then
            failwith $"{int (ClosedDeal.currentPlayer deal)} to play, not {int me}"
        let passed, received = cards 2, cards 3
        let mine =
            plays |> Array.filter (fun play -> play[0] = int me) |> Array.map (fun play -> card play[1]) |> set
        let hand = dealt - passed + received - mine
        let passOpts =
            if dir = ExchangeDirection.Hold then None, None else Some passed, Some received
        InformationSet.create rules me hand (fst passOpts) (snd passOpts) deal score
            |> Killer.player.Act
            |> code
            |> string

[<EntryPoint>]
let main _ =
    let mutable line = Console.ReadLine()
    while not (isNull line) do
        try
            printfn "%s" (answer line)
        with e ->
            printfn "ERR %s" (e.Message.ReplaceLineEndings " ")
        Console.Out.Flush()
        line <- Console.ReadLine()
    0
