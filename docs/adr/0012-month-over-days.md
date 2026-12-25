# 0012. The month is spread over days

**Status:** accepted, phase 4.

## Situation

Everything monthly used to fall on the first day of the month: money, services, moves, statistics and the save. That day took more than 100 ms, and a
screen that asked something then waited for all of it. The limit for a panel is 150 ms (NF-02).

## Decision

- Money happens on day 1, people on day 2, and each mayor decides two days after the fiscal year begins.
- Statistics are written on day 1, after the economy.
- Whoever asked something goes first, before the next day and before the copy for the save. A screen waits for one of them and never for both.

## What was measured

On a computer with 16 threads, the slowest day takes 41 ms in the version for players, and an average one 5 ms. The slowest panel of the test, while
days pass as fast as they can, fell from 209 ms to 25 ms.

## Cost

What people feel on day 2 comes from the money of day 1. A rule that needs both on the same day has to choose one.
