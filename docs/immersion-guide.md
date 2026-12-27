# Immersion guide

What phase 11 added: ways to look at the map, what the land is for, life outside politics, movement and music. The engine part is in
`crates/sp-culture`, and its numbers in `data/culture/`.

## Four ways to look at the map

| View | Where it comes from |
|---|---|
| Political | One colour for each country, never the one of a neighbour |
| Geographic | The relief of Natural Earth |
| Topographic | Heights of 237,530 inhabited places of GeoNames. Between them the height is estimated, and where nobody lives within four degrees there is none |
| Satellite | The Earth at night: each city shines by how many people it has and what they can pay **in this game**, so it changes with it |

A layer goes over any of them. `node scripts/heights.mjs <geonames-cities500.zip>`, in `apps/desktop`, draws the heights again.

## What the land is for

Each municipality is a rural area, a city, an industrial zone, an economic zone or a military zone. It comes from what is made there against the rest of
the country, from how many people live in each square kilometre, and from where the forces have a base. It is not stored: it changes when they do.

GeoNames marks which places are a part of a larger one, and the screen of a city tells districts from villages, with the height of each.

## Life outside politics

Each part is in the game because it changes something else, and `crates/sp-engine/tests/culture.rs` proves it by living the same months twice.

| Part | What moves it | What it changes |
|---|---|---|
| Tourism | Violence, wars, diseases, the currency, campaigns, visas | Money that comes from abroad, and work |
| Sport | A cup every four years, from 2026 | Pride, and what people think of who governs, for about a year |
| Culture | What the state gives to four sectors | Work, pride and visitors |
| Faith | What who governs believes, and meetings | The support of who is old, informal or a farmer |
| Homes | Rents against wages | The patience of who does not own one |
| Phones and shops | Money, science and the network | What a country can make, and work in shops |
| Traffic | How many people, how many buses | What a country can make |
| Patents | Research | Money that comes from abroad |

On the first day, faiths, visitors and the strength of the teams are round numbers written by hand from general knowledge. They are not statistics, and the
screen says so. Clubs are invented.

## Movement

- A map begins where the last one was, and flies: from the planet to a country and to a city is one movement.
- News slides in when it happens, a chamber fills from one wing to the other, and the night of an election counts place by place.
- *Reduce motion*, in the settings or in the system, turns all of it off.

## Music

Ten tracks, each one for a part of the game. A screen of the same part goes on with the same music; another one comes in with a fade. Search, settings, saved
games, news and indicators keep what is playing. *Music*, in *Settings*, turns it off, and then no file is read.

The files are not in the repository. `node tools/fetch-music.mjs` brings them to `music/`, and a copy of the game without them is silent and says so.
[ADR 0020](adr/0020-music-without-a-seam.md) says how a loop has no seam.

## Limits of today

- There is no photograph from space. The free ones are heavy, and the view at night says more about the game.
- Districts exist only where GeoNames lists them, and have people but no figures of their own.
- Movement and music were tried by automatic checks and by who made them. Nobody who uses a screen reader has tried the game yet.

## Checking it

```bash
cargo run --release -p sp-engine --example culture -- 1 9
cargo test -p sp-engine --test culture
cd apps/desktop && node tests/music.mjs
```
