# Phase 6: Parties and elections (v0.6.0), the first playable version

> **Done** on 26 December 2026. How it works is in the [elections guide](../elections-guide.md). What was delivered differently from the plan:
>
> - Sessions with people who never saw the game did not happen. They need people, and are still to do before calling the game balanced.
> - Of the thirteen offices of the original idea, seven are won by votes here. Party and movement leaders are positions of the career. Ministers,
>   diplomats and the head of a world organization arrive with phases 7 and 8.
> - Reports are copied as columns for a spreadsheet. Files in PDF came with phase 12, from the window of the system that prints.
> - The electorate is shown by income, age, school, region and work. Religion is not there, because no source for it was chosen.
> - The seats of a real past vote are tested with the Netherlands (2023) and Uruguay (2019), whose votes by party were read from public pages.

**Goal.** One person plays from councillor to president of Brazil. This closes **V1**: Brazil in detail, inside a whole world
simulated in aggregate.

**Depends on.** Phase 5.

## What ships

- **Voters**: each group votes by interest, income, region, education, history and what it believes about the candidates.
- **Electoral engine as data**: majority and proportional, two rounds, quota, coalitions, federations, thresholds.
- **Polls** that are samples, with margin and a possible bias.
- **Campaigns**: team, running mate, platform, schedule, message, advertising, donors, limits and accounts.
- **Debates and press conferences** with answers that please some and cost others.
- **Election night** by municipality, with projections and the new parliament.
- **Transition** and the first 100 days.
- **Party life**: join, leave, run for the leadership, found one.
- **Movements, protests and strikes**, with or without the player.
- **Losing**: defeat is a turn in the story, not the end of the game.
- **Career and president modes**, and the six V1 reports.

<!-- plan:start -->
## Screens

11 new, 6 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [New game](../../design/screens/new-game.webp) | Grows | Career and president modes, with the offices you can start from | MOD-02 |
| [Fall from office](../../design/screens/fall-from-office.webp) | New | Losing an election or an office, and the ways to go on | PER-09 |
| [Country](../../design/screens/country.webp) | Grows | Heat maps, flows and change over time on the map | MAP-05 |
| [City council](../../design/screens/city-council.webp) | Grows | Election to the council and the steps to other offices | PER-06 |
| [Parties](../../design/screens/parties.webp) | Grows | Join, change party and run for its leadership | ELE-02 |
| [Found a party](../../design/screens/found-party.webp) | New | Name, symbol, colour, programme, signatures and who comes along | ELE-02 |
| [Electorate](../../design/screens/electorate.webp) | New | How each group sees you, polls with margin and bias, a voter up close | ELE-04, ELE-05 |
| [Campaign](../../design/screens/campaign.webp) | New | Running mate, team, schedule, message, where to spend, donors and limits | ELE-06, ELE-07, ELE-12 |
| [Debate](../../design/screens/debate.webp) | New | Questions, answers with different effects, live reaction and fact checking | ELE-06 |
| [Election night](../../design/screens/election-night.webp) | New | Count by municipality, two rounds, seats by quota, projections | ELE-08, ELE-09 |
| [Government transition](../../design/screens/transition.webp) | New | Outgoing and incoming government, appointments, first 100 days | ELE-11 |
| [Press conference](../../design/screens/press-conference.webp) | New | Questions from journalists during campaigns and in office | ELE-06 |
| [Society](../../design/screens/society.webp) | Grows | Protests, strikes, trust in institutions, polarization and turnout | SOC-05, SOC-12 |
| [Your character](../../design/screens/profile.webp) | Grows | Reputation by place and by group | PER-07 |
| [Work and career](../../design/screens/career.webp) | New | The 13 offices and what each one requires | PER-06 |
| [Movements and causes](../../design/screens/movements.webp) | New | Join or lead movements, organize an act, how discontent grows | PER-11, SOC-05 |
| [Reports](../../design/screens/reports.webp) | New | Six V1 reports, comparisons, rankings, correlations and trends | REL-01, REL-03, REL-07 |

## Requirements

| ID | Requirement |
|---|---|
| PER-06 | The 13 offices of the original idea are playable, four of them in V1, in no mandatory order: each country's eligibility rule applies |
| PER-07 | Reputation and recognition vary by territory and by social group |
| PER-09 | The player can lose the election or the office and keep playing |
| PER-11 | The player takes part in social movements and political organizations before or outside an office |
| ELE-02 | The player joins or changes party, runs for its leadership or founds one, as local law allows |
| ELE-04 | The vote results from each group's interests, income, region, education, history and perception |
| ELE-05 | Polls are samples of the simulated electorate, with a margin of error and a possible pollster bias |
| ELE-06 | A campaign includes a team, a running mate, a platform, a schedule of visits, advertising, debates and interviews |
| ELE-07 | Campaign finance records donors, legal limits and accounts |
| ELE-08 | The electoral engine supports majority and proportional systems, two rounds, quotas, coalitions and federations |
| ELE-09 | The count advances by municipality, with abstentions, blank and null votes |
| ELE-11 | There is a transition between the outgoing and the incoming government |
| ELE-12 | A campaign has a visual identity, a slogan and a digital strategy, with a different effect on each audience |
| SOC-05 | Discontent can become a protest, a strike, a social movement or radicalization |
| SOC-12 | Trust in institutions, polarization and turnout vary by group and territory |
| MAP-05 | Heat maps, flows and change over time use the data of the game |
| REL-01 | There are economic, fiscal, political, electoral, demographic and social reports in V1 |
| REL-03 | The player compares countries, governments, cities and periods |
| REL-07 | The player sees international rankings, correlation between indicators and trends |
| MOD-02 | Career and president modes |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Municipal offices | Councillor, deputy mayor, mayor | PER-06 |
| State offices | State deputy, deputy governor, governor | PER-06 |
| National offices | Federal deputy, senator, minister, vice-president, president | PER-06 |
| International offices | Diplomatic representative, secretary of an international organization | PER-06 |
| Building a career | Leave anonymity, build reputation and recognition, join or create a party, take part in social movements, form alliances, build an electoral base | PER-07, PER-11, ELE-02 |
| Running and governing | Elections and re-elections, parliamentary support, debates and interviews, political crises | ELE-06 |
| Falls and returns | Investigations and cases, impeachment or removal, electoral defeat and return, retirement, international offices | PER-09 |
| Other paths | A business person who becomes mayor, governor and president; an independent candidate where the law allows | PER-06 |
| Preparation | Visual identity, slogan, proposals, platform, running mate, team, hiring professionals | ELE-06, ELE-12 |
| Activities | Communication strategy, advertising, rallies, public events, debates, interviews, press conferences, visits to cities and regions, digital campaign | ELE-06, ELE-12 |
| Money and support | Campaign finance; donations from people and companies; support from parties, unions and organizations; polls and voting intention | ELE-05, ELE-07 |
| Rules | Municipal, state and national elections; proportional and majority systems; first and second rounds; coalitions and federations; electoral quota | ELE-08 |
| Vote and result | Abstention, blank and null votes; live count; results by municipality, district and region | ELE-09 |
| Integrity | Recount, contest, oversight, fraud, investigation, government transition | ELE-11 |
| Voter profile | Preferences, interests, voting history, income, region, education, perception of candidates | ELE-04 |
| Behaviour | Satisfaction, trust in institutions, polarization, protests, strikes, social movements, demonstrations, support or rejection of reforms, opinion on leaders, radicalization, turnout | SOC-05, SOC-12 |
| Special views | Heat map, population density, income distribution, migration and trade flows, territorial change, electoral results, political influence, resources, urban growth, conflict areas, economic projections | MAP-05 |
| Example path | Parliamentary aide, city hall employee, municipal secretary, candidate | PER-06 |
| What drives progress | Skill, reputation, relationships, opportunity, political context | PER-07 |
| Political and social | Protests, national strikes, diplomatic crises, scandals, snap elections, falls of government, revolutions | SOC-05 |
| Reports | Economic, fiscal, political, electoral, demographic, social; military, diplomatic, business, environmental, infrastructure | REL-01 |
| Comparisons | Between countries, between governments, over time, charts, regional indicators | REL-03 |
| Analysis | Projections, international rankings, correlation between indicators, trends | REL-07 |
| Agents | Politician, voter, business person, worker, journalist, diplomat, military, government, central bank, institution: each with goals, limits, information, preferences and the power to decide | ELE-04 |
| What the player builds | Party, companies, wealth, alliances, style of government, policies, their own scenarios | ELE-02 |
| Career and president | Start as an ordinary person and build a path; or take over a country directly | MOD-02 |
| Interaction | Click any city; see indicators, leaders, companies, economy and history; follow elections, works, population, investment, crises and local events; compare with other cities | REL-03 |
<!-- plan:end -->

## Branches, in order

1. `feat/electoral-rules`, 2. `feat/voters`, 3. `feat/polls`, 4. `feat/campaign-engine`, 5. `feat/campaign-finance`, 6. `feat/debates`
7. `feat/count`, 8. `feat/transition`, 9. `feat/party-life`, 10. `feat/movements`, 11. `feat/reputation`, 12. `feat/losing-office`
13. `feat/map-heat-flows`, 14. `feat/reports`, 15. `feat/career-president-modes`
16. Screens: `feat/campaign-screens`, `feat/election-night-transition`, `feat/party-screens`, `feat/career-movements`, `feat/reports-screen`
17. `test/career-run`: an automatic player goes from councillor to president
18. `test/players`: sessions with people who never saw the game
19. `docs/player-guide-career`, 20. `release/0.6.0`

## Done when

- Someone plays from councillor to president of Brazil without leaving the game's rules, and loses at least one election on the way in the test sessions.
- A real past election, run with its real rules and votes, gives the real seats.
- Elections happen on their dates in every country of the world in observer mode.
- Players in the test sessions can say why they won or lost, using what the screen showed.

## Risks

| Risk | Answer |
|---|---|
| A coherent world that is not fun | Sessions with players before the release, with time reserved to act on them |
| Real people and parties | Characters and parties are fictional by default; countries, cities and institutions are real |
