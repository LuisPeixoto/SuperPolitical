# Institutions guide

Who looks at who has power, since phase 9: courts, cases, press, the social network, groups that push, bodies linked to ministries and intelligence. The
code is in `crates/sp-institutions`, and the texts and numbers in `data/institutions/`.

## From an act to a verdict

1. **Temptation.** Ambition, little honesty and courts that do not work lead somebody to one of twelve forms of corruption. It leaves a trail.
2. **Somebody finds it.** Each month six watchers look. Good courts, a free press and an inquiry of the parliament find more.
3. **The case** goes through six steps. Evidence adds up; a case with too little is closed.
4. **What it costs.** Trust, allies and support from the first day. Ministers usually leave when they are charged. A conviction takes the office and the
   right to run for eight years, and brings a fine and sometimes prison. A large case can close doors abroad.

[ADR 0018](adr/0018-secrets-leave-a-trail.md) says why the player has the same chance as anybody else.

## What the player can do

| Action | What it does |
|---|---|
| Cooperate | People trust more, allies with something to hide trust less |
| Defend in public | Ministers are more loyal, people are not |
| Try to bury it | May work. If it is found, there is a second case, and it is yours |
| Take a gift, promise for money, buy support | It helps now, and leaves a trail |
| Challenge a law | The highest court decides. Decrees fall more, and what was said before weighs |
| Name a judge | Among three. Somebody who only helps you costs independence |

## The end of a government

A third of the members opens an inquiry. Half of them can ask for the end, and then there is a day for the vote. Parties decide by how close they are, how
many approve the government and how much the cases weigh.

## The press

Each country has five outlets, with an owner, ideas, readers and credibility. The closer a government is to what they believe, the better they tell it. Who
is always for or always against is believed less. *Press and networks* shows the same fact in three of them.

## The network

Strangers write about what happens, with or without you. Your posts have a format, a tone and a subject. Speaking well of what goes badly is worse than
silence, attacks excite and get twisted, and many posts in a row tire people. A rumour grows while nobody answers: denying it is fast and depends on
trust, and a serious check takes nine days and works.

## Groups

Ten kinds of group push every bill in every parliament, by the size of what they speak for. The ones of your country ask to be received, want a law to
move, and offer something. They remember promises.

## Linked bodies

Regulators and foundations have terms that nobody cuts. Autarchies, state companies and security forces change with the government. Somebody close to you
pleases allies and works worse, and the ministry follows.

## Intelligence

Reports arrive once in a month, each with how sure it is. Looking abroad has a price and a chance, and being found is a diplomatic crisis. The same money
protects ministries, votes, power and banks. Watching the opposition is a crime.

## Limits of today

- Money that is stolen was already spent by the state: it changes hands inside the families of the country, and a fine is not added to the treasury.
- The courts of elections, work and crime have queues and no cases of their own.
- Regions and towns are looked at only through who governs them.
- Outside the country of the player, agencies and reports are not kept one by one.

## Checking it

```bash
cargo run --release -p sp-engine --example institutions -- 1 10
cargo test -p sp-engine --test institutions
```

The first one lives ten years without a player and counts scandals, cases, votes and spies. The second one proves that a scandal is born, found and brings
somebody down with no script, and that the player is found as anybody else.
