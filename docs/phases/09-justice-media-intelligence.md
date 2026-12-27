# Phase 9: Justice, media and intelligence (v1.0.0)

> **Done** on 26 December 2026. How it works is in the [institutions guide](../institutions-guide.md). What was delivered differently from the plan:
>
> - The electoral, labour and criminal courts have their own queues and share the cases of corruption. They do not judge disputes between ordinary people.
> - Fraud in a vote is looked for when who lost asks for it, and a recount is a single count.
> - Posts are chosen by format, tone and subject, and the game writes the words: free text would have no effect that could be explained.
> - Agencies and reports of intelligence exist one by one only in the country of the player.

**Goal.** Secrets exist and come out. A scandal is born from an act, leaves evidence, is found by someone with a reason to look, and
brings somebody down, with no script.

**Depends on.** Phase 8 (motives and limited knowledge).

## What ships

- **Institutions**: courts, prosecutors, police, audit courts, public defenders and prisons with roles of their own; precedents; rights that limit the government.
- **Corruption** in twelve forms, as actions with evidence and risk for whoever takes part.
- **Inquiries, impeachment, removal, prison, repayment and international sanctions**.
- **Contested elections**, recounts and fraud.
- **Outlets** with a line, owners and credibility; the same fact told in different ways; reporters who dig.
- **The social network**: posts, comments, live video, trends, rumours and fact checking, with fictional users who react alone.
- **Lobby** by ten kinds of group.
- **Intelligence** with confidence and mistakes, operations abroad, counterintelligence and cyber defence, always abstract.
- **Regulators and state companies** as institutions.

<!-- plan:start -->
## Screens

4 new, 5 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [Fall from office](../../design/screens/fall-from-office.webp) | Grows | Impeachment, removal, fines and prison | LEI-11 |
| [Ministries](../../design/screens/ministry.webp) | Grows | Regulators, autarchies and state companies with their own leadership | GOV-09 |
| [Justice and investigations](../../design/screens/justice.webp) | New | Investigations, evidence, courts, precedents, inquiries, impeachment and rights | LEI-06, LEI-07, LEI-08, LEI-09, LEI-10, LEI-13, LEI-14, LEI-15 |
| [Lobby and influence](../../design/screens/lobby.webp) | New | Pressure groups, what they want, what they offer and the ethical limits | MID-08 |
| [Election night](../../design/screens/election-night.webp) | Grows | Contests, recounts and fraud investigations | ELE-10 |
| [Press and networks](../../design/screens/press.webp) | Grows | Outlets with a line and interests, the same fact told in different ways, investigative reporters | MID-02, MID-03, MID-04 |
| [Your social network](../../design/screens/social-network.webp) | New | Posts, comments, live video, photos, trends, supporters, critics and rumours | MID-05, MID-06, MID-09 |
| [Press conference](../../design/screens/press-conference.webp) | Grows | Effect of each answer on opinion, reputation and agenda | MID-07 |
| [Intelligence](../../design/screens/intelligence.webp) | New | Reports with confidence, operations abroad, counterintelligence and cyber defence | DEF-07, DEF-11, DEF-12, DEF-13 |

## Requirements

| ID | Requirement |
|---|---|
| ELE-10 | Results can be contested, recounted or investigated for fraud |
| GOV-09 | State companies, autarchies and regulators work as institutions of their own |
| LEI-06 | Illegal acts, or acts beyond an office's powers, can be contested and annulled |
| LEI-07 | Courts, prosecutors and the investigative police run investigations, cases, appeals and trials |
| LEI-08 | Court precedents affect later decisions |
| LEI-09 | Corruption includes embezzlement, overbilling, rigged tenders, nepotism, slush funds and buying support |
| LEI-10 | Illegal acts leave evidence that the press, audit courts, inquiries and the police can find |
| LEI-11 | Consequences include fines, loss of allies, removal, impeachment and prison |
| LEI-13 | Corruption also includes money laundering, influence peddling, favouring companies, conflicts of interest and embezzlement in state companies |
| LEI-14 | Scandals can lead to repayment, institutional crisis and international sanctions |
| LEI-15 | The electoral, labour and criminal courts, public defenders and prisons have their own roles, and fundamental rights limit the government |
| DEF-07 | Intelligence services produce reports with a degree of confidence, which can be wrong |
| DEF-11 | Espionage abroad has a target, a cost, a chance of success and a diplomatic crisis if found |
| DEF-12 | Counterintelligence protects information and can detect foreign agents and leaks |
| DEF-13 | Cyber attacks and defences reach governments, companies and infrastructure, in an abstract form |
| MID-02 | Outlets have an editorial line, audience, credibility and interests |
| MID-03 | The same fact can be reported differently by different outlets |
| MID-04 | Journalists investigate and can reveal scandals |
| MID-05 | The social network allows posting, commenting, sharing, following, replying and going live |
| MID-06 | Fictional users react to facts without depending on the player |
| MID-07 | Repercussion in networks and press changes opinion, reputation and the political agenda |
| MID-08 | Companies, unions, banks and organizations lobby for their own interests |
| MID-09 | The social network has photos, videos, hashtags and trends created by the subjects of the game |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Falls and returns | Investigations and cases, impeachment or removal, electoral defeat and return, retirement, international offices | LEI-11 |
| Integrity | Recount, contest, oversight, fraud, investigation, government transition | ELE-10 |
| Bodies | Regulators, state companies, autarchies, foundations, government agencies, security forces | GOV-09 |
| Other powers and control | Legislature, judiciary, audit courts | LEI-07, LEI-10 |
| Practices | Embezzlement, overbilling, rigged tenders, nepotism, influence peddling, irregular campaign finance, money laundering, slush funds, buying political support, favouring companies, conflicts of interest, corruption in state companies | LEI-09, LEI-13 |
| Oversight | Investigative police, prosecutors, judiciary, audit courts, comptrollers, investigative press, parliamentary inquiries | LEI-07, LEI-10 |
| Consequences | Loss of popularity and allies, investigations, cases, fines and repayment, prison, removal, impeachment, institutional crisis, international sanctions | LEI-11, LEI-14 |
| The player's stance | Ethical, negligent or corrupt, always with risks and consequences | LEI-10, LEI-11 |
| Press | Newspapers, magazines, television, radio, portals, journalists, columnists, influencers, news agencies, independent outlets | MID-02, MID-04 |
| Outlet data | Editorial line, audience, credibility, economic interests, political position | MID-02, MID-03 |
| Social network | Post, send photos and videos, make statements, share news, comment, like, follow politicians, follow trends, create hashtags, receive criticism, answer opponents, go live | MID-05, MID-09 |
| Example reactions | A tax rise causes protests online; a presidential statement echoes abroad; an accusation causes a political crisis | MID-06, MID-07 |
| Institutions | Each country's constitution, separation of powers, courts, supreme court, electoral, labour and criminal courts, prosecutors, public defenders, investigative police, prisons | LEI-07, LEI-15 |
| Procedures | Cases, investigations, appeals, trials, precedents, fundamental rights | LEI-07, LEI-08, LEI-15 |
| Limits of power | Legality, institutional powers, the possibility of contesting | LEI-06 |
| Analysis | National services, threat analysis, risk monitoring, assessment of foreign governments, strategic reports, economic intelligence, political stability | DEF-07 |
| Operations and protection | Espionage abroad, counterintelligence, institutional security, protection of information, cyber security | DEF-11, DEF-12, DEF-13 |
| Limited knowledge | Reports with variable reliability; the government does not know everything that happens | DEF-07 |
| Agents | Politician, voter, business person, worker, journalist, diplomat, military, government, central bank, institution: each with goals, limits, information, preferences and the power to decide | MID-04, LEI-07 |
| Lobby groups | Companies, unions, trade associations, environmental organizations, banks, industries, farming, international organizations, pressure groups | MID-08 |
<!-- plan:end -->

## Branches, in order

1. `feat/evidence`, 2. `feat/institutions`, 3. `feat/illicit-acts`, 4. `feat/inquiries-impeachment`, 5. `feat/precedents-rights`, 6. `feat/contested-elections`
7. `feat/outlets`, 8. `feat/investigative-press`, 9. `feat/social-network`, 10. `feat/opinion-effects`, 11. `feat/lobby`
12. `feat/regulators-state-companies`, 13. `feat/intelligence`, 14. `feat/cyber`
15. Screens: `feat/justice-screen`, `feat/media-screens`, `feat/lobby-screen`, `feat/intelligence-screen`
16. `docs/institutions-guide`, 17. `release/0.9.0`

## Done when

- In observer mode, a scandal is born, found and brings someone down with no script, and the chain of causes tells the whole story.
- The same act by the player and by an agent has the same chance of being found.
- Nothing in the game teaches how to commit a real crime or attack: acts are abstract, consequences are concrete.

## Risks

| Risk | Answer |
|---|---|
| Real people linked to fictional crimes | Only fictional characters can be investigated; imported scenarios with real names get a warning and the option to rename |
