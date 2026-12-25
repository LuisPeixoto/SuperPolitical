# Architecture

This is the plan the first phases follow. A decision that is confirmed or changed becomes an ADR in `docs/adr/`.

## Two halves

The **engine** is a set of Rust libraries that know nothing about windows. The **app** is a Tauri shell that starts the engine, sends it actions
and shows what it answers. The same engine runs in the command line, in the tests and, in phase 12, in a server.

```
crates/
  sp-core        time, events, identifiers, random streams, fixed-point numbers
  sp-geo         countries, regions, municipalities, localities, the data package
  sp-import      builds the data package from its sources
  sp-people      characters, groups, families, careers
  sp-economy     ledger, companies, government finance, money, trade
  sp-society     health, education, crime, opinion, migration
  sp-politics    offices, parties, laws, elections, public bodies
  sp-world       diplomacy, organizations, conflicts
  sp-influence   justice, press, networks, intelligence
  sp-save        games, history, recovery, upgrades between versions
  sp-engine      the scheduler that puts the systems together
  sp-cli         the command line
apps/desktop     Tauri 2 shell (src-tauri) and interface in Svelte 5 and TypeScript (src)
design/          the reference the interface follows
tools/           checks and generators
```

Each crate is created in the phase that needs it, not before.

## Rules

- **Systems talk through events and shared data**, never by calling each other (SIM-14).
- **One list of actions** for the player and for the agents, with the same rules (SIM-06).
- **Rules are data**: offices, electoral systems, laws and countries live in validated files (ARQ-08).
- **Same seed, same world**: integers and fixed point, one random stream per system and entity, results independent of the order of threads (SIM-11, SIM-13).
- **Every effect has a cause on record** (SIM-08).
- **The interface decides nothing and calculates nothing.** It sends actions and shows answers.
- **Errors are for people**: a small set of kinds, each with a sentence that says what to do.

## Between the engine and the interface

| Need | Way |
|---|---|
| The days as they pass | A Tauri channel with a limit; the interface can miss a drawing, never a day |
| Layers of the map and long series | Binary answers |
| One panel, one search, one action | A command with a typed answer |
| Small notices | Events |

Every question goes through one command, `engine`, with a name and typed arguments (`crates/sp-session`, `apps/desktop/src/lib/engine/types.ts`).
Both sides carry the number of the contract, and the interface says so when they differ. A screen that follows the days uses `follow`: one question
at a time for each subject, and the last one is always answered.

In a browser, `crates/sp-session/examples/serve.rs` answers the same questions, so the screens are developed and tested with the real world:

```bash
cargo run --release -p sp-session --example serve -- apps/desktop/dist target/games
```

## State and saves

The state of the world stays in memory, in columns, with numeric identifiers. A game is one SQLite file: the log of events, the history that
can be consulted and a full copy of the state from time to time. Going back to any date means opening the nearest copy and repeating the log.

## Stack

| Part | Choice | Decided in |
|---|---|---|
| Engine | Rust, edition 2024 | Requirements |
| Shell | Tauri 2 | Requirements |
| Interface | Svelte 5, TypeScript, Vite | [ADR 0001](adr/0001-interface-stack.md) |
| Map | MapLibre GL JS, with shapes that cross once as numbers | [ADR 0009](adr/0009-map.md), [ADR 0010](adr/0010-map-shapes.md) |
| Numbers, chance and results | Whole numbers, one generator per system, entity and day | [ADR 0005](adr/0005-same-world-everywhere.md) |
| State | Columns in memory | [ADR 0006](adr/0006-state-in-columns.md) |
| Saves | One SQLite file per game | [ADR 0007](adr/0007-saves.md) |
| Real data | One package, built by one program | [ADR 0008](adr/0008-data-package.md) |
| Advisors' text | Templates; optional local model or the player's own key | ADR in phase 10 |
