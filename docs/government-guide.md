# Government guide

How power works since phase 5: who decides, what a law changes and what stands in the way. The code is in `crates/sp-government`, the rules in
`data/government/`, and the reason for that is in [ADR 0014](adr/0014-rules-as-data.md).

## What is real and what is not

The **parties, ministers and laws of a game are fictional**. What is real is the shape: how many sit in each house of about 60 countries, when they
vote, and which majorities a law or an amendment needs. A country without a record gets a house by its population.

## A government

- The head forms a cabinet. A minister weighs **skill**, which makes the ministry work, against **the votes of a party**, which make laws pass.
- A party is inside or outside the government, and has a bond with it from 0 to 100. Ministries, works, conversations and the same ideas raise it;
  bad months and laws against its ideas lower it. A party that had enough leaves, and takes its votes.
- **Governability** is what is left of all that: the base in the lower house, how united it is, and how many approve the government.
- Each ministry has money, people, goals and a mark for its work. The mark moves the levers of its area up or down.

## A law

A law is a list of parameters. Each one moves **levers** (a tax, the reach of a service, the wage at the bottom) and the **mood of eight groups**.

| Stage | What can happen |
|---|---|
| Problem, draft, introduction, technical analysis | Time passes. The type of law says how much |
| Committees | Whoever is against can hold it; amendments make it softer and easier to approve |
| Negotiation | The player or the government talks to parties and offers works |
| Vote | Every member votes, in each house. A constitutional amendment needs three fifths |
| Approval, sanction or veto | The head signs or refuses. The houses can override |
| Regulation | It begins to count, and is felt little by little during the months of its delay |

**Why somebody votes** is never hidden. Each vote adds: how close the law is to the ideas of the party, the side the party is on, what the streets
want, and what was agreed. The screen of the vote shows the four numbers.

Decrees and provisional measures do not wait, but the first cannot do everything and the second ends if the parliament does not confirm it.

## Works, crises and levels

- A work goes through nine stages. It can be late, cost more or stop, with four ways out. What opens raises the service of the places around it, and
  wears out.
- A crisis is a decision with a date. Each option has a cost, a chance and a price in mood and trust. Without a decision, everybody loses.
- Regions and towns have their own laws and money. They negotiate debts, works and safety with the capital, and may refuse.

## The player and everybody else

There is one list of actions, in `act.rs`. Each action asks the same things: does the office have the power, is it this level, is there strength, is
there money. A refusal says which one failed. Governments without a player take the same laws through the same code.

**Strength** goes from 0 to 100, is spent by acting and comes back every month, faster with approval and a safe majority.

An office ends when somebody else takes it: a vote, a fall of the government or a death.

## My decisions

Each action records what was expected of one number and, some months later, what happened to it. Other things happened in the same months, so the
screen never says that the decision was the only cause.

## Limits of today

- Nobody can run for an office yet: that is phase 6. Until then a character may begin in one.
- Courts do not judge a law yet. The risk on the screen is the one of the rule, and is not drawn against anything (phase 9).
- Regional assemblies and town councils exist only where the player works. The others decide by the approval of who governs.
- Kinds of bodies other than ministries (agencies, state companies, foundations) count inside the ministry they answer to.
- Treaties are a type in the rules and have no law yet (phase 7).

## See it move

```bash
cargo test -p sp-government
cargo test -p sp-engine --test government
```

The second one lives eight years without a player and checks that laws pass and fail, works open and crises are decided. Then a president, a mayor, a
councillor and a governor use the same actions.
