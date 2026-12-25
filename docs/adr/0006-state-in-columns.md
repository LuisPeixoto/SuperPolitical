# 0006. The state lives in columns, with numbers for names

**Status:** accepted, phase 2.

## Situation

The world has about 240,000 localities, tens of thousands of municipalities and 60 population groups in each. A day has to pass in 100 ms.

## Decision

- Entities are numbers (`CountryId`, `RegionId`, `MunicipalityId`, `LocalityId`, `PersonId`), dense and starting at zero.
- Each fact is a column: one array with one position per entity. Entities are sorted so that what belongs to a country, a region or a
  municipality is a continuous range.
- What never changes in a game (names, places, starting values) is the **geography**, loaded once from the data package and shared. What changes
  is the **state**, which is what saves and fingerprints cover.
- Systems read what they need and write their own columns. They tell the others what happened through **events**, never by calling them.
- A day runs the systems in a fixed order. Inside a system the municipalities are divided in pieces and spread over the threads.

## Cost

There is no object "city" with everything inside; a panel gathers its data from several columns. Removing an entity in the middle is not
possible, so what ends is marked as ended.
