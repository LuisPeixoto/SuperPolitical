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
| `economy BR,US --years 10` | Shows money and people in some countries, year by year |
| `seeds --count 3 --years 30` | Lives several worlds and refuses the ones that are impossible or look like no real one |
| `verify my.world` | Checks that every total closes, every event has a cause and the file is whole |
| `bench --years 1` | Lives in a new world without saving and says how long each part takes |
| `world sources` | Lists the sources of the data and their licences |

`world new test.world --only BR,AR,UY` makes a small world, good for quick experiments.

## How a day works

`World::advance` calls the systems in a fixed order. Each one sees what the ones before it changed today.

1. **Population** (`sp-people`): births and deaths in 60 groups of each municipality. On 1 January a part of each age moves to the next.
2. **People with a name** (`sp-people`): who dies today, by age.
3. **Offices** (`sp-politics`): somebody replaces who died, fiscal years begin, countries vote and winners take office, each on its own calendar.

4. **Economy** (`sp-economy`), on the first day of the month: production, work, taxes, credit, prices, trade, central banks and companies. Budgets are
   decided on the first day of the fiscal year, and the numbers of the month are written down.
5. **Society** (`sp-society`), on the second day: services, violence, mood, disease, protests and moves. Mayors decide two days after their fiscal
   year begins.

6. **Governments** (`sp-government`), every day: bills move, crises end and new heads form cabinets. On the fourth day of the month: what laws change,
   loyalty, works, new bills and the month of the player.

7. **Elections** (`sp-elections`): before the offices, the votes of the day are counted; after the governments, campaigns, polls and careers live
   their day. Movements change on the fifth day of the month.

8. **The world** (`sp-geopolitics`), after elections: votes of organizations and the desk of the player every day; trust, tension and treaties on the
   fifth day of the month, disputes and conflicts on the sixth, organizations on the seventh, forces and energy on the eighth.

9. **Lives** (`sp-lives`), after the world: interviews and exams every day; memory, loyalty, families, work and dossiers once in a month. The end of a life is
   judged on its day.

10. **Institutions** (`sp-institutions`), after lives: cases, votes, rulings, posts and operations every day; acts on the twelfth day of the month, press on
    the 13th, parliaments on the 14th, courts on the 15th, groups on the 16th and intelligence on the 17th.

11. **Progress** (`sp-progress`), after institutions: diseases every week; science on the 18th, nature on the 19th, care on the 20th and disasters on the
    21st.

12. **Culture** (`sp-culture`), after progress: the final of a cup on its day, and everything else on the 23rd.

13. **Markets** (`sp-markets`), last: prices and missions every day, and the company and the income of the player on the 22nd.

The [economy guide](economy-guide.md), the [government guide](government-guide.md), the [elections guide](elections-guide.md), the
[geopolitics guide](geopolitics-guide.md), the [people guide](people-guide.md), the [institutions guide](institutions-guide.md) the
[markets, science and climate guide](markets-climate-guide.md) and the [immersion guide](immersion-guide.md) say what each of them does.

What the player decides happens between two days, and is written down as an **order**. When a game goes back to a day, the orders after the last copy
are done again on the same days, so the world is the same.

Countries are worked on at the same time by all the cores. The result never depends on that.

## The crates

| Crate | What it has |
|---|---|
| `sp-core` | Dates, calendars, exact numbers, chance, events, and how all of it becomes bytes |
| `sp-geo` | The places of the world, their values with origin, and the data package |
| `sp-import` | The program that builds the package. The game does not use it |
| `sp-people` | Population in groups and people with a name |
| `sp-politics` | Offices, terms, and how votes become offices and seats |
| `sp-geopolitics` | Relations, treaties, organizations, forces, conflicts, energy and resources |
| `sp-institutions` | Acts, cases, courts, press, network, groups, linked bodies and intelligence |
| `sp-progress` | Technologies, forests, climate, disasters and diseases that travel |
| `sp-culture` | Visitors, sport, culture, faith, homes, shops and phones |
| `sp-server` | A world for several people: who enters, what they say, treaties between them and the pace |
| `sp-markets` | Daily prices, what the player owns, a company and a post abroad |
| `sp-lives` | Memory, families, work, what is known of somebody and the end of a life |
| `sp-elections` | Voters, races, campaigns, the career of the player and movements |
| `sp-economy` | Accounts, companies, prices, central banks, trade and budgets |
| `sp-society` | Services, violence, mood, disease, protests and migration |
| `sp-government` | Laws, cabinets, parliaments, works, crises and what the player can decide |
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
- **A change in the state changes the format.** Increase `FORMAT` in `sp-save` and write how a game of the version before
  becomes one of the new one, as in `crates/sp-engine/src/before.rs` ([ADR 0013](adr/0013-older-games.md)).
- **What multiplies an amount is checked when a game opens.** A damaged file may say anything, and `fits` refuses what no world can have.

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
| A panel opens in less than 150 ms while the years pass | `crates/sp-session/tests/speed.rs` |
| A hundred worlds live thirty years with no open account or impossible value | The *Seeds* workflow, every night |
| Interest and taxes spread in the order the guide says, and the first month has no jump | `crates/sp-economy/tests/shocks.rs` |
| A game of the version before opens and goes on | `crates/sp-save/tests/game.rs` |
| The data package is built again with the same bytes | The *World* job of the pipeline |

## What it does not do yet

Nobody has a party, and laws, ministers and courts do not exist: governments decide budgets by rules, and the player decides nothing. Roads, ports and
power plants are a quality of each town, not things on the map. All of that comes with the next phases.
