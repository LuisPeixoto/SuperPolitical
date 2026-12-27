# Architecture

How the program is divided and the rules between its parts. Each decision that others will ask about has an ADR in `docs/adr/`.

## Two halves

The **engine** is a set of Rust libraries that know nothing about windows. The **app** is a Tauri shell that starts the engine, sends it actions
and shows what it answers. The same engine runs in the command line, in the tests and in a server.

```
crates/
  sp-ages         what a country remembers for generations, and what stops being impossible
  sp-cli          superpolitical from the command line
  sp-core         time, events, identifiers, randomness and exact numbers of the Superpolitical engine
  sp-culture      tourism, sport, culture, religion, housing, retail and telecommunications of the Superpolitical world
  sp-economy      accounts, companies, prices, budgets and trade of the Superpolitical world
  sp-elections    voters, races, campaigns, parties of the player and movements of the Superpolitical world
  sp-engine       the world of Superpolitical and the scheduler that advances it
  sp-geo          countries, regions, municipalities and localities of the Superpolitical world, and the package they come in
  sp-geopolitics  relations, treaties, organizations, forces, conflicts, energy and resources of the Superpolitical world
  sp-government   parties, laws, ministries, works and decisions of the Superpolitical world
  sp-import       builds the data package of Superpolitical from its sources
  sp-institutions courts, cases, press, social network, lobby, agencies and intelligence of the Superpolitical world
  sp-lives        memory, families, work, legacy and what is known about people of the Superpolitical world
  sp-markets      shares, bonds, funds, property, goods and coins, the company of the player and the life of a diplomat
  sp-people       population in groups and people with a name in the Superpolitical world
  sp-planet       weak signs of rare things, projects of decades, the order of the world, tables of many countries, secrets, and what belongs to one country only
  sp-politics     offices, terms and elections of the Superpolitical world
  sp-progress     technology, climate, disasters, diseases and the environment of the Superpolitical world
  sp-regimes      constitutions article by article, coups as long operations, dictatorships with an elite, crowns, cabinets that fall and regions that want to leave
  sp-save         games of Superpolitical on disk
  sp-server       one Superpolitical world for several people, that keeps going when everyone leaves
  sp-session      the game that is open: the clock, the saves and the answers to the screens of Superpolitical
  sp-society      services, crime, mood, health and migration of the Superpolitical world
  sp-story        the days of who plays: scenes written by hand, the people around, promises and what comes back years later
  sp-supply       from the field to the table: chains with owners and stocks, what is missing, who profits, the machine of the State and what lives outside of it
  sp-war          the war as it is seen from the table of who decides it: why, by whom, with what, what is told and what it leaves
apps/desktop     Tauri 2 shell (src-tauri) and interface in Svelte 5 and TypeScript (src)
data/            real data, rules and scenes
design/          the reference the interface follows
tools/           checks and generators
```

The [story guide](story-guide.md) says what each crate of version 2 does.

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

In a browser, `crates/sp-server/examples/serve.rs` answers the same questions, so the screens are developed and tested with the real world:

```bash
cargo run --release -p sp-server --example serve -- apps/desktop/dist target/games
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
