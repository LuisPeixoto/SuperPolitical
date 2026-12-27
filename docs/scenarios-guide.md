# Scenarios and past days guide

A game does not have to begin today. It can begin on a day of the past, or in a world that somebody prepared (phase 12).

## Days of the past

*New game*, **Historical**: 1945, 1964, 1989 and 2008. Each one has people, production, schools, hospitals, births, regimes, organizations and friendships of
that day, in `data/history/history.json`.

| Day | People, in this game | What is different |
|---|---|---|
| 24 October 1945 | 2.4 thousand million | Most cities are poor again, and the only organizations are the UN, the IMF and the World Bank |
| 1 January 1964 | 3.3 thousand million | Two blocs, juntas in a good part of South America, no internet and little vaccination |
| 1 January 1989 | 5.2 thousand million | Prices that double in months in some countries, and twelve members in what will be the EU |
| 1 January 2008 | 6.8 thousand million | A year that begins with less money everywhere |

The numbers are percents of today, by continent and for the largest countries, written by hand from general knowledge. They are not statistics. **Countries have
the borders and the names of today**: the republics of the Soviet Union and of Yugoslavia are there, governed without votes and friends of each other. People are
invented, as always. An organization that did not exist yet has no members, and nobody creates it later.

## The editor

*Scenarios*, in the main menu.

- **Countries**: what one makes, how it is governed, and who it is at war with.
- **Borders**: who receives a region, and a click on it.
- **Blocs**: a click enters or leaves.
- **Characters**: who governs a country from the first day, with a name and an age.
- **Parties**: how many people like each one.
- **Goals**: up to eight, such as low inflation for four years, peace, or staying in a bloc. The game says how far each one is in *Month* and in *My
  decisions*.

The checks run on the real world of the scenario a moment after each change. *Test 30 years* lives it without anybody, in about a minute, and says what
happened. *Play* saves it and opens *New game*.

To share it, *Copy the text* and send it. Whoever pastes it in *Receive a scenario* has the same world, down to the same people, because the seed is in it. The
files are in the folder `scenarios` of the games.

## The file

A small text in JSON. Places go by codes and names, so a file works with other versions of the data.

```json
{
  "format": 1, "name": "South America united", "story": "", "author": "", "seed": "UNION",
  "start": "2040-01-01", "base": "today",
  "changes": [
    { "change": "bloc", "country": "CL", "bloc": 4, "joins": true },
    { "change": "border", "region": "BR/Acre", "country": "BO" },
    { "change": "head", "country": "BR", "given": "Nair", "family": "Couto", "female": true, "age": 61 }
  ],
  "goals": [{ "kind": "bloc", "country": "CL", "bloc": 4, "years": 20, "main": true }]
}
```

`base` is `today` or one of the years above. Changes: `product`, `inflation`, `idle`, `approval`, `forces`, `regime`, `bloc`, `border`, `war`, `trust`, `law`,
`price`, `head` and `party`. Goals: `inflation`, `idle`, `approval`, `growth`, `poverty`, `peace`, `bloc`, `warming` and `votes`.

`scenes` brings scenes for the life of who plays: the [story guide](story-guide.md) has their format. In *Workshop* they can also enter every new life.

A scenario of a stranger can only do what is in this list: [ADR 0021](adr/0021-scenarios-are-data.md).

## Workshop

*Workshop*, in the main menu, has the challenge of the week, what is on this computer and the shelf of the shared world you are in. The challenge comes from the
calendar, so everybody has the same world without asking any server. On the shelf people leave scenarios, like them and report them; three reports hide one until
who hosts looks at it.

## Checking it

```bash
cargo run --release -p sp-engine --example past -- 6
cargo test -p sp-engine --test scenario
```
