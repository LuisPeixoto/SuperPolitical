# Phase 4: Economy and society (v0.4.0)

> **Done** on 25 December 2026. How it works is in the [economy guide](../economy-guide.md). What was delivered differently from the plan:
>
> - Roads, railways, ports and power plants are not things on the map. Transport, water, electricity and internet are a quality of each town, which
>   changes with money and affects production (INF-04). Foreign trade leaves out ports, and tariffs are one average for each country.
> - What belongs to a player in power is left out, and comes in phase 5: changing the budget, ministers, reactions to a cut, answers to an epidemic,
>   rules for migrants.
> - The population is divided by five ages, three incomes, school and work, and not by sex, so the pyramid is a chart of five bars.
> - Only homicides have published data. Robbery, digital fraud and domestic violence are worked out from the same causes, and the screen says so.
>   Gangs, police forces and prisons have no names or numbers of their own.
> - Discoveries, droughts, epidemics and world crises exist. Diplomatic crises, scandals and revolutions come with their systems.
> - Health and schools are measured by what they have and what comes out of them, without separating public from private or schools from institutes.
> - The history of each number is by country. A town shows only today.
> - The branches were merged in four steps, because the systems need each other to be tested.

**Goal.** Money and people behave. A rate rise or a tax cut spreads through companies, jobs, prices and mood, and the game can
always explain how. There is still no player in power: this phase is judged by letting the world run.

**Depends on.** Phase 3.

## What ships

- **Accounts that close**: families, companies, banks, governments and the outside world in double entry with integers. A test reads the whole ledger every simulated month.
- **Government finance**: revenue by tax, mandatory and discretionary spending, debt, bonds, rating, transfers between levels.
- **Prices and money**: inflation, rates, credit, exchange rate and expectations; a central bank with a target and its own will.
- **Companies**: by sector and size in every municipality, and individual ones when they matter; they are born, invest, compete, merge and fail.
- **Trade** by sector between countries.
- **Population**: groups by age, income, education and occupation in every municipality; births, deaths, ageing and migration.
- **Services**: health, education, transport, water, energy and internet, with an effect on productivity and wellbeing.
- **Crime** by cause, never by income alone.
- **Mayors that decide**: every municipality spends its own budget.
- **Opened numbers**: any figure on any screen opens its composition, history, source and confidence.

<!-- plan:start -->
## Screens

10 new, 4 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [World](../../design/screens/world.webp) | Grows | GDP, inflation, unemployment and popularity live in the header | INT-03 |
| [City up close](../../design/screens/city.webp) | Grows | Population groups, jobs, housing, transport, water and internet of the city | SOC-01, INF-04 |
| [World history](../../design/screens/world-history.webp) | Grows | Crises, bankruptcies and protests that arise from the economy, with their causes | MUN-04 |
| [Budget](../../design/screens/budget.webp) | New | Revenue, spending by sector, mandatory costs, debt, rating, bonds and transfers | ECO-02, ECO-03, ECO-09, ECO-14 |
| [Economy](../../design/screens/economy.webp) | New | The 19 indicators, public debt in three scenarios, sectors and trading partners | ECO-01, ECO-13 |
| [Central bank](../../design/screens/central-bank.webp) | New | Rates, target, reserve requirements, currency and the bank's independence | ECO-04, ECO-05 |
| [Foreign trade](../../design/screens/foreign-trade.webp) | New | What the country sells and buys, partners, ports and tariffs | ECO-08 |
| [Sectors and companies](../../design/screens/companies.webp) | New | Companies by sector, owners, revenue, jobs, risk, openings and closures | ECO-06, ECO-07 |
| [Society](../../design/screens/society.webp) | New | The 15 social indicators by state, age pyramid, mood of each group | SOC-02, SOC-04, SOC-13 |
| [Health and education](../../design/screens/health-education.webp) | New | Beds, queues, vaccination, schools, teachers, results and dropout | SOC-06, SOC-08 |
| [Public safety](../../design/screens/public-safety.webp) | New | Crime by state and its causes | SOC-09 |
| [Migration](../../design/screens/migration.webp) | New | Flows between cities, states and countries, and why people move | SOC-03 |
| [Indicator up close](../../design/screens/indicator.webp) | New | Any number opened up: composition, change over time, source and confidence | INT-05, DAD-06 |
| [Saved games](../../design/screens/saved-games.webp) | Grows | Saves of older versions open and are upgraded | NF-12 |

## Requirements

| ID | Requirement |
|---|---|
| MUN-04 | Crises, bankruptcies, protests, falls of government and discoveries arise from the state of the world |
| ECO-01 | Families, companies, banks, governments and the outside world trade goods, work and money in accounts that close |
| ECO-02 | Governments have revenue by tax, mandatory and discretionary spending, deficit, debt and interest |
| ECO-03 | The budget is seen and changed by sector, with a projection of cost and future effect |
| ECO-04 | The central bank sets rates, reserve requirements and currency intervention according to its target and independence |
| ECO-05 | Inflation, exchange rate and credit result from the simulation and respond to expectations |
| ECO-06 | Companies have a sector, owners, staff, revenue, costs, debt, capacity and market share |
| ECO-07 | Companies are born, invest, compete, merge and fail |
| ECO-08 | International trade moves products by sector between countries |
| ECO-09 | Sovereign debt has a rating and a cost linked to the fiscal and political situation |
| ECO-13 | The 19 economic indicators of the original idea are calculated, never made up |
| ECO-14 | Governments issue bonds, keep reserves and transfer money between union, states and municipalities |
| SOC-01 | The population of each municipality is divided into groups with income, work, housing and access to services |
| SOC-02 | Births, deaths, ageing and life expectancy change with local conditions |
| SOC-03 | People migrate within and between countries for pay, safety, quality of life and stability |
| SOC-04 | Each social group reacts differently to the same decision |
| SOC-06 | Health has beds, professionals, queues, vaccination and diseases |
| SOC-08 | Education has places, teachers, dropout and results, with a long-term effect on productivity |
| SOC-09 | Crime depends on social, economic, territorial and institutional factors, not only on income |
| SOC-13 | The 15 social indicators of the original idea are calculated for each municipality, from development to sanitation |
| INF-04 | Transport, sanitation, energy and internet affect productivity and quality of life |
| INT-03 | Date, country, GDP, inflation, unemployment and popularity are always visible |
| INT-05 | Every number shown can open its composition and its change over time |
| SIM-01 | Promoting a group to an individual, or the reverse, keeps the totals of population, income and votes |
| SIM-02 | Detail grows when the player gets close to a territory, but looking at a place does not change its future |
| SIM-03 | Every municipality has a mayor or administrator, a budget and decisions of its own, even at the group level |
| SIM-09 | Decisions can have immediate, medium and long-term effects, with a defined delay and strength |
| SIM-10 | Continuous effects have a limit or diminishing returns, to avoid artificial spirals |
| SIM-12 | Money uses integers and double entry: every expense is someone's income |
| NF-06 | Size: a 30-year game in up to 500 MB |
| NF-09 | Realism: a historical run reproduces real trends within ranges set for each indicator |
| NF-10 | Stability: 100 seeds of 30 years with no impossible values and no open accounts |
| NF-12 | Compatibility: old saves open in new versions of the same series |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Public finance: revenue and spending | Yearly budget, revenue and spending, collection, federal, state and municipal taxes, mandatory and discretionary spending, public investment, transfers, pensions, payroll | ECO-02, ECO-03, ECO-14 |
| Public finance: debt | Domestic and foreign debt, interest, deficit and surplus, bond issues, reserves, borrowing capacity, sovereign rating | ECO-02, ECO-09, ECO-14 |
| Monetary policy | Base rate, inflation, deflation, money issue and supply, credit, bank reserves, reserve requirements, currency intervention, central bank independence, inflation targets, market expectations, monetary stability | ECO-04, ECO-05 |
| Company data | Name and identity, sector, owners, capital, staff, revenue, costs, profit or loss, debts, assets, branches, capacity, market share, exports and imports, investment, risk of failure | ECO-06 |
| Life of companies | Born, grow, compete, merge, buy competitors, face regulators, fail | ECO-07 |
| The 19 indicators | Nominal and real GDP, GDP per person, growth, inflation, unemployment, average income, minimum wage, purchasing power, productivity, trade balance, exports, imports, exchange rate, debt to GDP, foreign investment, household consumption, national savings, income inequality, business confidence | ECO-13 |
| Effects of budget decisions | Future costs, multiplier effects, extra revenue, fiscal consequences | ECO-03 |
| Budget sectors, with the example values of the idea (R$ billions) | Health 250, education 220, social assistance 180, infrastructure 120, defence 100, safety 85, administration 60, science and technology 35; the game adapts them to each economy | ECO-03 |
| Population traits | Age, income, education, occupation, location, family, work, consumption, access to health and education, housing | SOC-01 |
| The 15 social indicators | Total population, births, deaths, life expectancy, migration, unemployment, poverty, inequality, literacy, schooling, food security, sanitation, access to health, human development, social mobility | SOC-02, SOC-13 |
| Behaviour | Satisfaction, trust in institutions, polarization, protests, strikes, social movements, demonstrations, support or rejection of reforms, opinion on leaders, radicalization, turnout | SOC-04 |
| Test chain: political and economic crisis | Economic crisis, unemployment, discontent, stronger opposition, opposition wins in the states, conflict with the federal government, tax reform blocked, investment falls, deeper recession | MUN-04 |
| Test chain: innovation | New technology, productivity gain, competitors lose market, layoffs in the sector, pressure for regulation, new industry, more competitive country | MUN-04 |
| Transport and logistics | Roads, railways, metros, airports, ports, logistics centres, industrial centres | INF-04 |
| Services and networks | Hospitals, schools, universities, housing, sanitation, water, electricity, telecommunications, internet | INF-04, SOC-06, SOC-08 |
| Indicators | Homicide, robbery, theft, financial crime, drug trafficking, organized crime, domestic violence, corruption, cybercrime, crime by territory | SOC-09 |
| Health: structure | Public and private hospitals, clinics, health centres, doctors and staff, beds, medicines, health plans, research | SOC-06 |
| Health: results | Queues, vaccination, diseases, epidemics and pandemics, infant mortality, life expectancy | SOC-02, SOC-06 |
| Education: structure | Public and private schools, universities, technical institutes, teachers, students, vocational training, grants, university funding, research | SOC-08 |
| Education: results | Dropout, literacy, performance | SOC-08, SOC-13 |
| Movements | Immigration, emigration, migration between states and cities, refugees, brain drain, humanitarian crises, urban growth, rural exodus | SOC-03 |
| Reasons | Opportunity, pay, safety, quality of life, stability | SOC-03 |
| Economic | International crisis, failure of large companies, discovery of mineral reserves, energy and food crises | MUN-04 |
| Political and social | Protests, national strikes, diplomatic crises, scandals, snap elections, falls of government, revolutions | MUN-04 |
| Main screen, top | Name, state of the simulation, country and year, date and time, GDP, inflation, unemployment, popularity | INT-03 |
| Visual guidelines | Map on most of the screen, dark interface, contextual panels, interactive charts, modern type, consistent icons, smooth animation, live indicators, clear hierarchy, a lot of information without visual noise | INT-05 |
| Agents | Politician, voter, business person, worker, journalist, diplomat, military, government, central bank, institution: each with goals, limits, information, preferences and the power to decide | ECO-07, ECO-04 |
| Scales | Individual agents, population groups, statistical models, detail near the player, aggregation far away, updates by event and by interval | SIM-01, SIM-02 |
| Modules that already have a home | Technology by country, banking, natural disasters, supply chains, scientific development, pensions | ECO-08, ECO-02 |
| City autonomy | Administration, budget, revenue and spending, services, activity, jobs, population, local problems, urban development, representation | SIM-03 |
<!-- plan:end -->

## Branches, in order

1. `feat/ledger`, 2. `feat/population-groups`, 3. `feat/labour`, 4. `feat/companies`, 5. `feat/prices`, 6. `feat/government-finance`
7. `feat/central-bank`, 8. `feat/trade`, 9. `feat/demographics-migration`, 10. `feat/services`, 11. `feat/crime`
12. `feat/mayors`, 13. `feat/delayed-effects`, 14. `feat/emergent-events`
15. `feat/indicator-screen` and `feat/header-figures`
16. Screens: `feat/economy-screens` (economy, central bank, foreign trade), `feat/budget-screen`, `feat/companies-screen`, `feat/society-screens` (society, health and education, public safety, migration)
17. `test/calibration`: historical run against real ranges by indicator
18. `ci/nightly-seeds`: 100 seeds of 30 years every night
19. `feat/save-migrations`, 20. `docs/economy-guide`, 21. `release/0.4.0`

## Done when

- One hundred seeds of 30 years end with no impossible value and no open account.
- A shock of 2 points in rates, and one of 10% in a tax, spread through the chain the guide describes, and the screen explains each step.
- The 19 economic and 15 social indicators exist for every place where they apply, and none is typed in by hand.
- The test chain "political and economic crisis" of the [content lists](../content-lists.md) appears in at least one seed, with its causes recorded.

## Risks

| Risk | Answer |
|---|---|
| Runaway inflation or a dead economy after decades | Limits and diminishing returns on continuous effects, calibration ranges, nightly seeds that fail the build |
| A model nobody can explain | An effect without a recorded cause is a bug, and a test looks for them |
