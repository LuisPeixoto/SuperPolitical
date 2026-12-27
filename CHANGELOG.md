# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org).

## [Unreleased]

### Fixed

- *Season*, *Scandal*, *The book of your life* and *The party from inside* say that they are loading, and not that there is nothing, until the answer comes.

## [2.0.0] - 2026-12-27

One life inside a living world. The [page of the version](docs/version-2.md) says what is there and what is not.

### Added

- **Days to live.** Morning, afternoon and evening, more than 180 scenes with choices, and people who remember what you did.
- **Eight ways to live**: politics, soldier, judge, journalist, business, faith, union and diplomacy, each with its day, its weapon and its danger. Three starts in
  the middle of something, and three levels of difficulty.
- **Goals with more than one way**, doors to knock on, plots, promises that are due, lines that cannot be crossed back.
- **From the field to the table**: bread, meat, fuel and medicine, with who earns in each link, shortages, and a State that may not deliver what the law says.
- **Scandals, speeches and a body** that gets tired. The higher the office, the fewer people tell you the truth.
- **Constitutions article by article**, coups that take months, dictatorship, crowns with heirs and regions that want to leave.
- **The war room**: a reason said or hidden, generals with a temper, supplies, papers from the front that may lie, cards for bread at home, allies that leave, and what
  stays for decades. Countries with nuclear weapons have a ladder and, some night, a light on a screen.
- **The planet**: rare events that always give a sign before, projects of decades, summits in rounds, secret operations and the order of the world.
- **Countries that are different games**: eleven have pages of their own, and the others one of how they live.
- **The book of your life**, with the front page as a picture, and any day lived again another way.
- **Workshop**: the challenge of the week, scenes written by anybody, and a shelf in each shared world with likes and reports.
- **Friends**: roles, notes that only two people can read, and rooms that go one week for each day.
- Three ways to read the screen, game controllers, sounds of the street, the plenary and the barracks, and achievements.

### Changed

- The rules for numbers and dates of a language are loaded once, so a screen with many of them is written sooner.
- Games of 1.0.0 open in this version and begin a life on the next day. A game of this version does not open in 1.0.0.

### Fixed

- The frame of the screens asked for everything again at every beat of the clock. It asks once for each day now.

## [1.0.0] - 2026-12-27

Phases 4 to 12, released together. The world has an economy, governments, elections, wars, families, courts, markets and a climate, and somebody can
prepare a world of their own or share one with others.

### Corrected in the last full check

- A small country that lives from what passes through it no longer sells four times what it makes, which broke its accounts after decades.
- A crisis that goes from the economy to the streets, to the parliament and back is told with its causes again.
- Games of 0.3.0 open again. A past day no longer shows what came after it.
- Screens wait for the answer of the engine before saying that there is nothing to show.
- The colours of a map by city take a tenth of the work, which a computer with few cores feels in every screen.

### Economy and society (phase 4)

Money and people behave, and any number opens to say why.

#### Added

- Accounts that close every month: families, companies, banks, governments and the world pay each other, and nothing comes from nowhere.
- Prices, interest, credit, exchange rates and 154 currencies, with central banks that have a target and a banker with a name.
- Budgets with taxes, areas, transfers, debt and a rating. Parliaments sometimes refuse them.
- The largest companies of each country, with an owner. They grow, merge and close.
- Trade of five groups of products between every pair of countries.
- Services, violence, mood of eight groups, disease, protests, strikes and migration in every town, and mayors that choose where money goes.
- Ten screens: economy, budget, central bank, foreign trade, companies, society, health and education, public safety, migration, and any indicator up
  close with its parts, its history, its source and its causes.
- Seven numbers of your country always at the top, new kinds of news, and time that stops at a crisis.
- The [economy guide](docs/economy-guide.md), and a hundred worlds that live thirty years every night to look for impossible values.

#### Changed

- Panels show the numbers of today, and the city shows its people, what it lives from and what reaches its houses.
- Whoever governs well is chosen again more often, and a government without support can fall.
- Games of 0.3.0 open, get an economy on the day they stopped, and keep their old file beside them.
- Thirty years take about 360 MB on disk. A day takes about 5 ms.
- The world after thirty years is another one.

### Government and laws (phase 5)

Power exists, and has limits.

#### Added

- 54 laws in 12 areas, 11 types, 6 offices, 16 ministries, 16 kinds of works and 9 crises, all in data files.
- Fictional parties and parliaments with the size and the majorities of the real ones. Each vote says why.
- Cabinets that weigh skill against votes, parties that enter and leave the government, vetoes and overrides.
- Works through nine stages, late, more expensive or stopped, on the map.
- Crises that wait for a decision, and levels of government that negotiate.
- An office from the first day, if you want one: council, city hall, state, parliament or country.
- Twelve screens: cabinet, ministries, laws, vote, works, crisis room, state, city hall, city council, parties, my decisions and the summary of
  the month; budget and public safety now answer to who governs.
- The [government guide](docs/government-guide.md).

#### Changed

- What the player decides is kept in the game and done again when the game goes back to a past day.
- The tests of the screens use the small Chromium of Playwright on a computer, and Chrome in the pipeline.

### Parties and elections (phase 6)

You can win an office, and lose it. This is the first version somebody can play from a city council to the head of a country.

#### Added

- Votes counted by crowd, region and town, with the reasons of each one, and the electoral rules of 78 countries in a data file.
- Seats by D'Hondt, Sainte-Laguë, quotas, districts, mixed houses, thresholds, two rounds and electoral colleges, checked against two real votes.
- Campaigns with team, running mate, tone, promises, agenda, money with limits, debates and polls with margin and side.
- A career with reputation by place and by group, seven offices, parties to join, lead or found, and movements to support, lead or create.
- Press conferences, government transition, defeat with ways to go on, and a recount of close votes.
- Six reports, with comparison, world ranking, links between numbers, governments and trends.
- Eleven screens, and a way to begin a game governing a country.
- The [elections guide](docs/elections-guide.md).

#### Changed

- The head of every country is chosen among candidates of its parties, and parliaments get the seats of a counted vote.
- An office ends with its term when nobody runs again.
- Owners pay back what banks would not lend, and banks pay only for the money they lend, so no debt grows for ever.

### Geopolitics and defence (phase 7)

Other countries have interests, and use them with you, against you or without you.

#### Added

- Trust and tension between every two countries, with embassies, visits, ambassadors, aid, loans, sanctions, embargoes, expulsions and breaks.
- Treaties of five kinds with 18 clauses, and a table where each side has what it will not give.
- Ten organizations with their real voting rules: UN, NATO, EU, Mercosur, BRICS, WTO, IMF, World Bank, OAS and African Union. Countries enter and leave.
- Army, navy and air force with people, reserve, readiness, bases, programmes, service and a budget.
- Disputes that build up with their causes, conflicts of twelve types, orders by region, truces, peace, reconstruction and peace missions.
- Coups that stop the votes, regions that change hands or say they are countries, and who recognizes them.
- Energy from eight sources with the risk of a shortage, thirteen resources that end, and choices about fuel, the sun and carbon.
- Migration policy, and refugees that move the numbers of who they leave and of who receives them.
- Seven layers on the map, five reports, fourteen indicators and seven screens.
- The [geopolitics guide](docs/geopolitics-guide.md).

#### Changed

- Defence spends what was published for each country, and follows the tension around it.
- Trade between two countries follows treaties, sanctions and wars.
- The votes of cities and regions are not told any more as the cause of what a country does.

### People, families and careers (phase 8)

People remember, and lives end and go on.

#### Added

- Memory: who did what, how much it weighed and the event it came from. It explains loyalty, bonds and refusals.
- Ministers who disagree in public, leak and leave.
- Families with partners, children and parents. Children look like them, take the name, and some enter politics. Families that gather weight.
- Dossiers with facts that are doubtful, probable or confirmed, and talking, dealing, investigating and following.
- Work in 15 professions with four levels: openings, invitations, interview, pay, raise, promotion, dismissal, public exams, courses and a company of your own.
- The end of a life, with a verdict from the numbers of the country, and going on as a child, a partner, an ally or an observer.
- A free world with ten tools, two years foreseen, and undo.
- Two screens, Legacy and Free world, and new parts in Government, Person, Profile and Work and career.
- The [people guide](docs/people-guide.md).

#### Changed

- A player who retires or dies stays in the world as anybody else.
- *Your résumé* shows jobs and offices together.

### Justice, media and intelligence (phase 9)

Secrets exist, and come out.

#### Added

- Twelve forms of corruption, as abstract acts with a trail, and six watchers that look at everybody in the same way.
- Cases with evidence, charge, trial and appeal; fines, prison, years without running, and doors that close abroad.
- Inquiries of parliaments and votes that end a government.
- A highest court with judges, precedents and vacancies, and laws that can be challenged.
- Outlets with an owner, ideas and credibility, the same fact told by three of them, and journalists who dig.
- A social network with strangers who react alone, your posts and live videos, trends, rumours and checks.
- Ten kinds of group that push bills, ask for meetings and offer something.
- 28 bodies linked to ministries, with a head, a term and autonomy.
- Intelligence reports that can be wrong, operations abroad, spies that are found and attacks on systems.
- Recounts between other candidates, and an investigation of fraud when you lose.
- Five screens, and new parts in Fall from office, Ministries and Count.
- The [institutions guide](docs/institutions-guide.md).

#### Changed

- Courts strike down rules by who the judges are and what they said before.
- A recount that changes the winner gives the office.
- People also remember what a government did on the same day.

### Markets, science, climate and advisers (phase 10)

The fast and the slow forces arrive, with tools to see ahead.

#### Added

- Daily prices of shares, bonds, funds, property, goods and coins in every country, and falls that make the news.
- A portfolio, a blind trust for who governs, and a company of your own with prices, pay, branches, partners and debt.
- Eighteen technologies that appear, spread, make sectors produce more and take jobs. Research, grants, technical schools and brain drain.
- A climate that warms with emissions, forests that are cleared, seven kinds of disaster by regional risk, five rules and a carbon market.
- Diseases that travel between regions, with five answers; health plans, medicines and research.
- Forecasts that live copies of the game with other luck, with and without the idea.
- Advisers who answer with numbers that can be checked, and are judged six months later.
- An optional writer in the same computer, off by default, whose text is thrown away if it has a number of its own.
- Two ways to start: with a company, and as a diplomat.
- Six screens, and new parts in Central bank, Health and education, Work and career, New game and Settings.
- The [markets, science and climate guide](docs/markets-climate-guide.md).

#### Changed

- Towns take turns to count births and deaths, and a day of the world costs about 40% less.

### Immersion (phase 11)

The world has light, sound and a life outside politics.

#### Added

- Four views of the map: political, geographic, topographic with real heights, and the Earth at night with the cities of the game.
- What each municipality lives from: rural areas, cities, industrial, economic and military zones, on the map of a country and of a city.
- Districts and villages told apart, with their height.
- Tourism, sport with a world cup, culture, faith, rents, shops, phones and traffic, each one with an effect on something else.
- The screen *Culture, sport and tourism*.
- The original soundtrack: ten tracks tied to the screens, with one switch.
- Maps that fly from one scale to the next, news that slides in and chambers that fill.
- The [immersion guide](docs/immersion-guide.md).

#### Changed

- The data package has format 6, with the height of each place and which ones are a part of another.

### Expansion (phase 12)

The world is given to the players.

#### Added

- Games that begin in 1945, 1964, 1989 and 2008.
- A scenario editor: production, regimes, wars, borders, blocs, people, parties and goals, with checks on the real world and a test of thirty years.
- Scenarios as a small text that anybody can send and receive.
- Goals that the game follows month by month.
- A world for several people, from the game or from a server that never stops: talk, treaties between them, votes on the pace, and tools for who hosts.
- `superpolitical-server`, for macOS, Windows and Linux.
- Reports in PDF, from the window of the system that prints.
- The [scenarios guide](docs/scenarios-guide.md), the [hosting guide](docs/hosting-guide.md) and the [security review](docs/security-review.md).

#### Changed

- A game can begin from 1945 on.

## [0.3.0] - 2026-12-25

The living map: the world of 0.2.0 is on screen, and you can live in it. There is no office to win yet.

### Added

- One map from the planet to each municipality, with regions, borders, relief, names by importance and six layers.
- Observer mode, up to 200 days per second, with what is happening, the health of the world and its series.
- A career: a character with name, face, trade, education, beliefs, strengths and goals, born in any city of the world.
- A face for everyone, drawn from numbers, that grows old.
- Panels of country, region and city with who governs, numbers with their origin, elections and history.
- News from templates, each with the chain of causes that led to it.
- The history of the world on any past day, and new games that start from one.
- Search of countries, regions, cities and people. Pause, speeds, and time that stops at what matters to you.
- Saved games with automatic saves, copies and verification.
- The [player guide](docs/player-guide.md).

### Changed

- The elections of the 40 countries with most people were checked against their laws and electoral authorities. Twelve of them had the default rule
  until now. Nigeria, Ethiopia, Japan, Spain and others vote on their real days.
- `inspect` shows when a country votes, for which office, and where that was read.
- A rule in which the winner would wait almost a year to take office is refused when the data is built.
- The world after thirty years is another one, and games created with 0.2.0 do not open in this version.

## [0.2.0] - 2026-12-25

The world engine: the whole planet lives day by day, alone, from the command line. The app is the one of 0.1.0, because the map comes next.

### Added

- The real world in one file: 250 countries and territories, 3,826 regions, 100,904 municipalities and 237,904 places. Every value says its
  source, year, method and confidence, and the parts always add up to the whole.
- The 5,571 municipalities of Brazil with the population, area and production published by IBGE.
- Everybody in 60 groups in each municipality, who are born, grow older, work and die, and people with a name in every office.
- Elections, terms and fiscal years on the calendar of each country, and a permanent record where every event has a cause.
- The same seed gives the same world on Windows, macOS and Linux, checked over thirty years at every push. A day takes about 4 ms.
- Games in one file that survive being killed while saving, and that can show any day they have lived.
- `superpolitical-cli`, to create worlds, live years, explain places, check games and measure speed.
- Every place of the world drawn in the webview of the three systems, to choose how the map will be made.

## [0.1.0] - 2026-12-25

The design system: the visual language of the game, in an app that opens on Windows, macOS and Linux. There is nothing to play yet.

### Added

- An app for the three systems that works without internet and keeps its settings in one small file.
- The kit: 50 components and 12 charts, from buttons to the half circle of parliament, all taken from the design reference.
- A gallery that shows every part in every state, and six screens of the reference rebuilt with the kit.
- Settings for language (Portuguese and English), text size from 90% to 130%, reduced motion and three palettes, one of them for red-green
  colour blindness and one with high contrast.
- Checks at every push: values outside the tokens, text cut or outside the window, access rules, keyboard paths and likeness to the reference.
  The built app also measures its own screens inside the webview of each system.
- The design reference (70 screens, tokens, icons, portraits and maps), the requirements, and the roadmap in twelve phases.
