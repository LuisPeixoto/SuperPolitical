# Geopolitics guide

How countries trust, argue, sign, fight and make peace, since phase 7. The code is in `crates/sp-geopolitics`, and the texts and numbers in
`data/geopolitics/`.

## Two countries

Each pair has **trust** and **tension**, from 0 to 1000, and flags: embassy, sanction, embargo, expelled diplomats, broken relations, war.

| What brings trust | What takes it |
|---|---|
| Sitting in the same organizations, treaties, trade, being close, thinking alike, help and visits | Tension, sanctions, a government that took the power by force, and what was said and done |

Tension has seven reasons: border, natural resources, river water, trade, people who cross the border, influence in the region, and the kind of
government. No pair is written anywhere as friends or enemies. What never changes between two countries is a number drawn from the seed of the
game, and the rest is what they live today.

## From a disagreement to a war

1. Tension passes a line, and a **dispute** opens with the events that made it.
2. It grows with recessions, droughts, proud leaders and unpopular governments, and falls with trust, treaties and mediation.
3. Countries expel diplomats, stop buying, and break relations. Each step is an event, and feeds the dispute.
4. Three months at the top, and it becomes a **conflict**. Who has friends that promised to defend it is not attacked.

Inside a country it is the same, from a number called **strain**: low trust, no work, violence, hunger, no vote. It opens a struggle for power, a region
that wants to decide alone, or armed groups, and those become coups, civil wars, separatism, insurgencies or terrorism.

[ADR 0016](adr/0016-conflicts-from-disputes.md) says why no conflict comes from a draw.

## A conflict

A side gives **one order for each region**: hold, advance, cut supplies or retreat. Nobody moves units. Each month counts dead of each side and of who
does not fight, people who leave, what is destroyed, what it costs and who still wants it. Tired sides talk; mediators and peace missions help. It ends
in a peace, in a victory, or fades. Then what was destroyed is built again in some years.

People who die leave the population of the region. People who run go through the same roads as any migration, and the borders of who receives them can
be open or closed. Money of a war enters the budget of defence.

## What changes on the map

- **Regimes**: a coup that works stops the votes until the junta gives the power back.
- **Borders**: who wins a war can keep a region, and a region can say it is a country. Others recognize it, or do not.
- **Groups**: a government that wants to enter or leave an organization for two and a half years does it.

## Organizations

| Rule | Who |
|---|---|
| Two thirds of who votes yes or no. Five countries can stop a decision of force | UN |
| Two thirds | OAS, African Union |
| One against stops it | NATO, Mercosur, BRICS, WTO |
| 55% of the countries with 65% of the people | European Union |
| Votes weigh by the economy, and 70% are needed | IMF, World Bank |

Money is a promise until something is approved. Then each member pays its part.

## Forces

People, reserve, readiness and modern equipment of three branches follow the budget of defence. Programmes make a branch more modern. Obligatory
service makes a large reserve and upsets the young. Strength joins people and money: money counts twice.

## Energy and resources

Eight sources. What is left over what is needed is the **margin**; below zero lights go out, companies produce less and prices rise. Rivers depend on
rain, and oil, gas and coal on who still sells them. Thirteen resources have what is left, what is taken in a year, a price and a cost. What ends is not
sold any more.

## Where the numbers come from

Defence spending is published by the World Bank. Members of organizations, people of the forces, the energy mix and the reserves were compiled from
general knowledge, for the countries where they are well known, and **were not checked one by one**. The screens say so. The others are worked out from
what a country spends, sells and buys.

## Limits of today

- Special forces, military intelligence and logistics are not separate. Intelligence comes in phase 9.
- A country that never voted for its government can change who governs, and does not begin to vote.
- A region that changes hands keeps its laws, its taxes and its statistics in the country where it began.
- Quotas of the UN and votes of the IMF follow the economy, not the real tables.

## See it move

```bash
cargo run --release -p sp-engine --example affairs -- 1 20
cargo test -p sp-engine --test geopolitics
```

The first one lives twenty years without a player and lists conflicts, treaties, votes and coups. The second one proves that every conflict has a dispute
before it, that a war closes its accounts of people and money, and that two other countries can be played with no change in the code.
