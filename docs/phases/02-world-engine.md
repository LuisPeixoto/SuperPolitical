# Phase 2: World engine (v0.2.0)

> **Done** on 25 December 2026. How to use it is in the [engine guide](../engine-guide.md). What was delivered differently from the plan:
>
> - The world has 250 countries and territories, 100,904 municipalities and 237,904 places, more than the 185,000 expected.
> - The calendar comes from rules written for 69 countries, 40 of them checked against their sources. The others have a default one, and the game
>   says it is generated ([#24](https://github.com/LuisPeixoto/SuperPolitical/issues/24)).
> - Of the municipality data (DAD-04), what depends on parties is missing: ruling party, voting intention and electoral history from before the
>   game. It comes in phase 6, with the parties. Infrastructure and activities come with the economy, in phase 4.
> - The values of a municipality are the ones of the first day. Only the population, the people with a name and the offices live in this phase.
> - The program is called `superpolitical-cli`, because `superpolitical` is the app.
> - Drawing with wgpu was not measured: see [ADR 0009](../adr/0009-map.md).

**Goal.** A Rust library that holds the whole world and advances it day by day, always with the same result for the same seed,
on the three systems. There is no new screen: it runs from a command line. It also answers, with measurements, the two
questions that could sink the project: is the engine fast enough, and can the three webviews draw the map?

**Why now.** The requirements put simulation before interface. A map over an engine that cannot keep up would be thrown away.

**Depends on.** Phase 1 for the workspace and the pipeline.

## What ships

| Part | What it does |
|---|---|
| Time | Calendar with years, terms, fiscal years and legislatures per country; the daily, weekly, monthly, quarterly and yearly rhythms |
| Events | Permanent record with date, place, people, causes and effects; the only way systems talk to each other |
| World state | Columns with numeric identifiers for countries, regions, municipalities, localities, groups and people |
| Randomness | One generator per system and entity, so the order of parallel work never matters |
| Geography | Import of countries, divisions and about 185,000 localities, with hierarchy, source, period, method and confidence for each value |
| Reconciliation | Missing values estimated from the level above; the sum of the cities always equals the state and the country |
| People | Office holders for every municipality, state and country; age, birth, death, and the minimum life cycle later phases build on |
| Saves | One SQLite file per game with periodic full copies and a log between them; recovery after a crash |
| Command line | `superpolitical-cli world new`, `run --years 30`, `inspect`, `verify`, `bench` |

<!-- plan:start -->
## Screens

None. This phase has no interface of its own.

## Requirements

| ID | Requirement |
|---|---|
| SIM-04 | The calendar respects the terms, elections, fiscal years and legislatures of each country |
| SIM-05 | The time of day shown in the interface is only visual in V1; no rule depends on less than a day |
| SIM-08 | Every event keeps its date, place, people involved, causes and effects in a permanent record |
| SIM-11 | The same seed with the same actions gives exactly the same game on every supported operating system |
| SIM-13 | The result does not depend on the order in which parallel tasks finish; each system and entity has its own random generator |
| SIM-14 | Systems talk through events and shared data, never by calling each other directly |
| DAD-01 | The map includes every country, dependent territory, autonomous region, island and area of disputed status |
| DAD-02 | The administrative hierarchy has variable depth and uses each country's names: state, province, department, municipality, district |
| DAD-03 | Municipality and locality are different things: a municipality has a government and a budget, a locality is an inhabited place inside it |
| DAD-04 | Every municipality has the data of the original idea: population, area, government, GDP, revenue, spending, debt, jobs, income, services, companies and electoral history |
| DAD-05 | When official data is missing, the value is estimated from the level above; the sum of the cities always matches the state and the country |
| DAD-06 | Every value keeps its source, period, method and confidence (official, estimated or generated), and the interface shows it |
| DAD-09 | One automated process imports, validates and versions the data; no value of the final package is edited by hand |
| NF-01 | Speed: one simulated day in up to 100 ms, about 18 minutes for 30 years |
| NF-04 | Memory: up to 4 GB in total with the whole world loaded |
| NF-07 | Recovery: a crash loses at most one simulated month and never corrupts the game |
| NF-08 | Repeatability: same result on Windows, macOS and Linux with the same seed |
| ARQ-01 | A Cargo workspace with one package per domain: time and events, geography, economy, society, politics, diplomacy, agents, persistence |
| ARQ-02 | In-memory state in columns, with numeric identifiers |
| ARQ-03 | Simulation on its own threads, parallel by country |
| ARQ-07 | SQLite for games, history and queries, plus periodic copies of the full state |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Scales | Planet, continents, countries, states and provinces, administrative regions, municipalities, districts, neighbourhoods, rural areas, industrial regions, economic zones, military territories | DAD-02 |
| Municipality panel: identity and government | Name, population, area, mayor, ruling party, governor, parliamentary representation, voting intention, political history | DAD-04 |
| Municipality panel: economy and services | GDP, income per person, unemployment, development index, tax revenue, spending, debt, companies, infrastructure, schools, hospitals, crime | DAD-04 |
| Real geography | Borders, administrative divisions, relief, mountains, rivers, lakes, oceans, roads, railways, airports, ports, large cities, natural resources | DAD-01 |
| Test chain: political and economic crisis | Economic crisis, unemployment, discontent, stronger opposition, opposition wins in the states, conflict with the federal government, tax reform blocked, investment falls, deeper recession | SIM-08 |
| Calendar of each country | Terms, elections, fiscal periods, legislatures | SIM-04 |
| Core of the engine | Time, economy, population, agents, companies, governments, elections, institutions, diplomacy, conflicts, events, geography | ARQ-01, SIM-14 |
| Performance | Asynchronous processing, parallelism, selective updates, cache, event-driven simulation, optimized geographic queries, map streaming, geographic and visual level of detail, monitoring | ARQ-03, NF-01, NF-04 |
| Persistence | Incremental writes, automatic saves, recovery, history over time | ARQ-07, NF-07 |
| Territories | Recognized countries and territories with special status, continents, states, provinces, departments, regions, districts, cities, capitals, subdivisions with available data, dependencies, autonomous regions, islands, overseas territories | DAD-01, DAD-02 |
| Municipality data | Official name, country, state, population, area, density, mayor, ruling party, electoral history; GDP, revenue, spending, debt, collection, unemployment, income, companies, activities, industry and farming; development index, crime, infrastructure, schools, hospitals | DAD-04 |
| Fundamental rule | No region is left out for being small, sparsely populated or economically irrelevant | DAD-01, DAD-05 |
<!-- plan:end -->

## Branches, in order

1. `docs/adr-engine`: storage of state, identifiers, fixed-point numbers, save format, map technology.
2. `feat/calendar`
3. `feat/events`
4. `feat/state-columns`
5. `feat/random-streams`
6. `feat/scheduler`: threads, parallel by country, same result with 1 or 16 threads.
7. `feat/data-pipeline`: download list pinned by size and hash, licences recorded, validation, versioned package.
8. `feat/geography-brazil`: the 5,571 municipalities.
9. `feat/geography-world`: every country and territory, and one country with little data as a test.
10. `feat/estimates`: values from the level above, with their confidence.
11. `feat/people-base`
12. `feat/saves`
13. `feat/cli`
14. `test/map-proof`: a throwaway window with 185,000 places on the three systems, measuring frames per second; the result decides between MapLibre in the webview and drawing with wgpu.
15. `test/determinism`: same seed, three systems, same fingerprint of the state, in every CI run.
16. `docs/engine-guide` and `release/0.2.0`

## Done when

- One day with every locality and 60 groups per municipality takes at most 100 ms on the reference machine (8 cores, 16 GB).
- Thirty years run alone, end with every total closed, and give the same fingerprint on Windows, macOS and Linux.
- A process killed in the middle of a save opens again and loses at most one simulated month, one hundred times out of one hundred.
- The map proof has numbers for the three systems and an ADR with the decision.
- `inspect` shows Brazil, Rio de Janeiro, Campos dos Goytacazes with every value and its origin.

## Risks

| Risk | Answer |
|---|---|
| Floating point differs between processors | Money and counts are integers; shared maths uses fixed point or functions we ship ourselves; the fingerprint test runs on x86 and ARM |
| Data licences | Every source has its licence recorded before import; OpenStreetMap stays in a separate file; sources with unclear terms (IBGE, TSE) are not shipped until confirmed |
| WebKitGTK cannot reach 60 frames per second | The plan B (wgpu) is measured in the same branch, not after the interface is built |
