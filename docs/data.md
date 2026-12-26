# Real data

Everything a new game knows about the world is in `data/world.pack`, built by one program from files anyone can check. Nobody edits it by hand.

```bash
node tools/fetch-data.mjs
cargo run --release -p sp-import -- ~/.cache/superpolitical-data/2026-12-25 data
```

The first command downloads the sources from the archive in the [releases](https://github.com/LuisPeixoto/SuperPolitical/releases) of this
repository and checks each one against `data/sources.json`. The second gives the same bytes on every system.

## Sources and licences

| Source | What it gives | Licence |
|---|---|---|
| [GeoNames](https://www.geonames.org) | Countries, divisions and inhabited places, with their height and which ones are a part of another | CC BY 4.0 |
| [World Bank](https://data.worldbank.org) | Population, production, work, prices, trade, public budget, services and safety of each country, in 64 tables | CC BY 4.0 |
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

## What each country starts from

- **54 measures** of the World Bank: accounts of the nation, taxes, debt, interest, trade by group of products, credit, reserves, schooling, health,
  water, electricity, internet, poverty, inequality and hunger. Each one has its year, almost always the latest published.
- **What a country does not publish** is the middle of the 15 countries with the closest production of a person. It is marked as generated.
- **Migration** is the year in the middle of 2015 to 2025. The latest one alone says that Germany loses 334 thousand people a year, because of who goes
  back to Ukraine, and the game would repeat it for ever.
- **Currencies**: 154 of them, with the published rate of the largest country that uses each one.

## Rules written by hand

`data/rules/` has what is not a statistic: names of the divisions, terms and election days, standing of each country, and names to invent people
from. Every person of the game is fictional.

`data/culture/culture.json` has the faiths, the visitors and the strength of the teams of the first day: round numbers from general knowledge, and not
statistics.

## Outlines

`sp-import` gives each polygon of Natural Earth to the region of the game that has most of its places, joins the ones of the same region and keeps
each border once, for both sides. The result is `data/shapes.pack`. Only the outline comes from there: names, codes and people are the ones above.

## Known gaps

- About 490 of the 3,826 regions have no outline of their own, most of them small islands or recent divisions. Kenya still has the outline of its
  old provinces. Their places are on the map, and the panel opens from them.
- Municipalities have no outline: they are points. There are no roads, railways, rivers or airports yet.
- Outside Brazil the values of a municipality are estimates. The area is the weakest one: it is shared out by population, not measured.
- The calendars of the 40 countries with most people, 82% of the world, were checked on 25 December 2026: of 200 rules, 134 were confirmed in a law,
  an electoral authority or the news of the day, and 66 were not, almost all about regions and municipalities. Another 29 countries were compiled
  from general knowledge, and the rest have a default rule. `inspect` says which one it is, with the page where it was read.
- Where regions or cities of a country vote on different days, all of them follow the rule of most people.
- Who is appointed from above stays until death. Governments that change their governors come in phase 5.
- A vote suspended by a war, as in Ukraine, keeps the rule of the law.
- GeoNames does not say which city is the capital of Israel, of Palestine and of Western Sahara, and neither does the game.
- Trade between two countries, crimes other than homicide, queues in hospitals and the quality of houses and roads have no table of all the countries.
  The [economy guide](economy-guide.md#what-is-published-and-what-is-not) says how each one is worked out.
- The share of the budget that goes through municipalities is the same in every country.
