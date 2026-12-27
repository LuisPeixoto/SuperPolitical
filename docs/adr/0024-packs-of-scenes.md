# 0024. Scenes of strangers are read by the reader of the game

**Status:** accepted, version 2.

## Situation

Players want to add their own scenes. A plug-in that runs would be the easiest way to be attacked, and two games with different scenes must not mix.

## Decision

- A pack is the same JSON as the scenes of the game, inside a scenario. It goes through the same reader, with limits of size, of scenes and of every number.
- A pack is known by the print of its text, and that print begins the name of each of its scenes. It never takes the place of a scene of the game.
- A game keeps the text of its packs. It opens anywhere, and a pack that was changed later does not change it.
- Packs enter when a game begins, never in the middle, because orders are repeated when the past is lived again.

## Consequences

- A pack cannot bring pictures, sounds or new effects.
- Packs that were read stay in memory until the program closes. There are at most twelve in a game, of 200 KB each.
