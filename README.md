<p align="center"><img src="design/boards/logo.webp" alt="Superpolitical" width="640"></p>

# Superpolitical

**A living-world politics simulator for Windows, macOS and Linux.** Start as a councillor in a small city and reach the presidency, or build
a company, lead a party, represent a country. Every country, city, company and person decides on their own, with or without you.

![The world screen, from the design reference](design/screens/world.webp)

> **Version 2: one life inside a living world.** Days with choices, people who remember, wars seen from the table of who decides them, and a book of your life at
> the end. [What is new, and what is not there yet](docs/version-2.md).
>
> You can create a world and a character, go from the planet to any city, watch money and people move for
> decades with the reason for each number, run for an office, win or lose, govern a city, a state or a country, deal with all the others, prepare your own worlds and
> share one with other people.

## What it will be

- **The whole planet, down to the city.** One map goes from the globe to any municipality, each with its own mayor, budget and problems.
- **A world that does not wait for you.** Left alone for 30 years, it writes a history that is its own, coherent and unpredictable.
- **Everything has a cause.** Any number opens to show what it is made of, and any event answers "why did this happen?".
- **Every person has a face.** Characters are born, study, betray, age and die, and your heirs can continue your story.
- **Real institutions, fictional people.** Laws, courts, parliaments, elections and organizations work by their rules.
- **Yours, offline.** The solo game needs no internet, and nothing leaves your computer without your consent.

| | |
|---|---|
| ![Cabinet](design/screens/cabinet.webp) | ![Election night](design/screens/election-night.webp) |
| The cabinet and the governing base | Election night, city by city |
| ![City up close](design/screens/city.webp) | ![Dossier](design/screens/dossier.webp) |
| A city up close | Who a politician is, and what they want |

These are from the design reference. All of them are in the [screen index](docs/screens.md).

## What works today

| | |
|---|---|
| ![Observer mode](docs/images/observer.jpg) | ![Brazil](docs/images/country.jpg) |
| Observer mode: the world alone | A country, with the origin of each number |
| ![A city](docs/images/city.jpg) | ![A character](docs/images/character.jpg) |
| Campos dos Goytacazes, one of 100,904 municipalities | Who you are before politics |
| ![News](docs/images/news.jpg) | ![A person](docs/images/person.jpg) |
| News, with the reason for each story | Everybody has a face, ideas and relations |
| ![Economy](docs/images/economy.jpg) | ![Society](docs/images/society.jpg) |
| The economy of a country, live | How people live in each state, and what each group thinks |
| ![Indicator](docs/images/indicator.jpg) | ![Companies](docs/images/companies.jpg) |
| Any number opens to say what it is made of and why it changed | Sectors, companies and who owns them |
| ![Cabinet](docs/images/cabinet.jpg) | ![A vote](docs/images/vote.jpg) |
| Ministers, the base of the government and who to convince | A law in the parliament, with the reason of each vote |
| ![Scenarios](docs/images/scenarios.jpg) | ![A shared world](docs/images/shared.jpg) |
| Your own world, lived for thirty years before anybody plays | One world for several people |

These are pictures of the game. The [player guide](docs/player-guide.md) says how to use it.

The same world runs from the command line: 250 countries and territories, 100,904 municipalities and 237,904 places live thirty years in about a minute, always the
same for the same seed:

```bash
cargo run --release -p sp-cli -- inspect "Brazil/Rio de Janeiro/Campos dos Goytacazes"
```

The [engine guide](docs/engine-guide.md) has the other commands, and [real data](docs/data.md) says where every number comes from.

Get the installers in the [releases](https://github.com/LuisPeixoto/SuperPolitical/releases). They are not signed yet, so Windows and macOS warn
before opening them; [platforms](docs/platforms.md#installing-an-unsigned-version) says how to go on. To run from the code, see
[CONTRIBUTING.md](CONTRIBUTING.md#setup).

## Roadmap

Twelve phases, each one a release that works on the three systems.

| Phase | What you get |
|---|---|
| ✅ [1. Design system](docs/phases/01-design-system.md) | The visual language as code, in an app that opens on the three systems |
| ✅ [2. World engine](docs/phases/02-world-engine.md) | The world runs 30 years alone, always the same for the same seed |
| ✅ [3. Living map and observer](docs/phases/03-living-map.md) | Look at it: from the planet to the city, with news and history |
| ✅ [4. Economy and society](docs/phases/04-economy-society.md) | Money and people behave, and you can see why |
| ✅ [5. Government and laws](docs/phases/05-government-laws.md) | Govern a city, a state or the country |
| ✅ [6. Parties and elections](docs/phases/06-parties-elections.md) | **First playable version:** from councillor to president |
| ✅ [7. Geopolitics and defence](docs/phases/07-geopolitics-defense.md) | Treaties, organizations, conflicts and peace |
| ✅ [8. People, families and careers](docs/phases/08-people-careers.md) | Memory, betrayal, heirs and a life outside politics |
| ✅ [9. Justice, media and intelligence](docs/phases/09-justice-media-intelligence.md) | Scandals that are born, found and judged |
| ✅ [10. Markets, science, climate and advisors](docs/phases/10-markets-science-climate.md) | Markets, technology, disasters and forecasts |
| ✅ [11. Immersion](docs/phases/11-immersion.md) | Map views, culture, motion and sound |
| ✅ [12. Expansion](docs/phases/12-expansion.md) | Scenarios, historical starts and a shared world |

## Documentation

| Guide | What it answers |
|---|---|
| [Player guide](docs/player-guide.md) | How to play what exists today |
| [Roadmap](docs/roadmap.md) | What comes when, and why in this order |
| [Screens](docs/screens.md) | Every screen, with the phases that build it |
| [Requirements](docs/requirements.md) | What the game must do, with IDs, phases and screens |
| [Content lists](docs/content-lists.md) | Offices, laws, indicators, layers and everything else it must cover |
| [Design system contract](docs/design-system.md) | How the interface looks and the rules to follow |
| [Design reference](design/README.md) | Screens, tokens, icons, portraits and maps |
| [Architecture](docs/architecture.md) | How the engine and the app fit together |
| [Engine guide](docs/engine-guide.md) | How to live thirty years from the command line, and the rules for changing the engine |
| [Economy guide](docs/economy-guide.md) | How money and people behave, and how one thing leads to another |
| [Government guide](docs/government-guide.md) | Who decides, what a law changes and what stands in the way |
| [Elections guide](docs/elections-guide.md) | Why somebody votes, how votes become seats and how a career goes |
| [Geopolitics guide](docs/geopolitics-guide.md) | How countries trust, argue, sign, fight and make peace |
| [People guide](docs/people-guide.md) | What people remember, families, work, the end of a life and the free world |
| [Institutions guide](docs/institutions-guide.md) | Courts, cases, press, the social network, groups and intelligence |
| [Markets, science and climate guide](docs/markets-climate-guide.md) | Prices, companies, technologies, nature, diseases, forecasts and advisers |
| [Immersion guide](docs/immersion-guide.md) | Views of the map, use of the land, life outside politics and music |
| [Scenarios guide](docs/scenarios-guide.md) | Days of the past, the editor and its file |
| [Hosting guide](docs/hosting-guide.md) | A world for several people, and its [security review](docs/security-review.md) |
| [Real data](docs/data.md) | Where the world comes from, with licences, estimates and known gaps |
| [Windows, macOS and Linux](docs/platforms.md) | What is supported and how it is checked |
| [Engineering guidelines](docs/engineering-guidelines.md) | The rules every change follows |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Ideas are welcome in the discussions, and security reports go through
[SECURITY.md](SECURITY.md).

## Licence

The licence of the project has not been chosen yet. Until it is, the code and the drawings are published for reading, with all rights
reserved. The font and the map data keep their own licences, listed in the [design reference](design/README.md#sources-and-licences).
