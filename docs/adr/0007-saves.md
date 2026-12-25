# 0007. A game is one SQLite file

**Status:** accepted, phase 2.

## Situation

A crash may lose at most one simulated month and never the game (NF-07). The history must be searchable, and any past date must be reachable.

## Decision

- One file per game, in SQLite with a write-ahead log. Each save is **one transaction** with the new events and a full copy of the state. Either
  all of it is there or none.
- Copies are compressed with Zstandard and carry their fingerprint, which is checked when they are opened.
- The two latest monthly copies stay, and one for each fifth year. Any other date is reached by opening the nearest earlier copy and living the
  days again, which gives the same world (ADR 0005). When the player can act (phase 4), the actions go in a log and are repeated on the same days.
- The file is locked while it is open, so two programs never write to the same game.
- A game remembers the version of its format and the fingerprint of the data package it was created with.

## Cost

Reaching a date far from a copy takes as long as simulating up to it. The number of copies can grow if phase 3 shows that people go back often.
