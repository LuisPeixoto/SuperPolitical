# 0007. A game is one SQLite file

**Status:** accepted, phase 2.

## Situation

A crash may lose at most one simulated month and never the game (NF-07). The history must be searchable, and any past date must be reachable.

## Decision

- One file per game, in SQLite with a write-ahead log. Each save is **one transaction** with the new events and a full copy of the state. Either
  all of it is there or none.
- Copies are compressed with Zstandard and carry their fingerprint, which is checked when they are opened.
- The two latest monthly copies stay, and one for each third year, so thirty years take about 360 MB. Any other date is reached by opening the nearest earlier copy and living the
  days again, which gives the same world (ADR 0005). When the player can act (phase 5), the actions go in a log and are repeated on the same days.
- A game has one owner while it is open, so two programs never write to it. The lock is an empty file beside the game (`.world-lock`), which the
  system lets go when the program ends, however it ends. Until version 0.2.0 SQLite kept the file for itself, and whoever read the record waited for
  the save: almost three seconds on the slow disk of a virtual machine with Windows.
- The record is read through a second connection, which only reads.
- A game remembers the version of its format and the fingerprint of the data package it was created with.

## Cost

Reaching a date far from a copy takes as long as simulating up to it. The number of copies can grow if phase 3 shows that people go back often.
