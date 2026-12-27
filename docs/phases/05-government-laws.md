# Phase 5: Government and laws (v1.0.0)

> **Done** on 26 December 2026. How it works is in the [government guide](../government-guide.md). What was delivered differently from the plan:
>
> - It is not released alone. Phases 4 to 12 come out together, in 1.0.0.
> - Everything was built in one branch, with a commit for each part, instead of the seventeen of the list below.
> - Parties and ministers are fictional in every country. Only the size of the houses, the calendar and the majorities are real.
> - The other parliaments of a country (assemblies and councils) exist where the player works. Elsewhere the approval of who governs stands for them.
> - Agencies, state companies and foundations are part of the ministry they answer to.
> - Real names of institutions, such as a central bank or a state oil company, are not on screen, because no source for them was chosen.
> - Switching party and founding one, in the picture of the screen of parties, arrive with phase 6.

**Goal.** Power exists and has limits. The player can govern a city, a state or the country, or be a councillor: appoint, spend,
build, propose laws and win votes, always within what the office is allowed to do. The other office holders do the same, by the
same rules.

**Depends on.** Phase 4 (without real accounts, a budget is decoration).

## What ships

- **Offices as data**: powers, duration, eligibility and succession in validated files; the interface only offers what the office allows.
- **Actions**: one list of actions for player and agents, with cost, requirements and expected effects.
- **Parties and parliaments**: seats, ideology, leaders, alliances; how each member votes and why.
- **Government bodies**: ministries and departments with budget, staff, goals and performance; appointments that weigh skill against votes.
- **Laws as data**: parameters and rules in 11 types and 12 areas, at least three laws per area in the first catalogue, with forecast, winners, losers and uncertainty.
- **The whole path of a law**, from proposal to regulation, with committees, amendments, obstruction, veto and override.
- **Public works** through every stage, delays and extra costs included, on the map.
- **Levels that negotiate**: mayors, governors and the national government.
- **Crises** as decisions against the clock.
- **My decisions**: what was expected against what happened.

<!-- plan:start -->
## Screens

12 new, 2 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [Monthly summary](../../design/screens/monthly-summary.webp) | New | What you decided, what the world did without you, accounts of the month, what comes next | REL-05 |
| [World](../../design/screens/world.webp) | Grows | Every area of the navigation in place, with what is not built yet left out | INT-02 |
| [Cabinet](../../design/screens/cabinet.webp) | New | Ministers, governing base in both houses, bills in progress, who to convince | GOV-02, GOV-03, GOV-06 |
| [Ministries](../../design/screens/ministry.webp) | New | Budget, staff, goals and performance of each body; create, merge and close | GOV-04, GOV-05 |
| [Laws](../../design/screens/laws.webp) | New | Law editor by parameters, 12 areas, 11 types, cost, winners, losers and uncertainty | LEI-01, LEI-02, LEI-04, LEI-05, LEI-12 |
| [Floor vote](../../design/screens/floor-vote.webp) | New | Vote by party and by person, negotiation, obstruction, result and veto | LEI-03, GOV-10 |
| [Public works](../../design/screens/public-works.webp) | New | Works on the map, stage by stage, delays, extra costs and maintenance | INF-01, INF-02, INF-03 |
| [Crisis room](../../design/screens/crisis-room.webp) | New | Decisions under pressure, with options limited by the legal powers of the office | GOV-01 |
| [State government](../../design/screens/state-government.webp) | New | Governing a state: taxes, police, schools, mayors and the talks with the capital | GOV-01, GOV-07 |
| [City hall](../../design/screens/city-hall.webp) | New | Governing a city: decisions of the day, budget, neighbourhoods and team | GOV-01, GOV-07 |
| [City council](../../design/screens/city-council.webp) | New | Being a councillor: bills, votes, inspecting the city hall, requests from residents | GOV-01 |
| [Parties](../../design/screens/parties.webp) | New | Parties in parliament, ideology map, leadership, funds and alliances | ELE-01, ELE-03 |
| [Public safety](../../design/screens/public-safety.webp) | Grows | Police, prisons, prevention, intelligence and national operations | SOC-10 |
| [My decisions](../../design/screens/my-decisions.webp) | New | Every decision with what was expected and what happened | REL-05 |

## Requirements

| ID | Requirement |
|---|---|
| ELE-01 | Parties have an acronym, symbol, ideology, leadership, members, funds, seats, alliances and history |
| ELE-03 | Ideology influences characters' choices but does not decide them alone |
| GOV-01 | Each office only offers the actions its legal powers allow |
| GOV-02 | The head of the executive appoints, dismisses and shares responsibilities among ministers or secretaries |
| GOV-03 | Appointments balance technical skill and political support, with an effect on how the body performs |
| GOV-04 | Public bodies have their own budget, staff, goals and performance |
| GOV-05 | Ministries can be created, merged or closed when the law allows |
| GOV-06 | The parliamentary base is negotiated with offices, amendments, projects and affinity |
| GOV-07 | Governors, mayors and the national government negotiate, cooperate or clash |
| GOV-10 | The opposition oversees, obstructs votes, negotiates and can cause institutional crises |
| LEI-01 | A law is a set of parameters and rules that changes systems of the simulation |
| LEI-02 | Types include constitution, amendment, ordinary law, complementary law, decree, provisional measure, regulation, ordinance, resolution and treaty |
| LEI-03 | The process goes through proposal, analysis, committees, negotiation, vote, sanction or veto, and regulation |
| LEI-04 | The starting catalogue covers the 12 legislative areas of the original idea, with at least three laws in each |
| LEI-05 | Before the vote, the player sees the cost, who gains, who loses and the degree of uncertainty |
| LEI-12 | Laws can be created, changed, repealed and regulated, and their effects change with them |
| SOC-10 | Public safety has staff, investigation, intelligence, prisons and prevention |
| INF-01 | Public works go through study, licence, budget, tender, construction, inspection and delivery |
| INF-02 | Works can be late, cost more, stop and need maintenance |
| INF-03 | The map shows the progress of every relevant work |
| INT-02 | Navigation covers world, government, politics, economy, society, diplomacy, defence, business, news, character, statistics and settings |
| REL-05 | Each decision shows the consequences observed after it |
| SIM-06 | The player and the agents use the same actions and follow the same rules |
| ARQ-08 | Laws, electoral systems and government structures defined in validated data files |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Running and governing | Elections and re-elections, parliamentary support, debates and interviews, political crises | GOV-06 |
| Executive | Presidency or head of the executive, ministries and departments, governors and mayors, vice-presidency and deputy governors, advisors and chiefs of staff | GOV-01, GOV-02 |
| Bodies | Regulators, state companies, autarchies, foundations, government agencies, security forces | GOV-04 |
| Running the team | Appoint, choose by skill or influence, dismiss, share responsibilities, set budgets, follow performance, investigate irregularities, manage internal disputes, create, merge or close ministries | GOV-02, GOV-03, GOV-04, GOV-05 |
| Governability | Negotiate with parties, build majorities and coalitions, distribute support, negotiate amendments and bills, manage the opposition, face obstruction, negotiate with governors and mayors, handle institutional crises | GOV-06, GOV-07, GOV-10 |
| Types | Constitution, constitutional amendment, ordinary law, complementary law, decree, provisional measure, regulation, ordinance, resolution, international treaty | LEI-02 |
| Actions | Create, change, repeal, regulate | LEI-12 |
| Process | Identify the problem, draft, introduce, technical and legal analysis, committees, political negotiation, vote, approval or rejection, sanction or veto, regulation and oversight | LEI-03 |
| Effects | Society, economic sectors, public accounts, government popularity | LEI-01, LEI-05 |
| The 12 areas | Economy (taxes, tariffs, incentives); education (schools, universities, grants); health (public system, hospitals, medicines); safety (police, prisons); labour (minimum wage, hours, rights); environment (emissions, deforestation); infrastructure (roads, railways, energy); technology (AI, privacy, regulation); justice (penal code, procedure); housing (rents, social housing); agriculture (subsidies, exports); defence (military service, budget) | LEI-04 |
| Seen up close | Cities, roads, rivers, borders, facilities, infrastructure | INF-03 |
| Party data | Name, acronym, symbol, founding, ideology, president, members, funding, seats, governments held, alliances, electoral history, popularity | ELE-01 |
| Spectrum | Left, centre-left, centre, centre-right, right | ELE-03 |
| Currents | Liberalism, conservatism, socialism, social democracy, libertarianism, nationalism, environmentalism, others | ELE-03 |
| Stages of a work | Project, feasibility study, licensing, budget, tender, contract, construction, inspection, delays, extra costs, maintenance, delivery and operation | INF-01, INF-02 |
| Limits of power | Legality, institutional powers, the possibility of contesting | GOV-01 |
| Management | Police budget, staff, equipment, investigation, intelligence, prisons, prevention, social policy, integration between institutions, borders | SOC-10 |
| Navigation | World, government, politics, economy, society, diplomacy, defence, business, news, character, statistics, settings | INT-02 |
| History | Decisions and consequences; everything that happened in the world | REL-05 |
| Behaviours used as test cases | A minister disagrees with the president; a mayor is pressed by local business; a deputy changes position; a business person invests abroad; a journalist investigates a scandal; a party replaces its leader; a president proposes an alliance; a voter changes their mind | SIM-06 |
| What the player builds | Party, companies, wealth, alliances, style of government, policies, their own scenarios | GOV-02, LEI-12 |
| Interaction | Click any city; see indicators, leaders, companies, economy and history; follow elections, works, population, investment, crises and local events; compare with other cities | INF-03 |
<!-- plan:end -->

## Branches, in order

1. `docs/adr-rules-as-data`, 2. `feat/offices`, 3. `feat/actions`, 4. `feat/agent-decisions`
5. `feat/parties-parliament`, 6. `feat/ministries`, 7. `feat/governing-base`
8. `feat/law-engine`, 9. `feat/law-catalogue`, 10. `feat/legislative-process`
11. `feat/public-works`, 12. `feat/public-safety-management`, 13. `feat/levels-of-government`, 14. `feat/crises`, 15. `feat/decision-tracking`
16. Screens: `feat/cabinet-ministry`, `feat/laws-vote`, `feat/works-crisis`, `feat/state-city-council`, `feat/parties-screen`, `feat/summary-decisions`
17. `docs/government-guide`, 18. `release/0.5.0`

## Done when

- The same law can be proposed by the player and by an agent, and goes through the same code.
- Trying an act beyond the office's powers is impossible in the interface and refused by the engine.
- A new law type or office is added by a data file, without changing the engine, and a test does exactly that.
- With no player, governments of the three levels approve budgets and laws for 30 years.

## Risks

| Risk | Answer |
|---|---|
| Laws that need code for every case | The parameter model is tried with the 36 laws of the catalogue before any screen is built |
| Votes that look random | Each vote shows the reasons that weighed most |
