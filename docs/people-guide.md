# People guide

What people remember, whom they are related to, how they work and what stays of a life, since phase 8. The code is in `crates/sp-lives`, the free world is
in `crates/sp-engine/src/sandbox.rs`, and professions, questions and courses are in `data/people/work.json`.

## What people remember

| It brings closer | It drives away |
|---|---|
| Being named, being helped, running together, a kept promise, a good talk, family | Being dismissed, a broken promise, losing votes to somebody, a refused request, being spoken against, being investigated |

Every memory has the event it came from and fades with the years. The sum of what a person remembers about another is how they feel, and it weighs in the
loyalty of a minister, in the bond of a party and in who accepts to talk.

## Ministers and allies

Loyalty follows memory, ideas, how the government goes and ambition. When it is low, in this order:

1. The minister **disagrees** in public, which costs support.
2. What is said behind closed doors **leaks**. Nobody says who did it.
3. The minister **leaves**, or takes the party out of the government.

## Families

Who enters politics has a family: a partner, children, parents. Children take the looks, the ideas and the name. At about thirty some of them enter
politics with the name of the family, and it helps them. Families with offices, leaders and companies gather **weight**, and your profile shows the six
heaviest of the country.

Your own family gets close with time and far with work. A family that never sees you takes energy.

## What you know about somebody

A dossier has facts, and each one is *doubtful*, *probable* or *confirmed*. A doubtful one may be false.

| Action | What it does |
|---|---|
| Arrange a talk | They know you better, and you know them better. Once in a while |
| Offer a deal | Costs political strength, and is remembered |
| Investigate | Shows a lot. The person may find out, and does not forget |
| Follow | A little more every month |

## Work

- **Openings** change every month: most of your trade, and some of another. Who has a name and contacts is called without asking.
- **Interview**: some days later, one question. The answer counts with the skill it shows.
- **Performance** follows skill, energy and how high the job is. Two good years may bring a promotion, and a very bad one takes the job.
- **A raise** can be asked once in a year.
- **Public exam**: April and October. What counts is how ready you are.
- **Courses** make one skill better, or give the next degree.
- **Your own company** pays what the country, your name and luck let it.

Who governs cannot have another job. After an office, there are six months without working for companies.

## The end of a life

A life ends by death or because you retire. The verdict, from 0 to 100, comes from numbers: poverty, hunger and product by person between the first and
the last day in office, laws that still hold, votes won and lost, years, and the name in the trade. Then somebody goes on:

| Who | What they take |
|---|---|
| A child or the partner | The family name, 62% of who knows you and 85% of the savings |
| An ally | 38% of who knows you |
| Nobody | You watch the world |

## A free world

It is chosen when a game is made. Ten tools change countries, borders, people, the economy, disasters, conflicts, technology, regimes, laws and money.
The rules go on from there, and the accounts close: money that appears is written as created by you. [ADR 0017](adr/0017-memory-explains-people.md) says
how the change is foreseen and undone.

## Limits of today

- Only people in politics and around the player have a family. The others are in the groups of the population.
- Investigations find what somebody wants and whom they are with. Crimes, cases and courts come in phase 9.
- A border that moves by hand follows the same limits as one that moves in a war: the statistics stay in the country where they began.

## Checking it

```bash
cargo test -p sp-engine --test lives
cargo test -p sp-session --test lives
```

The first one lives three generations in one game, compares two seeds, and checks that ministers who are treated badly leave. The second one does what the
screens do, from the first job to the heir, and changes and undoes a free world.
