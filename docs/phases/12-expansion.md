# Phase 12: Expansion (v1.0.0)

> **Done** on 26 December 2026. How it works is in the [scenarios guide](../scenarios-guide.md) and in the [hosting guide](../hosting-guide.md). What was
> delivered differently from the plan:
>
> - Past days have the borders and the names of today, and numbers written by hand. There is no source with its licence on record for each year.
> - The thirty days of a server were lived in a minute, and not in a month: 2,160 days of a scenario, with people who came and went, without a fault.
> - The world is lived only by the server, so two people cannot have different ones. That the same seed gives the same world on the three systems is
>   checked by the pipeline.
> - The talk is not encrypted by the game. The [security review](../security-review.md) says what that means.
> - In a shared world people run for offices with one winner, and not for a seat of a list.

**Goal.** The world is given to the players: they create scenarios, start in other times and share one world with others.

**Depends on.** Phase 11.

## What ships

- **Scenario editor**: countries, borders, people, parties, rules and goals, with checks before testing and sharing.
- **Historical starts**, each with its own data package and its own calibration.
- **Shared world**: each person in a country or office, on a server that keeps going when everyone leaves; what an absent player's office does; votes on speed; agreements between people.
- **Server**: the same engine without a window, with accounts, limits, moderation tools and backups.

<!-- plan:start -->
## Screens

2 new, 1 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [New game](../../design/screens/new-game.webp) | Grows | Historical starts with their own data | MOD-05 |
| [Scenario editor](../../design/screens/scenario-editor.webp) | New | Countries, borders, people, parties, rules and goals; test and share | MOD-06 |
| [Shared world](../../design/screens/shared-world.webp) | New | Several people in one world, on a server that keeps going | MOD-07 |

## Requirements

| ID | Requirement |
|---|---|
| MOD-05 | Historical mode, with its own data for each starting date |
| MOD-06 | Scenario editor with countries, characters, parties and starting conditions |
| MOD-07 | Multiplayer, with each person in a country or office, on a persistent server |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Historical simulation | Start in different periods; follow elections, governments, borders, economy, technology, demographics and society | MOD-05 |
| What the player builds | Party, companies, wealth, alliances, style of government, policies, their own scenarios | MOD-06 |
| Historical | Start on a historical date | MOD-05 |
| Scenario editor | Create countries, people, conflicts, parties and starting conditions | MOD-06 |
| What it allows | Many players in the same world, each with a country or office; negotiation, alliances and treaties between people; economic competition; elections between players; players' companies; international organizations; persistent servers that keep going with everyone offline | MOD-07 |
<!-- plan:end -->

## Branches, in order

1. `docs/adr-scenarios`, 2. `feat/scenario-format`, 3. `feat/scenario-editor`, 4. `feat/historical-data`, 5. `feat/historical-mode`
6. `docs/adr-multiplayer`, 7. `feat/server`, 8. `feat/sync`, 9. `feat/shared-world-screen`, 10. `feat/moderation`
11. `test/long-server-run`, 12. `docs/hosting-guide`, 13. `release/1.0.0`

## Done when

- A scenario created by a player runs on a shared server for 30 days of real time without intervention.
- Two people on different operating systems see the same world, with the same fingerprint.
- The security review of the server is written, with tests for the refusals.

## Risks

| Risk | Answer |
|---|---|
| Untrusted scenarios and players | Scenarios are data, never code; every action from the network goes through the same rules as in solo play, with limits by player |
| Cost of keeping servers | The server can be hosted by anyone; an official one is a separate decision |
