# 0022. One place for who plays, and seats for the others

**Status:** accepted, phase 12.

## Situation

Eleven phases were written for one player: a career, an office, a family, an account, a company. A shared world needs many, and the same result on every system.
Turning each of those into a list would touch every rule of the game, and double the ways each one can be wrong.

## Decision

- The world still has **one place** for who plays. What belongs to a person is taken out of it as a whole and kept in a **seat**, and the seat of who asks is put in.
  No rule knows how many people there are.
- A day of the world is lived once, always with the first seat in the place. Then each of the others lives only the part of the day that is theirs: strength, votes
  they were in, work, account, company. Two worlds where people looked in a different order are the same, byte by byte, and a test compares them.
- The countries that people govern are in a list that every rule asks before deciding for somebody. Who is away leaves the list, and the world decides again.
- What each one does is written down with their seat, so a past day can be lived again.
- **The server is the only one that lives the world.** The others ask it, with the same questions of a game alone. There is nothing to synchronise, and nobody has
  numbers that the engine would not give them.
- HTTP in plain text, one question for each connection. No passwords: a word to enter and a secret for each person.

## Consequences

- Questions of different people wait for each other. With 60 people and a few milliseconds each, that is not noticed; with thousands it would be.
- A race for a seat of a list, such as a council, only knows one player. In a shared world people run for offices with one winner.
- The talk needs something that encrypts it when it leaves a network: the [hosting guide](../hosting-guide.md).
- Nobody can play while the server is unreachable. The game alone never needs one.
