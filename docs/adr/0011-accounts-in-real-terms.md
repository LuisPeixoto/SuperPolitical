# 0011. Accounts by what money buys, with prices apart

**Status:** accepted, phase 4.

## Situation

Every expense has to be the income of somebody (SIM-12), in whole numbers, for 250 countries during decades. Some of them have prices that double
in a year, and a few would need more digits than a number has.

## Decision

- Each country has one book in double entry. Amounts are cents of a dollar of the first day, by what it buys at home.
- Prices are an index beside the book. Every month they take away a part of the money and of the debts written in the old prices, on both sides, so
  the book stays closed.
- Interest is paid as people see it, and the part that only makes up for prices is not counted as income.
- What is bought abroad is written twice: in dollars, which have to be zero for the whole world, and by what it buys at home.
- The interface shows the currency of the country at the prices of the day. The engine does that sum, and never the screen.

## Why not amounts in each currency

With prices that run, amounts grow until they do not fit. Then every rule needs to know which day an amount is from.

## Cost

"Nominal" values are worked out when somebody asks. A currency that loses three zeros changes only the index.
