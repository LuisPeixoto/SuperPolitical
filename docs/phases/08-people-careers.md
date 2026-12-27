# Phase 8: People, families and careers (v1.0.0)

> **Done** on 26 December 2026. How it works is in the [people guide](../people-guide.md). What was delivered differently from the plan:
>
> - Families exist for who is in politics and around the player, not for the whole population.
> - The free world foresees two years, and not the ten of the picture: ten years twice would take almost a minute. The screen says it is two.
> - A journalist who investigates a scandal, cases and removal by a court arrive with justice and the press, in phase 9.
> - The pay is negotiated once in a year in the job, and not in the interview.

**Goal.** Characters become people. They remember, disagree, betray, raise children and leave a legacy, and the player can live a
whole life, in politics or out of it.

**Depends on.** Phase 7.

## What ships

- **Memory and relationships** that explain decisions; nobody acts on what they could not know.
- **Ministers and allies** who disagree, leak, break away and resign.
- **Families, heirs and influential groups**, with faces that resemble each other.
- **Biographies** written from what was lived.
- **The job market**: openings, résumé, interview, pay, promotion, dismissal, public exams, specialization, change of profession.
- **The end of a life**: a verdict of history, and the choice of going on as an heir, an ally or an observer.
- **Sandbox**, with every tool still respecting the accounts.

<!-- plan:start -->
## Screens

2 new, 4 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [Sandbox](../../design/screens/sandbox.webp) | New | Change countries, people, economy and events, with the accounts still closing | MOD-03 |
| [Legacy](../../design/screens/legacy.webp) | New | How history remembers you and who goes on: heir, ally or observer | PER-10 |
| [Cabinet](../../design/screens/cabinet.webp) | Grows | Ministers who disagree, leak, break away and resign | GOV-08 |
| [Politician dossier](../../design/screens/dossier.webp) | Grows | Biography generated from the life lived, family and what the person wants now | PER-04 |
| [Your character](../../design/screens/profile.webp) | Grows | Family, heirs and influential groups | PER-05 |
| [Work and career](../../design/screens/career.webp) | Grows | Openings, résumé, interview, salary, promotion, dismissal, exams and specialization | PER-08, PER-12 |

## Requirements

| ID | Requirement |
|---|---|
| PER-04 | Every relevant character has a biography generated from what they lived in the game |
| PER-05 | Families, heirs and successors exist and can form influential groups |
| PER-08 | The job market has openings, résumé, interview, salary, promotion, dismissal and public service exams |
| PER-10 | When the character dies or retires, the player can go on as an heir, an ally or an observer |
| PER-12 | Characters change profession, specialize and build a professional reputation |
| GOV-08 | Ministers and allies can disagree, leak information, break away or resign |
| MOD-03 | Sandbox mode |
| SIM-07 | No agent uses information it could not know |

## Content to cover

The items of the original idea this phase answers for. When a requirement summarizes, this list is what counts.

| List | Items | For |
|---|---|---|
| Falls and returns | Investigations and cases, impeachment or removal, electoral defeat and return, retirement, international offices | PER-10 |
| Running the team | Appoint, choose by skill or influence, dismiss, share responsibilities, set budgets, follow performance, investigate irregularities, manage internal disputes, create, merge or close ministries | GOV-08 |
| Professions | Medicine, engineering, law, technology, education, management, economics, agriculture, industry, commerce, communication, security, politics, diplomacy, research | PER-08 |
| Looking for a job | Write a résumé, record experience, search openings, apply, interview, be hired, receive offers, negotiate pay, take public exams, work in the public sector | PER-08 |
| Growing | Resign, be dismissed, be promoted, change profession, specialize, open a company, build a professional reputation | PER-08, PER-12 |
| What drives progress | Skill, reputation, relationships, opportunity, political context | PER-12 |
| Limited knowledge | Reports with variable reliability; the government does not know everything that happens | SIM-07 |
| Agents | Politician, voter, business person, worker, journalist, diplomat, military, government, central bank, institution: each with goals, limits, information, preferences and the power to decide | PER-08 |
| Behaviours used as test cases | A minister disagrees with the president; a mayor is pressed by local business; a deputy changes position; a business person invests abroad; a journalist investigates a scandal; a party replaces its leader; a president proposes an alliance; a voter changes their mind | SIM-07 |
| Sandbox | Control countries, governments, laws, economies and events | MOD-03 |
| A history of its own until 2050 | Brazil as a power, a new economic bloc, a Brazilian company as world leader, regime changes, new borders, new technologies, new generations of politicians: examples of what can arise | PER-05 |
| Biography | Birth, education, family, work history, political career, wealth, relationships, achievements, scandals, investigations, terms, electoral history, legacy | PER-04 |
| Genealogy | Children, heirs, successors, influential families | PER-05 |
<!-- plan:end -->

## Branches, in order

1. `feat/memory`, 2. `feat/limited-knowledge`, 3. `feat/loyalty-dissent`, 4. `feat/families`, 5. `feat/biographies`, 6. `feat/job-market`, 7. `feat/specialization`
8. `feat/succession`, 9. `feat/sandbox-tools`, 10. Screens: `feat/profile-dossier-2`, `feat/career-screen`, `feat/legacy-screen`, `feat/sandbox-screen`
11. `docs/people-guide`, 12. `release/0.8.0`

## Done when

- The biography of a character explains their main decisions, and each sentence links to an event.
- Two seeds give different generations of politicians by 2050.
- A game goes on for three generations without breaking.

## Risks

| Risk | Answer |
|---|---|
| Memory grows without limit | Memories fade and merge; the size of a 30-year game stays under 500 MB, checked every night |
