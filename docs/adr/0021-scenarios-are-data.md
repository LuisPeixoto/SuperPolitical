# 0021. A scenario is data that goes through the tools of the free world

**Status:** accepted, phase 12.

## Situation

Players want to prepare worlds and exchange them. A file of a stranger is the oldest way to attack a game, and a format with its own way to change the world would
be a second engine to keep right.

## Decision

- A scenario is a JSON text with a closed list of changes and goals. A field that nobody knows refuses the whole file. It has no scripts, no formulas and no
  paths, and it is read with a limit of size, of changes and of goals.
- Each change becomes a tool of the free world of phase 8, with the same limits. What a tool refuses is told to who wrote it, with the number of the change.
- Places go by codes and names, and not by the numbers of a version of the data.
- The seed is part of it. Parties and people come from the seed, so a change to the third party of a country means the same for everybody.
- A day of the past is a base of the same kind: percents over the data of today, applied to the geography before the world is made. A game of the past has a
  print of its own, so it can never be opened with the data of another day.
- Goals are looked at once a month by the engine, and are part of the save.

## Consequences

- What the free world cannot do, a scenario cannot do either. Laws of a new kind, new organizations and new countries are not possible.
- Countries have the borders of today in every past day. A map for each year would need sources with a licence that nobody has checked yet.
