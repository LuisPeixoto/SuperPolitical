# Elections guide

How somebody gets an office, keeps it or loses it, since phase 6. The code is in `crates/sp-elections`, the arithmetic of seats in
`crates/sp-politics/src/system.rs`, and the texts and numbers in `data/elections/` and `data/government/systems.json`.

## Why somebody votes

Each crowd of each place gives **points** to each candidate. A hundred points double the votes.

| What | From |
|---|---|
| Ideas | Distance between candidate and crowd on two lines: state to market, and liberal to traditional. Each region thinks a little differently |
| Life | How content the crowd is, for who governs or may be blamed for it. Who is outside gains when life is worse |
| Name | How many know the candidate there |
| Campaign | Visits, money, promises, tone, debates and what was said to the press |

The share a party has by itself multiplies the result. Turnout depends on the country, on the crowd and on trust. Without trust, more people stay at
home or vote for nobody. [ADR 0015](adr/0015-votes-from-crowds.md) says why it is like this.

## From the first day to the last one

| When | What happens |
|---|---|
| 160 days before | Candidates are known. Heads of parties run for the country. Until 12 days before, the player can still enter |
| Every week | Three institutes and the own one ask people. Each poll has a sample, a margin and sometimes a side |
| 45, 21 and 4 days before | Debates, when the office governs a place |
| The day | The count. With two rounds, the first two go on some weeks later |
| Until the first day of the term | Transition: names for the team, up to three laws first |

## Rules of each country

`systems.json` has 78 countries: two rounds, two rounds with 40%, most votes, electoral college, or the seats of the parliament; and houses by lists,
by districts or both. A country without a line has two rounds and lists with a threshold of 3%. It was compiled from general knowledge, and small rules
are not there: reserved seats, alliances by region, or runoffs of parliaments.

## The career

- **Reputation** is counted in each region and in the town, from 0 to 100. A party chooses who is known enough, or who has its trust.
- **Lists**: for a council, an assembly or a parliament, people vote for the party, and the player has to be among the first names of it.
- **Party**: join, change, lead, or found one with signatures. A founded party takes part of the seats of the old one.
- **Money**: a party, people, allies and companies give. What the law forbids can be found, and then it costs twice and takes votes.
- **Losing** is a page of its own, with ways to go on. A very close vote can be counted again.

## Movements

Twelve causes grow when something is missing: a service, work, trust, or prices that rise. A strong one fills the streets, stops work, or turns
radical when nobody trusts the institutions. The law that answers it takes away more than half of its strength. The player can speak, talk, give,
lead, create one, or call people to the streets, with or without an office.

## Limits of today

- Only the country, the region and the town of the player have candidates with names below the head of each country.
- A federation of parties exists in the arithmetic and has no screen.
- Referendums and primaries do not exist.
- The questions and the answers of debates are ready texts, the same in every country.

## See it move

```bash
cargo test -p sp-politics
cargo test -p sp-engine --test elections
```

The second one lets five countries vote by their own rules, and takes somebody from the council of a city to the head of the country.
