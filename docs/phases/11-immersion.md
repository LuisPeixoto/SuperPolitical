# Phase 11: Immersion (v0.11.0)

> **Done** on 26 December 2026. How it works is in the [immersion guide](../immersion-guide.md). What was delivered differently from the plan:
>
> - The satellite view is the Earth at night, drawn from the cities of the game, and not a photograph.
> - Districts come from the places that GeoNames marks as a part of a larger one. They have people, and no figures of their own.
> - No session with people who use assistive technology was possible. The automatic checks and the keyboard paths pass, and that is not the same.
> - The music was heard and measured in a browser. The three webviews are measured before the release.

**Goal.** Everything on, everything smooth, everything beautiful. No new system changes the rules; the world gains depth and the game
meets every measured goal.

**Depends on.** Phase 10.

## What ships

- **Map**: political, geographic, topographic and satellite views; neighbourhoods where open data exists; rural, industrial, economic and military areas.
- **Culture, sport, tourism, religion, property, retail, telecommunications and patents**, each accepted only if it changes another system.
- **Motion**: transitions between scales, the count of an election, the arrival of news; all of it respects reduced motion.
- **Sound**: the original [soundtrack](#soundtrack), ten tracks tied to the screens, off with one switch.
- **Performance pass** with every system on, and an accessibility pass with people who use assistive technology.

<!-- plan:start -->
## Screens

1 new, 3 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [World](../../design/screens/world.webp) | Grows | Political, geographic, topographic and satellite views | MAP-06 |
| [City up close](../../design/screens/city.webp) | Grows | Neighbourhoods, rural areas, industrial regions, economic zones and military land | DAD-08, MAP-07 |
| [Culture, sport and tourism](../../design/screens/culture-sport-tourism.webp) | New | Tourism, sport, culture, religion, property and retail, each with an effect on another system | EXT-01 |
| [Settings](../../design/screens/settings.webp) | Grows | The switch of the music | INT-06 |

## Requirements

| ID | Requirement |
|---|---|
| MAP-06 | The player switches between political, geographic, topographic and satellite views |
| MAP-07 | The map tells apart rural areas, industrial regions, economic zones and military territories |
| INT-06 | Each part of the game plays its own music from the original soundtrack, and one switch in Settings turns it off |
| EXT-01 | Complementary modules (tourism, sports, religion, culture, real estate, retail, telecommunications, patents) are accepted only when they change another system |
| DAD-08 | Districts and neighbourhoods come in where open data exists |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Scales | Planet, continents, countries, states and provinces, administrative regions, municipalities, districts, neighbourhoods, rural areas, industrial regions, economic zones, military territories | MAP-07, DAD-08 |
| Views | Political, geographic, topographic, satellite | MAP-06 |
| Modules | Religion and cultural institutions, tourism, sports, patents and discoveries, telecommunications, housing market, urban mobility, retail, property, culture | EXT-01 |
| Territories | Recognized countries and territories with special status, continents, states, provinces, departments, regions, districts, cities, capitals, subdivisions with available data, dependencies, autonomous regions, islands, overseas territories | DAD-08 |
<!-- plan:end -->

## Soundtrack

The music is composed and approved (26 December 2026, commit `619b438`). It lives as code in [`tools/soundtrack`](../../tools/soundtrack/README.md),
which renders the same files again. This phase connects it to the game and **does not change it**.

| Track | Screens |
|---|---|
| 01 Tema principal | Main menu, new game, create character, creating the world, scenario editor, shared world |
| 02 Um mundo que não espera | World, country, city, world history, observer, sandbox, economy, central bank, foreign trade, energy, science, companies, my company, stock market, society, health and education, public safety, migration, environment, culture, relations, negotiation, organizations, armed forces |
| 03 Primeiro mandato | City council, city hall, your character, career, movements |
| 04 Gabinete | Cabinet, ministries, laws, floor vote, budget, public works, state government, advisors, my decisions, reports, forecasts, monthly summary |
| 05 Campanha | Campaign, debate, electorate, parties, found a party |
| 06 Noite de apuração | Election night |
| 07 Sala de crise | Crisis room, conflict, world conflicts |
| 08 Dossiê | Dossier, lobby, justice, intelligence, press, press conference, social network |
| 09 Posse | Government transition, and the moment the player wins an office |
| 10 Queda e legado | Fall from office, legacy |

How it behaves:

- Search, settings, saved games, the screen map and any indicator keep what is already playing.
- Going to a screen of the same track does not start it again. Another track comes in with a fade, never a cut.
- 02 and 04 to 08 use their looping version. 01 and 03 play to the end, rest and come back; 09 and 10 play once and give way to 02.
- One switch, *Música*, in Settings. It takes effect at once, is kept between sessions, and off means that no music file is even loaded.
- The music stops when the window is hidden. If a file fails or the system has no sound, the game goes on in silence.

What was decided ([ADR 0020](../adr/0020-music-without-a-seam.md)):

- The switch is in the picture of [Settings](../../design/screens/settings.webp).
- MP3 at 192 kbps, 37 MB in all, with a loop that does not depend on the decoder.
- The files live in a release of the repository and go inside of the installers.
- The shell hands the bytes to the interface, so the content security policy still forbids all media.

## Branches, in order

1. `feat/map-views`, 2. `feat/map-areas`, 3. `feat/neighbourhoods`, 4. `feat/tourism-sport-culture`, 5. `feat/property-retail-telecom`, 6. `feat/motion`, 7. `feat/sound`
8. `perf/engine`, 9. `perf/interface`, 10. `test/accessibility-sessions`, 11. `docs/immersion-guide`, 12. `release/0.11.0`

## Done when

- Every non-functional goal of the [requirements](../requirements.md) is measured and met with all systems on, on the three operating systems.
- Each extra module has a test that proves its effect on another system.
- Every screen has its music or keeps the current one, and a test fails when a new screen is left out of the list.
- With the switch off, no sound is heard and no music file is loaded, on the three systems, also after opening the game again.

## Risks

| Risk | Answer |
|---|---|
| Satellite images are heavy or have closed licences | Only open sources; the pack is optional and downloaded with consent |
| Music tires in a long game | Long tracks, soft fades, rests between plays and one switch |
| A webview does not play the format or cuts the loop | Measured on the three systems before the format is chosen |
