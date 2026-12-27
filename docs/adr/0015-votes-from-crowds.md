# 0015. A vote is counted from crowds, and luck is added at the end

**Status:** accepted, phase 6.

## Situation

An election has to be explained (why did I lose?), be the same on every computer, and be counted in 5,571 municipalities of Brazil or in 195
countries without stopping the game. One agent for each voter is impossible, and a coin for each office says nothing.

## Decision

- Voters are the eight crowds of the society (requirement SOC-04) in each place. Each crowd has ideas, and each region moves them a little.
- A candidate has **points** in a crowd: how close the ideas are, how life is going for who answers for the government, how known the name is, and
  what the campaign did. A hundred points double the votes. The votes a party brings by itself multiply that.
- Those four numbers are kept apart, so the screen can say which one weighed.
- What is above has no luck. On the day of the vote, luck is added for each candidate, region and town, from the seed.
- Every country has a race for its head with candidates by region. The country of the player is counted town by town. Other governors and mayors
  are still decided by how people live there, except the ones of the region and the town of the player.
- The rules that turn votes into offices and seats are data (`data/government/systems.json`), and the arithmetic is tested against two real votes:
  the Netherlands in 2023 and the senate of Uruguay in 2019.

## Cost

Crowds have no memory of who they voted for. Tactical voting does not exist. A poll and a vote use the same function, so a poll is only wrong by its
sample and by who pays for it.
