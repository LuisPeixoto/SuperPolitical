# Real data

Everything a new game knows about the world is in `data/world.pack`, built by one program from files anyone can check. Nobody edits it by hand.

```bash
node tools/fetch-data.mjs
cargo run --release -p sp-import -- ~/.cache/superpolitical-data/2026-12-25 data/world.pack
```

The first command downloads the sources from the archive in the [releases](https://github.com/LuisPeixoto/SuperPolitical/releases) of this
repository and checks each one against `data/sources.json`. The second gives the same bytes on every system.

## Sources and licences

| Source | What it gives | Licence |
|---|---|---|
| [GeoNames](https://www.geonames.org) | Countries, divisions and inhabited places | CC BY 4.0 |
| [World Bank](https://data.worldbank.org) | Population, production, work, health, public budget and safety of each country | CC BY 4.0 |
| [Natural Earth](https://www.naturalearthdata.com) | Areas under dispute, names in Portuguese, production where the World Bank has none | Public domain |
| [IBGE](https://www.ibge.gov.br) | Population, area and production of each municipality of Brazil | Open data, free to reuse with credit (Decree 8.777/2016). To be confirmed in writing before the game is sold |

A new source needs its licence in `data/sources.json` first.

## From a country to its municipalities

- **Divisions.** Each country uses the most detailed division of GeoNames that covers at least 90% of its places, or the one in
  `data/rules/levels.json`. Where there is none, municipalities are built around the towns of each region.
- **Population.** The places GeoNames lists keep their population. The people it does not list live in small places. A big city and its districts
  are not counted twice.
- **The rest** is shared out from the value of the country, by population, by production or by both. The parts always add up to the whole.
- **Confidence.** *Official* was published for that very place, *estimated* was worked out from the level above, *generated* has nothing
  better to start from. `superpolitical-cli inspect` shows the source, the year and the method of each value.

## Rules written by hand

`data/rules/` has what is not a statistic: names of the divisions, terms and election days, standing of each country, and names to invent people
from. Every person of the game is fictional.

## Known gaps

- Outside Brazil the values of a municipality are estimates. The area is the weakest one: it is shared out by population, not measured.
- The election days of about 60 countries were compiled from general knowledge and have not been checked against their laws. The other countries
  have a default rule, and the game says so.
- GeoNames does not say which city is the capital of Israel, of Palestine and of Western Sahara, and neither does the game.
- The share of the budget that goes through municipalities is the same in every country.
