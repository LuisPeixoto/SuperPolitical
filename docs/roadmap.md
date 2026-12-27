# Roadmap

Superpolitical grows in twelve phases. Each one ends in a release that works on **Windows, macOS and Linux**, and each one says which
screens it delivers, which requirements it meets and which content it must cover.

<!-- plan:start -->
| Phase | Release | New screens | Screens that grow | Requirements | Progress |
|---|---|---|---|---|---|
| [1. Design system](phases/01-design-system.md) | v0.1.0 | 2 | 0 | 4 | [#3](https://github.com/LuisPeixoto/SuperPolitical/issues/3) |
| [2. World engine](phases/02-world-engine.md) | v0.2.0 | 0 | 0 | 21 | [#4](https://github.com/LuisPeixoto/SuperPolitical/issues/4) |
| [3. Living map and observer](phases/03-living-map.md) | v0.3.0 | 14 | 1 | 22 | [#5](https://github.com/LuisPeixoto/SuperPolitical/issues/5) |
| [4. Economy and society](phases/04-economy-society.md) | v1.0.0 | 10 | 4 | 33 | [#6](https://github.com/LuisPeixoto/SuperPolitical/issues/6) |
| [5. Government and laws](phases/05-government-laws.md) | v1.0.0 | 12 | 2 | 24 | [#7](https://github.com/LuisPeixoto/SuperPolitical/issues/7) |
| [6. Parties and elections](phases/06-parties-elections.md) | v1.0.0 | 11 | 6 | 20 | [#8](https://github.com/LuisPeixoto/SuperPolitical/issues/8) |
| [7. Geopolitics and defence](phases/07-geopolitics-defense.md) | v1.0.0 | 7 | 5 | 25 | [#9](https://github.com/LuisPeixoto/SuperPolitical/issues/9) |
| [8. People, families and careers](phases/08-people-careers.md) | v1.0.0 | 2 | 4 | 8 | [#10](https://github.com/LuisPeixoto/SuperPolitical/issues/10) |
| [9. Justice, media and intelligence](phases/09-justice-media-intelligence.md) | v1.0.0 | 4 | 5 | 23 | [#11](https://github.com/LuisPeixoto/SuperPolitical/issues/11) |
| [10. Markets, science, climate and advisors](phases/10-markets-science-climate.md) | v1.0.0 | 6 | 4 | 17 | [#12](https://github.com/LuisPeixoto/SuperPolitical/issues/12) |
| [11. Immersion](phases/11-immersion.md) | v1.0.0 | 1 | 3 | 5 | [#13](https://github.com/LuisPeixoto/SuperPolitical/issues/13) |
| [12. Expansion](phases/12-expansion.md) | v1.0.0 | 2 | 1 | 3 | [#14](https://github.com/LuisPeixoto/SuperPolitical/issues/14) |
<!-- plan:end -->

**Done:** the twelve phases, released as 1.0.0, and [version 2](version-2.md), which puts one life inside that world.

**The first playable version (V1) is phase 6**: Brazil in detail inside a whole world simulated in aggregate, from councillor to president.

## How to read it

- The page of each phase has the goal, what ships, the screens, the requirements, the content to cover, the branches in order, what
  "done" means and the risks.
- [Screens](screens.md) goes the other way: pick a screen and see in which phases it is born and grows.
- [Requirements](requirements.md) and [content lists](content-lists.md) say what the game must do, with the phase and the screens of each item.
- These tables are written by `node tools/plan.mjs` from the files in `docs/plan/` and `design/screens.json`. The pipeline fails when a
  requirement has no phase, a functional requirement has no screen in its phase, or a screen belongs to no phase.

## Why this order

1. **The design system comes first**, so that every screen that follows is assembled, not drawn.
2. **The engine comes before the map.** The two questions that could sink the project (speed of the engine, map in three webviews) are
   answered with measurements in phase 2.
3. **The economy comes before power.** Without real accounts, a budget is decoration.
4. **Power comes before elections.** One has to know what an office can do before fighting for it.
5. **Other countries, people, secrets and markets** add depth to a game that can already be played from start to finish.

Screens grow. *World*, for example, is born in phase 3 and gains something in phases 4, 5, 7 and 11. A screen element whose system does
not exist yet is left out, never filled with invented data.

## Rules for every phase

- The interface follows the [design system contract](design-system.md) and the picture of each screen.
- Every branch passes on the three systems before it is merged ([platforms](platforms.md)).
- Every feature ships with tests, a guide and a line in the [changelog](../CHANGELOG.md).
- From phase 2 on, the engine can always run 30 years without a player, with the same result on the three systems.
- Before a phase closes, the [approval criteria](engineering-guidelines.md#17-final-approval-criteria) are checked and what was not met is written down in an issue.
