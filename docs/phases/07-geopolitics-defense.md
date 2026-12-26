# Phase 7: Geopolitics and defence (v0.7.0)

> **Done** on 26 December 2026. How it works is in the [geopolitics guide](../geopolitics-guide.md). What was delivered differently from the plan:
>
> - The second detailed country is any country: Germany and France are governed in the tests with no change in the code. Only Brazil has data down to
>   each municipality from a national source.
> - Special forces, military intelligence and logistics are not separate forces. Intelligence arrives with phase 9.
> - The energy mix, the reserves and the people of the forces come from general knowledge and are marked as approximate, because no published table with
>   a free licence was chosen for them.
> - Seabeds and naval battles are not on the map: far from its borders, a country closes ports and routes.
> - A region that changes hands keeps its statistics in the country where it began.

**Goal.** Other countries become actors. They have interests, sign and break treaties, vote in organizations, threaten, fight and
make peace, with or without the player.

**Depends on.** Phase 6. The second detailed country, one with a parliamentary system, enters here to prove that the rules are data.

## What ships

- **Foreign governments** with goals, memory and red lines.
- **Relations** with trust, trade dependence, history and disputes; embassies, visits, summits, mediation, aid and loans.
- **Treaties** with clauses that change trade, energy, defence and technology.
- **Ten organizations** with their real voting rules and limited power.
- **Sanctions, embargoes, expulsions and breaks**, and what they cost both sides.
- **Armed forces**, readiness, bases, programmes, service and reserve.
- **Conflicts** of twelve types that grow from recorded disputes; orders by region; deaths, refugees, destruction and cost; ceasefire, peace and reconstruction.
- **Borders, regimes and blocs** that change.
- **Resources and energy** with place, reserve, cost and price; migration policy and refugees.
- **Seven more map layers**.

<!-- plan:start -->
## Screens

7 new, 5 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [World](../../design/screens/world.webp) | Grows | Military, diplomatic, trade, energy, environmental, safety and logistics layers; governments abroad that decide alone | MAP-04, GEO-01 |
| [World history](../../design/screens/world-history.webp) | Grows | Changes of border, regime and bloc | MUN-06 |
| [Foreign trade](../../design/screens/foreign-trade.webp) | Grows | Trade agreements under negotiation and disputes | GEO-03 |
| [Energy and resources](../../design/screens/energy-resources.webp) | New | Energy mix, risk of shortage, reserves, extraction cost and new projects | INF-05, INF-06 |
| [Migration](../../design/screens/migration.webp) | Grows | Border, refuge, naturalization, attracting professionals and refugee crises | SOC-11, SOC-16 |
| [International relations](../../design/screens/relations.webp) | New | Relations with every country, agenda, ambassadors, aid, sanctions and breaks | GEO-02, GEO-04, GEO-06, GEO-08 |
| [Negotiation](../../design/screens/negotiation.webp) | New | Clauses on the table, what each side will not give up, chance of agreement | GEO-03, GEO-06 |
| [International organizations](../../design/screens/organizations.webp) | New | UN, NATO, EU, Mercosur, BRICS, WTO, IMF, World Bank, OAS and African Union, with real voting rules | GEO-05, DEF-09 |
| [Armed forces](../../design/screens/armed-forces.webp) | New | Army, navy and air force, readiness, bases, programmes, reserve | DEF-01, DEF-10 |
| [World conflicts](../../design/screens/world-conflicts.webp) | New | Tensions and conflicts of 12 types, how each one built up, peace missions, disputes | DEF-02, DEF-03, DEF-08, DEF-09, GEO-07 |
| [Conflict](../../design/screens/conflict.webp) | New | Orders by region, forces, losses, cost and the way to peace | DEF-04, DEF-05, DEF-06 |
| [Reports](../../design/screens/reports.webp) | Grows | Military, diplomatic, business, environmental and infrastructure reports | REL-02 |

## Requirements

| ID | Requirement |
|---|---|
| MUN-06 | Borders, regimes and blocs can change during a game |
| SOC-11 | Migration policy covers borders, refuge, naturalization and attracting professionals |
| SOC-16 | Rural exodus, urban growth, brain drain and refugee crises affect origin and destination |
| INF-05 | Natural resources have a location, reserves, an extraction cost and a price |
| INF-06 | The energy mix combines sources with cost, capacity, emissions and the risk of shortage |
| GEO-01 | Every country has a government, interests, strategic goals and its own foreign policy |
| GEO-02 | Bilateral relations keep history, trust, trade dependence and disputes |
| GEO-03 | Trade, military, energy and technology treaties have clauses and effects |
| GEO-04 | Countries apply sanctions, embargoes, expulsions and break relations |
| GEO-05 | International organizations have members, voting rules, resources and limited power |
| GEO-06 | Ambassadors, visits, summits, mediation and humanitarian aid are diplomatic actions |
| GEO-07 | Territorial disputes and diplomatic recognition can be opened, negotiated and closed |
| GEO-08 | Countries ask for help and grant loans, with conditions and an effect on the relationship |
| DEF-01 | Armed forces have personnel, equipment, readiness, logistics, bases and a budget |
| DEF-02 | Conflicts arise from accumulated disputes, never from an isolated draw |
| DEF-03 | Types include conventional war, civil war, insurgency, coup, blockade and proxy conflict |
| DEF-04 | Combat is resolved at the strategic level, by region, without tactical control of units |
| DEF-05 | Wars calculate deaths, refugees, destruction, cost and political effect |
| DEF-06 | Ceasefire, peace and reconstruction are negotiated |
| DEF-08 | Conflicts also include terrorism, separatism, border disputes, trade wars and disputes over resources |
| DEF-09 | Peace missions have a mandate, participating countries, a cost and a result |
| DEF-10 | Military service, reservists, mobilization, the defence industry and critical infrastructure affect military capacity |
| MAP-04 | The military, diplomatic, trade, energy, environmental, safety and logistics layers arrive with their systems |
| REL-02 | Military, diplomatic, business, environmental and infrastructure reports arrive with their systems |
| NF-11 | Extension: a new country comes in through data and rules, without changing the engine |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Cooperation | Friendship, military alliances, economic agreements, trade treaties, technology cooperation, energy agreements, defence treaties, multilateral talks | GEO-02, GEO-03 |
| Conflict | Rivalry, economic sanctions, trade embargoes, territorial disputes, diplomatic recognition, breaking relations, expelling diplomats | GEO-04, GEO-07 |
| Organizations | UN, NATO, European Union, Mercosur, BRICS, WTO, IMF, World Bank, OAS, African Union | GEO-05 |
| Actions | Appoint ambassadors, official visits, summits, negotiate treaties, take part in organizations, mediate conflicts, build alliances, ask for help, grant loans, offer humanitarian aid, join peace missions | GEO-06, GEO-08, DEF-09 |
| Origins | Territorial interests, economic disputes, political tension, natural resources, strategic differences, diplomatic crises | DEF-02 |
| Types | Conventional war, civil war, separatism, border dispute, coup, insurgency, terrorism, economic blockade, conflict over resources, trade war, proxy conflict, peacekeeping | DEF-03, DEF-08, DEF-09 |
| Forces | Army, navy, air force, special forces, military intelligence, logistics, defence industry, bases, equipment, personnel, reservists, military service | DEF-01, DEF-10 |
| Management | Budget, modernization, mobilization, readiness, territorial defence, borders, critical infrastructure, supply chain, strategic planning | DEF-01, DEF-10 |
| Ending and impact | Ceasefire, peace treaties, reconstruction; humanitarian, economic, political and demographic impact | DEF-05, DEF-06 |
| Real geography | Borders, administrative divisions, relief, mountains, rivers, lakes, oceans, roads, railways, airports, ports, large cities, natural resources | INF-05 |
| Layers that come with their systems | Military (bases, forces); diplomatic (alliances, relations); trade (routes, ports); energy (plants, grids, resources); environmental (forests, biomes, pollution); safety (crime, incidents); logistics (flow of goods, transport) | MAP-04 |
| What every country has | Government, head of state, head of government, ministers, parliament, parties, opposition, central bank, armed forces, companies, population, budget, foreign policy, strategic goals | GEO-01 |
| Resources | Oil, natural gas, coal, uranium, iron, gold, copper, lithium, rare earths, water, farmland, forests, fisheries | INF-05 |
| Energy sources | Hydro, solar, wind, nuclear, thermal, biomass, natural gas, coal | INF-06 |
| Movements | Immigration, emigration, migration between states and cities, refugees, brain drain, humanitarian crises, urban growth, rural exodus | SOC-16 |
| Policies | Naturalization, border control, migration policy, attracting professionals | SOC-11 |
| Economic | International crisis, failure of large companies, discovery of mineral reserves, energy and food crises | INF-05, INF-06 |
| Political and social | Protests, national strikes, diplomatic crises, scandals, snap elections, falls of government, revolutions | MUN-06 |
| Historical simulation | Start in different periods; follow elections, governments, borders, economy, technology, demographics and society | MUN-06 |
| Reports | Economic, fiscal, political, electoral, demographic, social; military, diplomatic, business, environmental, infrastructure | REL-02 |
| Agents | Politician, voter, business person, worker, journalist, diplomat, military, government, central bank, institution: each with goals, limits, information, preferences and the power to decide | GEO-06, DEF-01, GEO-01 |
| A history of its own until 2050 | Brazil as a power, a new economic bloc, a Brazilian company as world leader, regime changes, new borders, new technologies, new generations of politicians: examples of what can arise | MUN-06 |
<!-- plan:end -->

## Branches, in order

1. `feat/second-country`, 2. `feat/foreign-governments`, 3. `feat/relations`, 4. `feat/treaties`, 5. `feat/organizations`, 6. `feat/sanctions`
7. `feat/resources-energy`, 8. `feat/migration-policy`, 9. `feat/armed-forces`, 10. `feat/disputes`, 11. `feat/conflicts`, 12. `feat/peace`, 13. `feat/border-regime-change`
14. `feat/map-layers-2`, 15. Screens: `feat/diplomacy-screens`, `feat/defense-screens`, `feat/energy-migration-screens`, `feat/reports-2`
16. `docs/geopolitics-guide`, 17. `release/0.7.0`

## Done when

- In observer mode, alliances and wars start and end with their causes recorded; none comes from an isolated draw.
- The second country runs with no change in the engine's code.
- Every conflict screen shows consequences in people, not only in numbers of units, and gives no tactical control.

## Risks

| Risk | Answer |
|---|---|
| A game that points at real countries as villains | Conflicts come from the state of the simulation, start from neutral data, and the texts name causes, not guilt |
| Too many wars, or none | Ranges set from historical frequency, checked in the nightly seeds |
