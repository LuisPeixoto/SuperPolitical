# Economy and society guide

How money and people behave since version 0.4.0, what comes from published data and what was worked out. The code is in `crates/sp-economy` and
`crates/sp-society`, and the [engine guide](engine-guide.md) says how a day works.

## See it move

```bash
cargo run --release -p sp-cli -- economy BR,US,DE --years 10
cargo run --release -p sp-cli -- seeds --count 3 --years 30
```

`economy` prints some countries year by year, what happened in the first one, and the country in the middle of the world every three months.
`seeds` lives whole worlds and refuses the ones with an impossible value, an open account or decades that look like no real ones.

## The rules that hold everything

- **Every payment has two sides.** Families, companies, the nation, its regions and its towns have accounts in the banks; the banks lend, and the
  countries owe each other. The book of each country closes every month, and all the countries together owe nobody (ECO-01, SIM-12).
- **Amounts are cents of a dollar of the first day, by what it buys at home.** Prices are kept apart, so inflation never makes a number too large.
  The screens turn amounts into the currency of the country at the prices of the day.
- **Shares and rates are whole numbers, in millionths.** There is no floating point in anything the world keeps.
- **Nothing runs away.** What gets better is harder to improve, most rates have a limit, and what is out of the ordinary returns in months or years.
- **Every event has a cause**, and the chain on screen is the one the engine recorded.

## A month

| Day | What happens |
|---|---|
| 1 | Crops and discoveries, what everybody wants to buy, trade, production, work, wages, taxes, credit, prices, exchange rates, meetings of the central banks, companies. Then the month is written down |
| 2 | Services of each town, violence, mood, disease, protests, and who moves where |
| First day of the fiscal year | The budget of the country. It can be refused by the parliament |
| Two days later | Each mayor divides the money of the town |

It is spread over days so that no screen waits for all of it ([ADR 0012](adr/0012-month-over-days.md)).

## How one thing leads to another

**The central bank raises the rate by two points.** `crates/sp-economy/tests/shocks.rs` lives the same Brazil twice, once with the rise, and
checks this order:

1. **Investment falls first.** Companies close about an eighth of the distance to their new plan each month, and families a fifth.
2. **Less is made**, because somebody's spending was somebody's sale.
3. **Work follows.** Companies take about four months to hire or to fire. Producing 1% less leaves about 0.45% more people without work.
4. **Prices slow down last.** They go up more easily than they go down, and what people expect holds them.

**A tax rises by a tenth.** The same test: the nation collects a tenth more, companies keep less, families receive less from them, and two years
later the public debt is smaller than it would have been.

**From the economy to the streets and back.** A recession takes work away, each group feels it in its own way, approval falls, protests begin,
who governs loses the election or falls, a parliament without fear refuses the budget, companies wait, and the next recession may start there.
`seeds` counts how many times the whole chain happens with its causes recorded. Some worlds never see it.

| What changes | When most of it is felt |
|---|---|
| Mood of a group | 7 months |
| Safety, from money to police | 14 months |
| Health | 2 years |
| Internet, education and electricity | 2 and a half to 4 years |
| Water, roads and houses | 5 to 6 years |
| What children learn, in what the country makes | More than ten years, when they work |

## The parts

| Part | What decides it |
|---|---|
| Production | What families, companies, governments and the world buy, up to what machines, people and knowledge can make |
| Prices | How busy the country is, what people expect, the exchange rate, food and fuel of the world, droughts |
| Interest | The distance of prices from the target, how busy the country is, how hard the banker is, and how much the government can ask of a bank that is not independent |
| Exchange rate | Differences of prices and interest, risk, trade, reserves and luck |
| Public debt | What is missing each month, sold as bonds. The rating follows debt, interest, prices and politics, and the cost follows the rating |
| Budget | The deficit against what can be borne, the areas that got worse, and how much who governs believes in the market |
| Companies | Millions counted by sector, and up to 48 with a name, an owner and a town in each country. They grow, lose, merge and close |
| Trade | Five groups of products between every pair of countries, by how near they are, how strong the seller is and how cheap its currency is |
| Mood | Eight groups of people, each with its own reaction to income, prices, work, taxes, services, safety, pensions and public jobs |
| Violence | On the first day: gangs 27%, young people without work 20%, police 18%, school 15%, weapons 12% and inequality 8%. Income is not a cause by itself |
| Moves | Pay, work, services, safety and houses. Between countries, also how near they are |

## What is published and what is not

The first day comes from 54 measures of the World Bank for each country, with the year and the confidence of each one ([real data](data.md)).
These are worked out by the game, and the screens say so:

- **Towns and regions**: a town starts from its country and from its own index of development. Only Brazil has published population and production
  for each one.
- **Crimes other than homicide**, beds that are busy, days in a queue, and children who reach each stage of school.
- **Quality of roads and houses**, for which there is no table of all the countries.
- **Companies and bankers** are fictional. None is a real one.
- **Trade between two countries**: the totals are published, and who buys from whom is worked out from distance and size.
- **Migration**: starts from the year in the middle of 2015 to 2025. In one year alone, a war far away changes everything.

## Is it realistic?

The nightly run lives a hundred worlds of thirty years. The country in the middle has to stay in ranges taken from 1995 to 2025:

| What | Range | First nine worlds |
|---|---|---|
| Growth of the world a year | 1.2% to 4.8% | 3.0% to 3.3% |
| Prices a year | 1.2% to 7.5% | 3.9% to 4.3% |
| Unemployment | 2% to 12% | 5.4% to 6.0% |
| Public debt over production | 25% to 95% | 59% to 67% |
| Investment over production | 14% to 33% | 21% to 22% |
| Months in recession | 2% to 26% | 11% to 16% |

The beginning has a check of its own. Until the world first lacks food or fuel, and for two years at most, fewer than 26% of the months may be in
recession: more than that means that the first day and the second one use different sums. A hundred worlds had between 9% and 24%. When food or fuel
is missing in the whole world, which happens about every six years, 28% to 49% of the months of those two years are in recession, whether it comes in the
first year or in the twentieth.

It is a model, not a forecast. It is good for understanding how one thing leads to another, and useless for deciding where to put real money.

## Before changing a rule

1. Change it in the crate, and run `cargo test -p sp-economy -p sp-society`.
2. Look at the country in the middle with `economy BR --years 6`. A jump in the first months means the first day and the second one use different
   sums.
3. Run a few `seeds`, then accept the new world as the [engine guide](engine-guide.md) says.
