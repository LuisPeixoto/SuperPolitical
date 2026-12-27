# Requirements

## Vision

Superpolitical is a living-world simulator for the desktop, built with Rust and Tauri. The player is a person inside that world: they can
start as a councillor in a small city and reach the presidency, or go on as a business person, a diplomat or a party leader. Countries,
cities, companies and characters decide on their own, with or without them.

**The measure of success:** left alone for 30 simulated years, the world produces a history that is its own, coherent and unpredictable.

- **Its own:** two different seeds give different elections, crises and leaders.
- **Coherent:** no indicator leaves a plausible range without a recorded cause, and the accounts always close.
- **Unpredictable:** nothing depends on a script with a fixed date.
- **Traceable:** every relevant event answers "why did this happen?" with its chain of causes.

## Principles

They settle conflicts between requirements, in this order:

1. **Simulation before interface.** A system gets a screen only when it works without a player.
2. **Cause before event.** Crises arise from the state of the world. Chance only shapes probabilities, as in natural disasters.
3. **Full coverage, variable detail.** Every city exists and is simulated. The level of detail changes with relevance and available data.
4. **Rules calculate, generative AI talks.** Language models write dialogue and reports, and never change numbers of the world.

Out of scope in any phase: simulating every inhabitant of the planet one by one, predicting the real world, and using generative AI to
calculate the economy or the population.

## The world model

| Level | What it represents | How it is simulated | Where |
|---|---|---|---|
| Aggregate | Countries and states | Statistical and accounting models | The whole world, always |
| Groups | Population and companies of each municipality | Cohorts by age, income, education and occupation; companies by sector and size | Every municipality, always |
| Individuals | Relevant characters and companies | Agents with goals, memory and relationships | Whoever has office, power, fame or a link with the player |

The basic step is one day. Decisions, events, news, conflicts and currency are daily; opinion, polls and campaigns weekly; jobs, prices,
revenue, credit, crime and migration monthly; GDP, investment and rating quarterly; budget, demographics, education and climate yearly.

Each agent receives information (which can be incomplete, late or false), lists the actions its office, the law and its resources allow,
scores them by goals, ideology, personality and relationships, chooses with controlled variation, and records the decision and its reasons.

## Requirements by area

Every requirement has a stable ID and one phase, the one in which it is delivered. The IDs keep the prefixes of the original document in
Portuguese (LEI for laws, MID for media, and so on).

<!-- plan:start -->
## World and time

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| MUN-01 | The world advances without any action from the player | [3](phases/03-living-map.md) | [Observer mode](../design/screens/observer.webp), [World](../design/screens/world.webp) |
| MUN-02 | The player pauses, picks the speed and advances by day, week, month or year | [3](phases/03-living-map.md) | [World](../design/screens/world.webp) |
| MUN-03 | Fast-forward stops at the events the player marked as important | [3](phases/03-living-map.md) | [Settings](../design/screens/settings.webp) |
| MUN-04 | Crises, bankruptcies, protests, falls of government and discoveries arise from the state of the world | [4](phases/04-economy-society.md) | [World history](../design/screens/world-history.webp) |
| MUN-05 | Natural disasters follow the risk of each region and cause economic and social damage | [10](phases/10-markets-science-climate.md) | [Crisis room](../design/screens/crisis-room.webp), [Environment](../design/screens/environment.webp) |
| MUN-06 | Borders, regimes and blocs can change during a game | [7](phases/07-geopolitics-defense.md) | [World history](../design/screens/world-history.webp) |
| MUN-07 | Technologies appear, spread between countries and change the productivity of sectors | [10](phases/10-markets-science-climate.md) | [Science and technology](../design/screens/science-technology.webp) |

## Characters and career

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| PER-01 | The player creates a character with name, looks, nationality, profession, education, ideology and goals | [3](phases/03-living-map.md) | [Create character](../design/screens/create-character.webp) |
| PER-02 | Characters have age, personality, ideology, skills, wealth, reputation, relationships and ambitions | [3](phases/03-living-map.md) | [Politician dossier](../design/screens/dossier.webp), [Your character](../design/screens/profile.webp) |
| PER-03 | Characters are born, study, work, age, retire and die | [3](phases/03-living-map.md) | [Your character](../design/screens/profile.webp) |
| PER-04 | Every relevant character has a biography generated from what they lived in the game | [8](phases/08-people-careers.md) | [Politician dossier](../design/screens/dossier.webp) |
| PER-05 | Families, heirs and successors exist and can form influential groups | [8](phases/08-people-careers.md) | [Your character](../design/screens/profile.webp) |
| PER-06 | The 13 offices of the original idea are playable, four of them in V1, in no mandatory order: each country's eligibility rule applies | [6](phases/06-parties-elections.md) | [City council](../design/screens/city-council.webp), [Work and career](../design/screens/career.webp) |
| PER-07 | Reputation and recognition vary by territory and by social group | [6](phases/06-parties-elections.md) | [Your character](../design/screens/profile.webp) |
| PER-08 | The job market has openings, résumé, interview, salary, promotion, dismissal and public service exams | [8](phases/08-people-careers.md) | [Work and career](../design/screens/career.webp) |
| PER-09 | The player can lose the election or the office and keep playing | [6](phases/06-parties-elections.md) | [Fall from office](../design/screens/fall-from-office.webp) |
| PER-10 | When the character dies or retires, the player can go on as an heir, an ally or an observer | [8](phases/08-people-careers.md) | [Legacy](../design/screens/legacy.webp) |
| PER-11 | The player takes part in social movements and political organizations before or outside an office | [6](phases/06-parties-elections.md) | [Movements and causes](../design/screens/movements.webp) |
| PER-12 | Characters change profession, specialize and build a professional reputation | [8](phases/08-people-careers.md) | [Work and career](../design/screens/career.webp) |

## Parties, campaigns and elections

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| ELE-01 | Parties have an acronym, symbol, ideology, leadership, members, funds, seats, alliances and history | [5](phases/05-government-laws.md) | [Parties](../design/screens/parties.webp) |
| ELE-02 | The player joins or changes party, runs for its leadership or founds one, as local law allows | [6](phases/06-parties-elections.md) | [Parties](../design/screens/parties.webp), [Found a party](../design/screens/found-party.webp) |
| ELE-03 | Ideology influences characters' choices but does not decide them alone | [5](phases/05-government-laws.md) | [Parties](../design/screens/parties.webp) |
| ELE-04 | The vote results from each group's interests, income, region, education, history and perception | [6](phases/06-parties-elections.md) | [Electorate](../design/screens/electorate.webp) |
| ELE-05 | Polls are samples of the simulated electorate, with a margin of error and a possible pollster bias | [6](phases/06-parties-elections.md) | [Electorate](../design/screens/electorate.webp) |
| ELE-06 | A campaign includes a team, a running mate, a platform, a schedule of visits, advertising, debates and interviews | [6](phases/06-parties-elections.md) | [Campaign](../design/screens/campaign.webp), [Debate](../design/screens/debate.webp), [Press conference](../design/screens/press-conference.webp) |
| ELE-07 | Campaign finance records donors, legal limits and accounts | [6](phases/06-parties-elections.md) | [Campaign](../design/screens/campaign.webp) |
| ELE-08 | The electoral engine supports majority and proportional systems, two rounds, quotas, coalitions and federations | [6](phases/06-parties-elections.md) | [Election night](../design/screens/election-night.webp) |
| ELE-09 | The count advances by municipality, with abstentions, blank and null votes | [6](phases/06-parties-elections.md) | [Election night](../design/screens/election-night.webp) |
| ELE-10 | Results can be contested, recounted or investigated for fraud | [9](phases/09-justice-media-intelligence.md) | [Election night](../design/screens/election-night.webp) |
| ELE-11 | There is a transition between the outgoing and the incoming government | [6](phases/06-parties-elections.md) | [Government transition](../design/screens/transition.webp) |
| ELE-12 | A campaign has a visual identity, a slogan and a digital strategy, with a different effect on each audience | [6](phases/06-parties-elections.md) | [Campaign](../design/screens/campaign.webp) |

## Government

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| GOV-01 | Each office only offers the actions its legal powers allow | [5](phases/05-government-laws.md) | [Crisis room](../design/screens/crisis-room.webp), [State government](../design/screens/state-government.webp), [City hall](../design/screens/city-hall.webp), [City council](../design/screens/city-council.webp) |
| GOV-02 | The head of the executive appoints, dismisses and shares responsibilities among ministers or secretaries | [5](phases/05-government-laws.md) | [Cabinet](../design/screens/cabinet.webp) |
| GOV-03 | Appointments balance technical skill and political support, with an effect on how the body performs | [5](phases/05-government-laws.md) | [Cabinet](../design/screens/cabinet.webp) |
| GOV-04 | Public bodies have their own budget, staff, goals and performance | [5](phases/05-government-laws.md) | [Ministries](../design/screens/ministry.webp) |
| GOV-05 | Ministries can be created, merged or closed when the law allows | [5](phases/05-government-laws.md) | [Ministries](../design/screens/ministry.webp) |
| GOV-06 | The parliamentary base is negotiated with offices, amendments, projects and affinity | [5](phases/05-government-laws.md) | [Cabinet](../design/screens/cabinet.webp) |
| GOV-07 | Governors, mayors and the national government negotiate, cooperate or clash | [5](phases/05-government-laws.md) | [State government](../design/screens/state-government.webp), [City hall](../design/screens/city-hall.webp) |
| GOV-08 | Ministers and allies can disagree, leak information, break away or resign | [8](phases/08-people-careers.md) | [Cabinet](../design/screens/cabinet.webp) |
| GOV-09 | State companies, autarchies and regulators work as institutions of their own | [9](phases/09-justice-media-intelligence.md) | [Ministries](../design/screens/ministry.webp) |
| GOV-10 | The opposition oversees, obstructs votes, negotiates and can cause institutional crises | [5](phases/05-government-laws.md) | [Floor vote](../design/screens/floor-vote.webp) |

## Laws, justice and corruption

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| LEI-01 | A law is a set of parameters and rules that changes systems of the simulation | [5](phases/05-government-laws.md) | [Laws](../design/screens/laws.webp) |
| LEI-02 | Types include constitution, amendment, ordinary law, complementary law, decree, provisional measure, regulation, ordinance, resolution and treaty | [5](phases/05-government-laws.md) | [Laws](../design/screens/laws.webp) |
| LEI-03 | The process goes through proposal, analysis, committees, negotiation, vote, sanction or veto, and regulation | [5](phases/05-government-laws.md) | [Floor vote](../design/screens/floor-vote.webp) |
| LEI-04 | The starting catalogue covers the 12 legislative areas of the original idea, with at least three laws in each | [5](phases/05-government-laws.md) | [Laws](../design/screens/laws.webp) |
| LEI-05 | Before the vote, the player sees the cost, who gains, who loses and the degree of uncertainty | [5](phases/05-government-laws.md) | [Laws](../design/screens/laws.webp) |
| LEI-06 | Illegal acts, or acts beyond an office's powers, can be contested and annulled | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |
| LEI-07 | Courts, prosecutors and the investigative police run investigations, cases, appeals and trials | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |
| LEI-08 | Court precedents affect later decisions | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |
| LEI-09 | Corruption includes embezzlement, overbilling, rigged tenders, nepotism, slush funds and buying support | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |
| LEI-10 | Illegal acts leave evidence that the press, audit courts, inquiries and the police can find | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |
| LEI-11 | Consequences include fines, loss of allies, removal, impeachment and prison | [9](phases/09-justice-media-intelligence.md) | [Fall from office](../design/screens/fall-from-office.webp) |
| LEI-12 | Laws can be created, changed, repealed and regulated, and their effects change with them | [5](phases/05-government-laws.md) | [Laws](../design/screens/laws.webp) |
| LEI-13 | Corruption also includes money laundering, influence peddling, favouring companies, conflicts of interest and embezzlement in state companies | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |
| LEI-14 | Scandals can lead to repayment, institutional crisis and international sanctions | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |
| LEI-15 | The electoral, labour and criminal courts, public defenders and prisons have their own roles, and fundamental rights limit the government | [9](phases/09-justice-media-intelligence.md) | [Justice and investigations](../design/screens/justice.webp) |

## Economy and finance

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| ECO-01 | Families, companies, banks, governments and the outside world trade goods, work and money in accounts that close | [4](phases/04-economy-society.md) | [Economy](../design/screens/economy.webp) |
| ECO-02 | Governments have revenue by tax, mandatory and discretionary spending, deficit, debt and interest | [4](phases/04-economy-society.md) | [Budget](../design/screens/budget.webp) |
| ECO-03 | The budget is seen and changed by sector, with a projection of cost and future effect | [4](phases/04-economy-society.md) | [Budget](../design/screens/budget.webp) |
| ECO-04 | The central bank sets rates, reserve requirements and currency intervention according to its target and independence | [4](phases/04-economy-society.md) | [Central bank](../design/screens/central-bank.webp) |
| ECO-05 | Inflation, exchange rate and credit result from the simulation and respond to expectations | [4](phases/04-economy-society.md) | [Central bank](../design/screens/central-bank.webp) |
| ECO-06 | Companies have a sector, owners, staff, revenue, costs, debt, capacity and market share | [4](phases/04-economy-society.md) | [Sectors and companies](../design/screens/companies.webp) |
| ECO-07 | Companies are born, invest, compete, merge and fail | [4](phases/04-economy-society.md) | [Sectors and companies](../design/screens/companies.webp) |
| ECO-08 | International trade moves products by sector between countries | [4](phases/04-economy-society.md) | [Foreign trade](../design/screens/foreign-trade.webp) |
| ECO-09 | Sovereign debt has a rating and a cost linked to the fiscal and political situation | [4](phases/04-economy-society.md) | [Budget](../design/screens/budget.webp) |
| ECO-10 | The banking system has deposits, credit, defaults and the risk of a crisis | [10](phases/10-markets-science-climate.md) | [Central bank](../design/screens/central-bank.webp) |
| ECO-11 | The financial market includes shares, bonds, funds, real estate, commodities and cryptocurrencies | [10](phases/10-markets-science-climate.md) | [Stock market](../design/screens/stock-market.webp) |
| ECO-12 | The player buys assets, opens companies and builds wealth | [10](phases/10-markets-science-climate.md) | [My company](../design/screens/my-company.webp), [Stock market](../design/screens/stock-market.webp) |
| ECO-13 | The 19 economic indicators of the original idea are calculated, never made up | [4](phases/04-economy-society.md) | [Economy](../design/screens/economy.webp) |
| ECO-14 | Governments issue bonds, keep reserves and transfer money between union, states and municipalities | [4](phases/04-economy-society.md) | [Budget](../design/screens/budget.webp) |

## Society and public services

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| SOC-01 | The population of each municipality is divided into groups with income, work, housing and access to services | [4](phases/04-economy-society.md) | [City up close](../design/screens/city.webp) |
| SOC-02 | Births, deaths, ageing and life expectancy change with local conditions | [4](phases/04-economy-society.md) | [Society](../design/screens/society.webp) |
| SOC-03 | People migrate within and between countries for pay, safety, quality of life and stability | [4](phases/04-economy-society.md) | [Migration](../design/screens/migration.webp) |
| SOC-04 | Each social group reacts differently to the same decision | [4](phases/04-economy-society.md) | [Society](../design/screens/society.webp) |
| SOC-05 | Discontent can become a protest, a strike, a social movement or radicalization | [6](phases/06-parties-elections.md) | [Society](../design/screens/society.webp), [Movements and causes](../design/screens/movements.webp) |
| SOC-06 | Health has beds, professionals, queues, vaccination and diseases | [4](phases/04-economy-society.md) | [Health and education](../design/screens/health-education.webp) |
| SOC-07 | Epidemics spread over the territory and demand a response from the government | [10](phases/10-markets-science-climate.md) | [Health and education](../design/screens/health-education.webp) |
| SOC-08 | Education has places, teachers, dropout and results, with a long-term effect on productivity | [4](phases/04-economy-society.md) | [Health and education](../design/screens/health-education.webp) |
| SOC-09 | Crime depends on social, economic, territorial and institutional factors, not only on income | [4](phases/04-economy-society.md) | [Public safety](../design/screens/public-safety.webp) |
| SOC-10 | Public safety has staff, investigation, intelligence, prisons and prevention | [5](phases/05-government-laws.md) | [Public safety](../design/screens/public-safety.webp) |
| SOC-11 | Migration policy covers borders, refuge, naturalization and attracting professionals | [7](phases/07-geopolitics-defense.md) | [Migration](../design/screens/migration.webp) |
| SOC-12 | Trust in institutions, polarization and turnout vary by group and territory | [6](phases/06-parties-elections.md) | [Society](../design/screens/society.webp) |
| SOC-13 | The 15 social indicators of the original idea are calculated for each municipality, from development to sanitation | [4](phases/04-economy-society.md) | [Society](../design/screens/society.webp) |
| SOC-14 | Public and private health coexist, with health plans, medicines and research | [10](phases/10-markets-science-climate.md) | [Health and education](../design/screens/health-education.webp) |
| SOC-15 | Technical schools, universities, grants and research train professionals and create innovation | [10](phases/10-markets-science-climate.md) | [Science and technology](../design/screens/science-technology.webp) |
| SOC-16 | Rural exodus, urban growth, brain drain and refugee crises affect origin and destination | [7](phases/07-geopolitics-defense.md) | [Migration](../design/screens/migration.webp) |

## Infrastructure, energy and environment

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| INF-01 | Public works go through study, licence, budget, tender, construction, inspection and delivery | [5](phases/05-government-laws.md) | [Public works](../design/screens/public-works.webp) |
| INF-02 | Works can be late, cost more, stop and need maintenance | [5](phases/05-government-laws.md) | [Public works](../design/screens/public-works.webp) |
| INF-03 | The map shows the progress of every relevant work | [5](phases/05-government-laws.md) | [Public works](../design/screens/public-works.webp) |
| INF-04 | Transport, sanitation, energy and internet affect productivity and quality of life | [4](phases/04-economy-society.md) | [City up close](../design/screens/city.webp) |
| INF-05 | Natural resources have a location, reserves, an extraction cost and a price | [7](phases/07-geopolitics-defense.md) | [Energy and resources](../design/screens/energy-resources.webp) |
| INF-06 | The energy mix combines sources with cost, capacity, emissions and the risk of shortage | [7](phases/07-geopolitics-defense.md) | [Energy and resources](../design/screens/energy-resources.webp) |
| INF-07 | Deforestation, pollution and emissions respond to the economy and to public policy | [10](phases/10-markets-science-climate.md) | [Environment](../design/screens/environment.webp) |
| INF-08 | The climate changes the risk of drought, flood and fire over the decades | [10](phases/10-markets-science-climate.md) | [Environment](../design/screens/environment.webp) |
| INF-09 | Environmental policy includes licensing, preservation, reforestation, waste, a carbon market and energy transition | [10](phases/10-markets-science-climate.md) | [Environment](../design/screens/environment.webp) |

## Geopolitics

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| GEO-01 | Every country has a government, interests, strategic goals and its own foreign policy | [7](phases/07-geopolitics-defense.md) | [World](../design/screens/world.webp) |
| GEO-02 | Bilateral relations keep history, trust, trade dependence and disputes | [7](phases/07-geopolitics-defense.md) | [International relations](../design/screens/relations.webp) |
| GEO-03 | Trade, military, energy and technology treaties have clauses and effects | [7](phases/07-geopolitics-defense.md) | [Foreign trade](../design/screens/foreign-trade.webp), [Negotiation](../design/screens/negotiation.webp) |
| GEO-04 | Countries apply sanctions, embargoes, expulsions and break relations | [7](phases/07-geopolitics-defense.md) | [International relations](../design/screens/relations.webp) |
| GEO-05 | International organizations have members, voting rules, resources and limited power | [7](phases/07-geopolitics-defense.md) | [International organizations](../design/screens/organizations.webp) |
| GEO-06 | Ambassadors, visits, summits, mediation and humanitarian aid are diplomatic actions | [7](phases/07-geopolitics-defense.md) | [International relations](../design/screens/relations.webp), [Negotiation](../design/screens/negotiation.webp) |
| GEO-07 | Territorial disputes and diplomatic recognition can be opened, negotiated and closed | [7](phases/07-geopolitics-defense.md) | [World conflicts](../design/screens/world-conflicts.webp) |
| GEO-08 | Countries ask for help and grant loans, with conditions and an effect on the relationship | [7](phases/07-geopolitics-defense.md) | [International relations](../design/screens/relations.webp) |

## Defence and intelligence

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| DEF-01 | Armed forces have personnel, equipment, readiness, logistics, bases and a budget | [7](phases/07-geopolitics-defense.md) | [Armed forces](../design/screens/armed-forces.webp) |
| DEF-02 | Conflicts arise from accumulated disputes, never from an isolated draw | [7](phases/07-geopolitics-defense.md) | [World conflicts](../design/screens/world-conflicts.webp) |
| DEF-03 | Types include conventional war, civil war, insurgency, coup, blockade and proxy conflict | [7](phases/07-geopolitics-defense.md) | [World conflicts](../design/screens/world-conflicts.webp) |
| DEF-04 | Combat is resolved at the strategic level, by region, without tactical control of units | [7](phases/07-geopolitics-defense.md) | [Conflict](../design/screens/conflict.webp) |
| DEF-05 | Wars calculate deaths, refugees, destruction, cost and political effect | [7](phases/07-geopolitics-defense.md) | [Conflict](../design/screens/conflict.webp) |
| DEF-06 | Ceasefire, peace and reconstruction are negotiated | [7](phases/07-geopolitics-defense.md) | [Conflict](../design/screens/conflict.webp) |
| DEF-07 | Intelligence services produce reports with a degree of confidence, which can be wrong | [9](phases/09-justice-media-intelligence.md) | [Intelligence](../design/screens/intelligence.webp) |
| DEF-08 | Conflicts also include terrorism, separatism, border disputes, trade wars and disputes over resources | [7](phases/07-geopolitics-defense.md) | [World conflicts](../design/screens/world-conflicts.webp) |
| DEF-09 | Peace missions have a mandate, participating countries, a cost and a result | [7](phases/07-geopolitics-defense.md) | [International organizations](../design/screens/organizations.webp), [World conflicts](../design/screens/world-conflicts.webp) |
| DEF-10 | Military service, reservists, mobilization, the defence industry and critical infrastructure affect military capacity | [7](phases/07-geopolitics-defense.md) | [Armed forces](../design/screens/armed-forces.webp) |
| DEF-11 | Espionage abroad has a target, a cost, a chance of success and a diplomatic crisis if found | [9](phases/09-justice-media-intelligence.md) | [Intelligence](../design/screens/intelligence.webp) |
| DEF-12 | Counterintelligence protects information and can detect foreign agents and leaks | [9](phases/09-justice-media-intelligence.md) | [Intelligence](../design/screens/intelligence.webp) |
| DEF-13 | Cyber attacks and defences reach governments, companies and infrastructure, in an abstract form | [9](phases/09-justice-media-intelligence.md) | [Intelligence](../design/screens/intelligence.webp) |

## Media and influence

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| MID-01 | Every news story comes from an event in the simulation | [3](phases/03-living-map.md) | [Press and networks](../design/screens/press.webp) |
| MID-02 | Outlets have an editorial line, audience, credibility and interests | [9](phases/09-justice-media-intelligence.md) | [Press and networks](../design/screens/press.webp) |
| MID-03 | The same fact can be reported differently by different outlets | [9](phases/09-justice-media-intelligence.md) | [Press and networks](../design/screens/press.webp) |
| MID-04 | Journalists investigate and can reveal scandals | [9](phases/09-justice-media-intelligence.md) | [Press and networks](../design/screens/press.webp) |
| MID-05 | The social network allows posting, commenting, sharing, following, replying and going live | [9](phases/09-justice-media-intelligence.md) | [Your social network](../design/screens/social-network.webp) |
| MID-06 | Fictional users react to facts without depending on the player | [9](phases/09-justice-media-intelligence.md) | [Your social network](../design/screens/social-network.webp) |
| MID-07 | Repercussion in networks and press changes opinion, reputation and the political agenda | [9](phases/09-justice-media-intelligence.md) | [Press conference](../design/screens/press-conference.webp) |
| MID-08 | Companies, unions, banks and organizations lobby for their own interests | [9](phases/09-justice-media-intelligence.md) | [Lobby and influence](../design/screens/lobby.webp) |
| MID-09 | The social network has photos, videos, hashtags and trends created by the subjects of the game | [9](phases/09-justice-media-intelligence.md) | [Your social network](../design/screens/social-network.webp) |

## Map

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| MAP-01 | The map is the main screen and goes from the planet to the municipality without changing screen | [3](phases/03-living-map.md) | [World](../design/screens/world.webp) |
| MAP-02 | Clicking a territory opens a panel with government, economy, society and history | [3](phases/03-living-map.md) | [World](../design/screens/world.webp) |
| MAP-03 | Layers can be turned on and off; V1 brings political, economic, demographic, electoral, social and infrastructure | [3](phases/03-living-map.md) | [Country](../design/screens/country.webp) |
| MAP-04 | The military, diplomatic, trade, energy, environmental, safety and logistics layers arrive with their systems | [7](phases/07-geopolitics-defense.md) | [World](../design/screens/world.webp) |
| MAP-05 | Heat maps, flows and change over time use the data of the game | [6](phases/06-parties-elections.md) | [Country](../design/screens/country.webp) |
| MAP-06 | The player switches between political, geographic, topographic and satellite views | [11](phases/11-immersion.md) | [World](../design/screens/world.webp) |
| MAP-07 | The map tells apart rural areas, industrial regions, economic zones and military territories | [11](phases/11-immersion.md) | [City up close](../design/screens/city.webp) |

## Interface

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| INT-01 | A dark, dense and readable interface, with the map taking most of the screen | [3](phases/03-living-map.md) | [World](../design/screens/world.webp) |
| INT-02 | Navigation covers world, government, politics, economy, society, diplomacy, defence, business, news, character, statistics and settings | [5](phases/05-government-laws.md) | [World](../design/screens/world.webp) |
| INT-03 | Date, country, GDP, inflation, unemployment and popularity are always visible | [4](phases/04-economy-society.md) | [World](../design/screens/world.webp) |
| INT-04 | One search finds any city, person, company, party or law | [3](phases/03-living-map.md) | [Search everything](../design/screens/search.webp) |
| INT-05 | Every number shown can open its composition and its change over time | [4](phases/04-economy-society.md) | [Indicator up close](../design/screens/indicator.webp) |
| INT-06 | Each part of the game plays its own music from the original soundtrack, and one switch in Settings turns it off | [11](phases/11-immersion.md) | [Settings](../design/screens/settings.webp) |

## Reports and forecasts

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| REL-01 | There are economic, fiscal, political, electoral, demographic and social reports in V1 | [6](phases/06-parties-elections.md) | [Reports](../design/screens/reports.webp) |
| REL-02 | Military, diplomatic, business, environmental and infrastructure reports arrive with their systems | [7](phases/07-geopolitics-defense.md) | [Reports](../design/screens/reports.webp) |
| REL-03 | The player compares countries, governments, cities and periods | [6](phases/06-parties-elections.md) | [Reports](../design/screens/reports.webp) |
| REL-04 | History can show the state of the world on any date of the game | [3](phases/03-living-map.md) | [World history](../design/screens/world-history.webp), [Saved games](../design/screens/saved-games.webp) |
| REL-05 | Each decision shows the consequences observed after it | [5](phases/05-government-laws.md) | [Monthly summary](../design/screens/monthly-summary.webp), [My decisions](../design/screens/my-decisions.webp) |
| REL-06 | Forecasts run copies of the simulation and show assumptions, scenarios and margin of uncertainty | [10](phases/10-markets-science-climate.md) | [Forecasts](../design/screens/forecasts.webp) |
| REL-07 | The player sees international rankings, correlation between indicators and trends | [6](phases/06-parties-elections.md) | [Reports](../design/screens/reports.webp) |

## Advisors and generated text

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| IA-01 | Advisors answer questions using only data the player's government knows | [10](phases/10-markets-science-climate.md) | [Advisors](../design/screens/advisors.webp) |
| IA-02 | Every number an advisor quotes comes from a query to the game and can be checked | [10](phases/10-markets-science-climate.md) | [Advisors](../design/screens/advisors.webp) |
| IA-03 | The game works fully without generative AI, with template-based texts | [3](phases/03-living-map.md) | [Settings](../design/screens/settings.webp) |
| IA-04 | Text generated by AI never changes the state of the world without going through a valid action | [10](phases/10-markets-science-climate.md) | [Advisors](../design/screens/advisors.webp) |

## Modes and creation

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| MOD-01 | Observer mode, also used to test the simulation | [3](phases/03-living-map.md) | [New game](../design/screens/new-game.webp), [Observer mode](../design/screens/observer.webp) |
| MOD-02 | Career and president modes | [6](phases/06-parties-elections.md) | [New game](../design/screens/new-game.webp) |
| MOD-03 | Sandbox mode | [8](phases/08-people-careers.md) | [Sandbox](../design/screens/sandbox.webp) |
| MOD-04 | Business and diplomat modes | [10](phases/10-markets-science-climate.md) | [New game](../design/screens/new-game.webp), [My company](../design/screens/my-company.webp) |
| MOD-05 | Historical mode, with its own data for each starting date | [12](phases/12-expansion.md) | [New game](../design/screens/new-game.webp) |
| MOD-06 | Scenario editor with countries, characters, parties and starting conditions | [12](phases/12-expansion.md) | [Scenario editor](../design/screens/scenario-editor.webp) |
| MOD-07 | Multiplayer, with each person in a country or office, on a persistent server | [12](phases/12-expansion.md) | [Shared world](../design/screens/shared-world.webp) |

## Extra modules

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| EXT-01 | Complementary modules (tourism, sports, religion, culture, real estate, retail, telecommunications, patents) are accepted only when they change another system | [11](phases/11-immersion.md) | [Culture, sport and tourism](../design/screens/culture-sport-tourism.webp) |

## Simulation model

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| SIM-01 | Promoting a group to an individual, or the reverse, keeps the totals of population, income and votes | [4](phases/04-economy-society.md) | n/a |
| SIM-02 | Detail grows when the player gets close to a territory, but looking at a place does not change its future | [4](phases/04-economy-society.md) | n/a |
| SIM-03 | Every municipality has a mayor or administrator, a budget and decisions of its own, even at the group level | [4](phases/04-economy-society.md) | n/a |
| SIM-04 | The calendar respects the terms, elections, fiscal years and legislatures of each country | [2](phases/02-world-engine.md) | n/a |
| SIM-05 | The time of day shown in the interface is only visual in V1; no rule depends on less than a day | [2](phases/02-world-engine.md) | n/a |
| SIM-06 | The player and the agents use the same actions and follow the same rules | [5](phases/05-government-laws.md) | n/a |
| SIM-07 | No agent uses information it could not know | [8](phases/08-people-careers.md) | n/a |
| SIM-08 | Every event keeps its date, place, people involved, causes and effects in a permanent record | [2](phases/02-world-engine.md) | n/a |
| SIM-09 | Decisions can have immediate, medium and long-term effects, with a defined delay and strength | [4](phases/04-economy-society.md) | n/a |
| SIM-10 | Continuous effects have a limit or diminishing returns, to avoid artificial spirals | [4](phases/04-economy-society.md) | n/a |
| SIM-11 | The same seed with the same actions gives exactly the same game on every supported operating system | [2](phases/02-world-engine.md) | n/a |
| SIM-12 | Money uses integers and double entry: every expense is someone's income | [4](phases/04-economy-society.md) | n/a |
| SIM-13 | The result does not depend on the order in which parallel tasks finish; each system and entity has its own random generator | [2](phases/02-world-engine.md) | n/a |
| SIM-14 | Systems talk through events and shared data, never by calling each other directly | [2](phases/02-world-engine.md) | n/a |

## Coverage and data

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| DAD-01 | The map includes every country, dependent territory, autonomous region, island and area of disputed status | [2](phases/02-world-engine.md) | [Creating the world](../design/screens/creating-world.webp) |
| DAD-02 | The administrative hierarchy has variable depth and uses each country's names: state, province, department, municipality, district | [2](phases/02-world-engine.md) | [Creating the world](../design/screens/creating-world.webp) |
| DAD-03 | Municipality and locality are different things: a municipality has a government and a budget, a locality is an inhabited place inside it | [2](phases/02-world-engine.md) | [City up close](../design/screens/city.webp) |
| DAD-04 | Every municipality has the data of the original idea: population, area, government, GDP, revenue, spending, debt, jobs, income, services, companies and electoral history | [2](phases/02-world-engine.md) | [City up close](../design/screens/city.webp) |
| DAD-05 | When official data is missing, the value is estimated from the level above; the sum of the cities always matches the state and the country | [2](phases/02-world-engine.md) | [Creating the world](../design/screens/creating-world.webp) |
| DAD-06 | Every value keeps its source, period, method and confidence (official, estimated or generated), and the interface shows it | [2](phases/02-world-engine.md) | [Country](../design/screens/country.webp), [Indicator up close](../design/screens/indicator.webp) |
| DAD-07 | The player can go from the planet to any municipality and see its own simulation. Test case: Brazil, Rio de Janeiro, Campos dos Goytacazes | [3](phases/03-living-map.md) | [City up close](../design/screens/city.webp) |
| DAD-08 | Districts and neighbourhoods come in where open data exists | [11](phases/11-immersion.md) | [City up close](../design/screens/city.webp) |
| DAD-09 | One automated process imports, validates and versions the data; no value of the final package is edited by hand | [2](phases/02-world-engine.md) | n/a |

## Non-functional goals

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| NF-01 | Speed: one simulated day in up to 100 ms, about 18 minutes for 30 years | [2](phases/02-world-engine.md) | n/a |
| NF-02 | Fluidity: map at 60 frames per second; the simulation never freezes the interface | [3](phases/03-living-map.md) | n/a |
| NF-03 | Response: a territory panel opens in up to 150 ms | [3](phases/03-living-map.md) | n/a |
| NF-04 | Memory: up to 4 GB in total with the whole world loaded | [2](phases/02-world-engine.md) | n/a |
| NF-05 | Saving: automatic, in the background, with no noticeable pause | [3](phases/03-living-map.md) | [Saved games](../design/screens/saved-games.webp) |
| NF-06 | Size: a 30-year game in up to 500 MB | [4](phases/04-economy-society.md) | n/a |
| NF-07 | Recovery: a crash loses at most one simulated month and never corrupts the game | [2](phases/02-world-engine.md) | [Saved games](../design/screens/saved-games.webp) |
| NF-08 | Repeatability: same result on Windows, macOS and Linux with the same seed | [2](phases/02-world-engine.md) | n/a |
| NF-09 | Realism: a historical run reproduces real trends within ranges set for each indicator | [4](phases/04-economy-society.md) | n/a |
| NF-10 | Stability: 100 seeds of 30 years with no impossible values and no open accounts | [4](phases/04-economy-society.md) | n/a |
| NF-11 | Extension: a new country comes in through data and rules, without changing the engine | [7](phases/07-geopolitics-defense.md) | n/a |
| NF-12 | Compatibility: old saves open in new versions of the same series | [4](phases/04-economy-society.md) | [Saved games](../design/screens/saved-games.webp) |
| NF-13 | Accessibility: keyboard, text scale and palettes safe for colour blindness | [1](phases/01-design-system.md) | [Settings](../design/screens/settings.webp) |
| NF-14 | Languages: Portuguese in V1, with texts ready for translation | [1](phases/01-design-system.md) | [Settings](../design/screens/settings.webp) |
| NF-15 | Offline: the solo game works fully without internet | [1](phases/01-design-system.md) | n/a |
| NF-16 | Privacy: no data leaves the computer without consent | [1](phases/01-design-system.md) | [Settings](../design/screens/settings.webp) |

## Architecture decisions

| ID | Requirement | Phase | Screens |
|---|---|---|---|
| ARQ-01 | A Cargo workspace with one package per domain: time and events, geography, economy, society, politics, diplomacy, agents, persistence | [2](phases/02-world-engine.md) | n/a |
| ARQ-02 | In-memory state in columns, with numeric identifiers | [2](phases/02-world-engine.md) | n/a |
| ARQ-03 | Simulation on its own threads, parallel by country | [2](phases/02-world-engine.md) | n/a |
| ARQ-04 | Tauri channels for the continuous stream; events only for small notices | [3](phases/03-living-map.md) | n/a |
| ARQ-05 | Binary responses for map layers and long series | [3](phases/03-living-map.md) | n/a |
| ARQ-06 | MapLibre GL JS with vector tiles in PMTiles | [3](phases/03-living-map.md) | n/a |
| ARQ-07 | SQLite for games, history and queries, plus periodic copies of the full state | [2](phases/02-world-engine.md) | n/a |
| ARQ-08 | Laws, electoral systems and government structures defined in validated data files | [5](phases/05-government-laws.md) | n/a |
| ARQ-09 | Generative AI behind a replaceable interface: none, a local model or an external service | [10](phases/10-markets-science-climate.md) | n/a |
<!-- plan:end -->
