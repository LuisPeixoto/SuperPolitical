# 0013. A game of the version before becomes one of this version

**Status:** accepted, phase 4. It changes what the engine guide said until 0.3.0, when older games were refused.

## Situation

Requirement NF-12: a new version opens the games of the one before. Version 0.3.0 had no economy, and other real data.

## Decision

- The first time it opens, the game becomes one of this version. Its old file stays beside it, with `-0.3.0` at the end of the name.
- People, offices, population and the record go on from the same day. The economy and the society start on that day, from the published data and the
  people who live there then.
- Days from before cannot be lived again, because they had other rules. Their record can still be read.
- A real game made by the older version is in the tests, and has to open, live a year and verify.

## Cost

Each version that changes the format brings one reader for the format before. A jump of two versions passes through both.
