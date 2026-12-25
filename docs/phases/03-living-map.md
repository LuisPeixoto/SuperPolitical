# Phase 3: Living map and observer (v0.3.0)

> **Done** on 25 December 2026. How to play is in the [player guide](../player-guide.md). What was delivered differently from the plan:
>
> - The map does not use PMTiles (ARQ-06): its shapes cross once, as numbers. See [ADR 0010](../adr/0010-map-shapes.md).
> - Municipalities are points, because no source with their outlines was brought in. Districts, neighbourhoods, roads, railways, rivers, airports and
>   military territories are not on the map. The infrastructure layer shows hospital beds, and the economic one GDP per person.
> - The economy does not move, so the layers and panels show the values of the first day, and say so. Only people, offices and elections live.
> - Parties, voting intention, companies and laws do not exist yet. Search finds places and people; the panels leave out what is missing. A person has
>   no party, wealth or reputation, and family likeness comes with families, in phase 8.
> - A character watches and grows old. Work, study and offices come with their systems.
> - The six branches of screens were merged as one, because they share the map, the news and the panels.
> - The map moves at more than 100 frames per second on a Mac with a graphics card, at 40 to 61 on the Windows of the pipeline and at 6 to 15 on its
>   Linux, both without one. A Linux computer with a graphics card was not measured
>   ([#25](https://github.com/LuisPeixoto/SuperPolitical/issues/25)).

**Goal.** The world of phase 2 becomes something you can look at. You open the game, create a world and a character, move from
the planet to one municipality without changing screen, and watch history happen in observer mode.

**Depends on.** The kit (phase 1), the engine and the map decision (phase 2).

## What ships

- **Map**: planet to municipality in one continuous zoom, labels by importance, the political, economic, demographic, electoral, social and infrastructure layers (a layer whose system does not exist yet says so instead of showing invented data).
- **Bridge between engine and interface**: a channel for the stream of days, binary answers for layers and series, and a clear rule that the interface never calculates.
- **Time controls**: pause, speeds, day, week, month and year, and automatic pause by type of event.
- **News from templates**: every story links to its event and to the chain of causes.
- **Search**: one index for places, people, companies, parties and laws.
- **Portrait generator**: the drawn faces become code, so every relevant person has their own face, age with time and look alike within a family. The character editor uses the same generator.

<!-- plan:start -->
## Screens

14 new, 1 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [Main menu](../../design/screens/main-menu.webp) | New | Start, continue, open and leave a game; the living planet behind the menu | n/a |
| [New game](../../design/screens/new-game.webp) | New | Observer mode, start date, world seed and rules | MOD-01 |
| [Create character](../../design/screens/create-character.webp) | New | Name, looks, birthplace, profession, education, beliefs and goals, with a drawn portrait | PER-01 |
| [Creating the world](../../design/screens/creating-world.webp) | New | Real progress of world creation, with the totals checked as they close | DAD-01, DAD-02, DAD-05 |
| [Observer mode](../../design/screens/observer.webp) | New | The world alone: speeds, live events, health of the simulation, follow a person | MOD-01, MUN-01 |
| [Search everything](../../design/screens/search.webp) | New | Cities, people, companies, parties and laws in one index, with a map preview | INT-04 |
| [World](../../design/screens/world.webp) | New | Planet map, zoom to the municipality, territory panel, time controls, events of the day | MUN-01, MUN-02, MAP-01, MAP-02, INT-01 |
| [Country](../../design/screens/country.webp) | New | Country map with the six V1 layers and the origin of each value | MAP-03, DAD-06 |
| [City up close](../../design/screens/city.webp) | New | City panel with government, economy, services and history | DAD-03, DAD-04, DAD-07 |
| [World history](../../design/screens/world-history.webp) | New | Timeline of recorded events, any date of the game, chain of causes | REL-04 |
| [Politician dossier](../../design/screens/dossier.webp) | New | Who the person is: age, ideology, skills, wealth, relationships | PER-02 |
| [Press and networks](../../design/screens/press.webp) | New | News written from templates, each linked to the event that caused it | MID-01 |
| [Your character](../../design/screens/profile.webp) | New | Your character: skills, personality, health, life events | PER-02, PER-03 |
| [Settings](../../design/screens/settings.webp) | Grows | Time step, automatic pauses by type of event, texts without AI | MUN-03, IA-03 |
| [Saved games](../../design/screens/saved-games.webp) | New | Automatic saves, copies, going back to any date, integrity check | REL-04, NF-05, NF-07 |

## Requirements

| ID | Requirement |
|---|---|
| MUN-01 | The world advances without any action from the player |
| MUN-02 | The player pauses, picks the speed and advances by day, week, month or year |
| MUN-03 | Fast-forward stops at the events the player marked as important |
| PER-01 | The player creates a character with name, looks, nationality, profession, education, ideology and goals |
| PER-02 | Characters have age, personality, ideology, skills, wealth, reputation, relationships and ambitions |
| PER-03 | Characters are born, study, work, age, retire and die |
| MID-01 | Every news story comes from an event in the simulation |
| MAP-01 | The map is the main screen and goes from the planet to the municipality without changing screen |
| MAP-02 | Clicking a territory opens a panel with government, economy, society and history |
| MAP-03 | Layers can be turned on and off; V1 brings political, economic, demographic, electoral, social and infrastructure |
| INT-01 | A dark, dense and readable interface, with the map taking most of the screen |
| INT-04 | One search finds any city, person, company, party or law |
| REL-04 | History can show the state of the world on any date of the game |
| IA-03 | The game works fully without generative AI, with template-based texts |
| MOD-01 | Observer mode, also used to test the simulation |
| DAD-07 | The player can go from the planet to any municipality and see its own simulation. Test case: Brazil, Rio de Janeiro, Campos dos Goytacazes |
| NF-02 | Fluidity: map at 60 frames per second; the simulation never freezes the interface |
| NF-03 | Response: a territory panel opens in up to 150 ms |
| NF-05 | Saving: automatic, in the background, with no noticeable pause |
| ARQ-04 | Tauri channels for the continuous stream; events only for small notices |
| ARQ-05 | Binary responses for map layers and long series |
| ARQ-06 | MapLibre GL JS with vector tiles in PMTiles |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Scales | Planet, continents, countries, states and provinces, administrative regions, municipalities, districts, neighbourhoods, rural areas, industrial regions, economic zones, military territories | MAP-01 |
| Seen up close | Cities, roads, rivers, borders, facilities, infrastructure | MAP-01 |
| Municipality panel: identity and government | Name, population, area, mayor, ruling party, governor, parliamentary representation, voting intention, political history | MAP-02 |
| Municipality panel: economy and services | GDP, income per person, unemployment, development index, tax revenue, spending, debt, companies, infrastructure, schools, hospitals, crime | MAP-02 |
| Layers of V1 | Political (countries, states, municipalities, borders); economic (GDP, income, wealth, output); demographic (density); electoral (results, intention); social (poverty, education, health); infrastructure (roads, railways, airports) | MAP-03 |
| Kinds of character | Politicians, presidents, ministers, deputies, senators, governors, mayors, business people, executives, workers, journalists, diplomats, military, judges, scientists, teachers, activists, influencers, union leaders | PER-02 |
| Character data | Identity, age, profession, education, personality, ideology, goals, relationships, work history, wealth, reputation, interests, skills, ambitions | PER-02 |
| Life of a character | Be born, grow, study, work, get rich, lose wealth, enter politics, win offices, die | PER-03 |
| Professions | Medicine, engineering, law, technology, education, management, economics, agriculture, industry, commerce, communication, security, politics, diplomacy, research | PER-01 |
| Controls | Pause, normal speed, fast speed, advance by days, weeks, months and years | MUN-02 |
| Main screen, centre | Country map with shortcuts to politics, economy, elections, military, infrastructure and population | MAP-01, MAP-03 |
| Main screen, news | Latest events, such as votes in parliament, market highs and protests | MID-01 |
| Visual guidelines | Map on most of the screen, dark interface, contextual panels, interactive charts, modern type, consistent icons, smooth animation, live indicators, clear hierarchy, a lot of information without visual noise | INT-01 |
| History | Decisions and consequences; everything that happened in the world | REL-04 |
| Agents | Politician, voter, business person, worker, journalist, diplomat, military, government, central bank, institution: each with goals, limits, information, preferences and the power to decide | PER-02 |
| Character | Name, looks, nationality, first profession, education, ideology, personal goals | PER-01 |
| Observer | Follow the world without interfering | MOD-01 |
| Performance | Asynchronous processing, parallelism, selective updates, cache, event-driven simulation, optimized geographic queries, map streaming, geographic and visual level of detail, monitoring | ARQ-04, ARQ-05, ARQ-06, NF-02, NF-03 |
| Persistence | Incremental writes, automatic saves, recovery, history over time | NF-05, REL-04 |
| Interaction | Click any city; see indicators, leaders, companies, economy and history; follow elections, works, population, investment, crises and local events; compare with other cities | DAD-07, MAP-02, REL-04 |
<!-- plan:end -->

## Branches, in order

1. `feat/bridge`: channel, binary answers, cancellation, version check between the two sides.
2. `feat/map-core`: tiles in the package, projection, zoom, relief.
3. `feat/map-layers`
4. `feat/map-panel`: territory panel under 150 ms.
5. `feat/time-controls`
6. `feat/portraits`
7. `feat/main-menu`, 8. `feat/new-game`, 9. `feat/create-character`, 10. `feat/creating-world`
11. `feat/world-screen`, 12. `feat/country-screen`, 13. `feat/city-screen`
14. `feat/news-templates`
15. `feat/world-history`
16. `feat/profile-dossier`
17. `feat/search`
18. `feat/saved-games`
19. `feat/observer`
20. `test/end-to-end`: open, create a world, run a year, save, close, open again, on the three systems.
21. `docs/player-guide` and `release/0.3.0`

## Done when

- Planet, Brazil, Rio de Janeiro, Campos dos Goytacazes is one zoom, at 60 frames per second, while time runs.
- Closing the app in the middle of an advance and opening it again continues the same game.
- Every screen of this phase is compared with its reference picture and passes the phase 1 checks.
- Thirty years in observer mode run with the window open, without freezing it.

## Risks

| Risk | Answer |
|---|---|
| The amount of data crossing to the interface | The interface asks only for what is on screen; layers are binary; the stream has a limit and drops frames, never days |
| A map with 185,000 names is noise | Labels by importance and zoom, tested with the densest regions |
