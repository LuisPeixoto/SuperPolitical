# Phase 11: Immersion (v0.11.0)

**Goal.** Everything on, everything smooth, everything beautiful. No new system changes the rules; the world gains depth and the game
meets every measured goal.

**Depends on.** Phase 10.

## What ships

- **Map**: political, geographic, topographic and satellite views; neighbourhoods where open data exists; rural, industrial, economic and military areas.
- **Culture, sport, tourism, religion, property, retail, telecommunications and patents**, each accepted only if it changes another system.
- **Motion**: transitions between scales, the count of an election, the arrival of news; all of it respects reduced motion.
- **Sound**: a small, discreet set, off with one switch.
- **Performance pass** with every system on, and an accessibility pass with people who use assistive technology.

<!-- plan:start -->
## Screens

1 new, 2 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [World](../../design/screens/world.webp) | Grows | Political, geographic, topographic and satellite views | MAP-06 |
| [City up close](../../design/screens/city.webp) | Grows | Neighbourhoods, rural areas, industrial regions, economic zones and military land | DAD-08, MAP-07 |
| [Culture, sport and tourism](../../design/screens/culture-sport-tourism.webp) | New | Tourism, sport, culture, religion, property and retail, each with an effect on another system | EXT-01 |

## Requirements

| ID | Requirement |
|---|---|
| MAP-06 | The player switches between political, geographic, topographic and satellite views |
| MAP-07 | The map tells apart rural areas, industrial regions, economic zones and military territories |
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

## Branches, in order

1. `feat/map-views`, 2. `feat/map-areas`, 3. `feat/neighbourhoods`, 4. `feat/tourism-sport-culture`, 5. `feat/property-retail-telecom`, 6. `feat/motion`, 7. `feat/sound`
8. `perf/engine`, 9. `perf/interface`, 10. `test/accessibility-sessions`, 11. `docs/immersion-guide`, 12. `release/0.11.0`

## Done when

- Every non-functional goal of the [requirements](../requirements.md) is measured and met with all systems on, on the three operating systems.
- Each extra module has a test that proves its effect on another system.

## Risks

| Risk | Answer |
|---|---|
| Satellite images are heavy or have closed licences | Only open sources; the pack is optional and downloaded with consent |
