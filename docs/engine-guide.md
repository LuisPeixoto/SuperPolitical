# Engine guide

The engine holds the whole world and lives it day by day. It knows nothing about windows: the command line, the tests and, from phase 3 on, the app
use the same libraries.

## Try it

```bash
cargo build --release -p sp-cli
```

The program is `target/release/superpolitical-cli`. On Windows it ends in `.exe`.

| Command | What it does |
|---|---|
| `world new my.world --seed "any words"` | Creates a game. The same seed always gives the same world |
| `run my.world --years 30` | Lives thirty years, saving on the first day of each month |
| `inspect "Brazil/Rio de Janeiro/Campos dos Goytacazes"` | Shows a place, with the source, the year and the method of each value |
| `inspect Brazil --game my.world --day 2030-01-01` | The same in a game, on any day it has lived, with what happened and why |
| `verify my.world` | Checks that every total closes, every event has a cause and the file is whole |
| `bench --years 1` | Lives in a new world without saving and says how long each part takes |
| `world sources` | Lists the sources of the data and their licences |

`world new test.world --only BR,AR,UY` makes a small world, good for quick experiments.

## How a day works

`World::advance` calls the systems in a fixed order. Each one sees what the ones before it changed today.

1. **Population** (`sp-people`): births and deaths in 60 groups of each municipality. On 1 January a part of each age moves to the next.
2. **People with a name** (`sp-people`): who dies today, by age.
3. **Offices** (`sp-politics`): somebody replaces who died, fiscal years begin, countries vote and winners take office, each on its own calendar.

Countries are worked on at the same time by all the cores. The result never depends on that.

## The crates

| Crate | What it has |
|---|---|
| `sp-core` | Dates, calendars, exact numbers, chance, events, and how all of it becomes bytes |
| `sp-geo` | The places of the world, their values with origin, and the data package |
| `sp-import` | The program that builds the package. The game does not use it |
| `sp-people` | Population in groups and people with a name |
| `sp-politics` | Offices, terms and elections |
| `sp-engine` | The world and the order of its days |
| `sp-save` | Games on disk |
| `sp-session` | The game that is open: its clock, its saves and the answers to every screen |
| `sp-cli` | The command line |

## People with a face

A person is born with looks, beliefs, skills and a trade, drawn from the culture of the country and from the identity of the person, never from the
day somebody looks at them. The engine keeps ten small numbers for the looks; `apps/desktop/src/lib/ui/face.ts` draws them, so a face
weighs nothing in a game and grows old by itself. The player is one more person, with the same rules.

## Rules for who changes it

- **No `f32` or `f64` in anything the world keeps.** Use whole numbers, `Rate` for shares and `apportion` to divide without losing anything.
- **Chance comes from `Random::new(seed, stream, entity, day)`.** A new system takes a new number in `random::stream`. Never keep a generator from
  one day to the next, and never share one between two entities.
- **Never go through a `HashMap` to decide something.** Its order changes from one run to another. Use a column or a `BTreeMap`.
- **What happens goes to the record**, with its cause. `EventLog::record` stops the program when there is none.
- **The numbers of event kinds, effects and streams are saved.** Add new ones at the end and never use an old one for something else.
- **A change in the state changes the format.** Increase `FORMAT` in `sp-save`. Before version 1.0 old games are refused with a clear message.

When a change is meant to change the world, accept the new result and say why in the commit:

```bash
node tools/check-world.mjs --write
```

## How it is proven

| What | Where |
|---|---|
| Thirty years give the same world on Windows, macOS and Linux, and a day takes less than 100 ms | `tools/check-world.mjs`, at every push |
| The result is the same with 1, 2 and 16 threads | `crates/sp-engine/tests/world.rs` |
| A copy goes on exactly as the original, and a damaged one is refused | `crates/sp-engine/tests/world.rs` |
| Killed a hundred times while it saves, a game always opens and loses at most one month | `crates/sp-cli/tests/cli.rs` |
| Closed in the middle of an advance, a game goes on as if it had not been | `crates/sp-session/tests/session.rs` |
| A panel opens in less than 150 ms while the years pass | `crates/sp-session/tests/session.rs` |
| The data package is built again with the same bytes | The *World* job of the pipeline |

## What it does not do yet

Money does not move, people do not change city or income, and nobody has a party. Births, deaths and work follow the rates each country has today.
The values of a municipality, such as production and debt, are the ones of the first day. All of that comes with the systems of phases 4 to 6.
