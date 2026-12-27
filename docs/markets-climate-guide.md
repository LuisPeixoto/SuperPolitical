# Markets, science and climate guide

What moves by the day and what moves by the decade, since phase 10: prices, companies, technologies, forests, the weather, diseases, and what helps to
see ahead. The code is in `crates/sp-markets` and `crates/sp-progress`; forecasts and advisers are in `crates/sp-engine`. Texts and numbers are in
`data/progress/`.

## Markets

- **Shares.** The six largest companies of each country with an owner are for sale. A share goes, in a year or two, to what the company is worth: its
  profit over the interest of ten years plus the risk, less the growth. Each day has a mood of the world, one of the country and one of the company.
- **Falls.** On a rare day everybody sells at once. It comes more often when people already doubt, and the news says when an index lost a fifth in a month.
- **Bonds** pay the interest of ten years, or prices plus a little. **Funds** mix shares, bonds and houses, and charge for it. **Property** follows
  what families earn and waits when interest is high.
- **Goods** follow the prices of the trade between countries. **Coins** follow nothing that anybody can explain.
- Every name of a coin, a fund and a company is invented.

## A company of your own

Open one with two years of an average wage. Four dials decide the month: price, pay, use of the machines and advertising. A price above the others loses
clients, low pay loses people, and a brand takes years. An investor brings money and takes a part; who is unhappy sells to you. With no cash the company
borrows, and with too much debt it breaks.

Somebody in office who buys shares or takes a contract with the state leaves a trail, the same one of the
[institutions guide](institutions-guide.md). A blind trust ends the conflict: the money still works, and you do not choose where.

## Science

Eighteen technologies in three columns. Each one asks for others before it. A country learns by what it spends, how many researchers it has and how good
its areas are, and faster when others already know. Something mastered makes a sector produce more, and some of them take jobs: people look for work
elsewhere, and the mood of the ones who lost it goes down. A government chooses up to three to hurry, how much to spend, grants and technical schools.
Researchers leave for where there is more money, and grants to come back help.

## Nature

- **Climate.** The world begins at 1.42 °C above the old average and warms with what countries send to the air, close to a quarter of a degree in ten years.
- **Forests** are cleared faster where they are large and rules are weak. Five rules slow it: inspectors, fines, licences, planting and collecting waste.
  They cost money and support in the country, and take some years.
- **Disasters** have a place. Each region has a danger of drought, flood, landslide, fire, heat, storm and earthquake that comes from where it is, and the
  climate raises it. A disaster kills, leaves people without a home, breaks what the state built and opens a crisis for who governs.
- **Carbon.** A country below where it began can sell the difference.

## Diseases

A disease that crosses borders comes in waves: many countries at once, and then years of quiet, because who had it is protected. In each country it
begins in a few regions and travels to the next ones by who lives there and how good the hospitals are. Each week has a pace; five answers bring it down,
and each one costs money or production. Health plans, medicines in the health centres and research follow what the country spends.

## Forecasts

*Forecasts* makes copies of the game. All of them have the same past, and other luck from today on. The screen shows the middle, and the band where nine
of each ten fall. With a change, each copy lives twice, with it and without it: the difference is what the change does. A test runs a forecast of a year
and checks that what happened is inside it, nine times out of ten.

They are not promises. The copies assume that nobody else does what a person would do, and few of them see less than what may happen.

## Advisers

Ministers answer with numbers that the government knows. Each one has a link to the screen where it is. A question of another ministry goes to who takes
care of it. Asked about the future, an adviser gives a number that depends on skill, and six months later the game says who was right.

The words come from templates. In *Settings*, somebody who runs a language model in the same computer can let it rewrite the answers:
[ADR 0019](adr/0019-text-behind-an-interface.md) says what it can never do.

## A diplomat

One country at a time, four kinds of mission. Each one says its chance before it begins, and changes the trust between the two countries.

## What one world lived

Seed 1, twelve years without a player, 190 countries:

| In a year | From | To |
|---|---|---|
| Technologies mastered, all countries | 102 | 208 |
| Sectors that changed their jobs | 44 | 112 |
| Large floods | 19 | 37 |
| Heat waves | 22 | 33 |
| Countries in drought | 35 | 50 |
| Falls of a fifth of an index | 4 | 19 |

The world warmed from 1.42 to 1.68 °C. Brazil went on clearing 11 to 12 thousand km² a year, with nobody changing the rules.

## Limits of today

- Municipalities have no river and no slope of their own: a danger belongs to a region.
- Companies of the world that are not the player's do not buy one another's shares.
- Insurers and pension funds are kinds of fund, and not companies with clients.
- Generated text works only with a model in the same computer.

## Checking it

```bash
cargo run --release -p sp-engine --example progress -- 1 12
cargo test -p sp-engine --test horizon
```
