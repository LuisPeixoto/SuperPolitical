# 0014. Laws, offices and parties are data

**Status:** accepted, phase 5.

## Situation

The game starts with 54 laws, 11 types, 6 offices, 16 ministries, 16 kinds of works, 9 crises and the parties of a world. Players will want more of
all of them (requirements ARQ-08 and LEI-01). If each law were code, only programmers could add one, and the engine would grow with every idea.

## Decision

- `data/government/*.json` has every rule. The files are inside the program, so there is nothing to lose or to edit by accident in a game.
- The engine knows only **levers** (what a law can move, such as a tax or the reach of the police) and **powers** (what an office can do). A law is
  a list of parameters, and each parameter moves levers and moods by an amount per unit.
- Every law, type, ministry, work, crisis and party has a **number that is never used again**. Games keep the number, never the text.
- The files are read once and checked: unknown levers, limits out of order, repeated numbers and missing texts stop the program, in the tests.
- The names come in the two languages beside the rule, not in the catalogues of the interface: a new law is one line in one file.
- The interface asks for the rules and offers only what the office of the player allows. The engine refuses the rest again, with a reason.

## Cost

A law can only do what the levers do. A new lever is code, in one place, with a test. A law that depends on another one is not possible yet.
