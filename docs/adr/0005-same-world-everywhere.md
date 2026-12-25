# 0005. The same seed gives the same world, on any computer

**Status:** accepted, phase 2.

## Situation

SIM-11 and NF-08 ask for the same game on Windows, macOS and Linux with the same seed. Three things break that: floating point that rounds
differently, results that depend on which thread finishes first, and one random generator shared by everybody.

## Decision

- **No floating point in the engine.** Counts and money are integers (`Money` is in cents, 64 bits). Rates are fixed point. The import of the
  data also uses only integers, so the package is the same wherever it is built.
- **A total is divided with the largest-remainder method**, so the parts always add up to it. Ties go to the lower index.
- **Randomness without state.** A generator is made on the spot from the seed, the system, the entity and the day. Nobody's draws depend on
  what others drew, or on order.
- **Parallel work writes only its own piece** and hands its events back in the order of the pieces, never in the order they finish.
- **A fingerprint** (SHA-256 of the encoded state) says in one line whether two worlds are the same. The pipeline compares it between systems.

## Cost

Formulas are written with care for overflow and rounding. Statistics that need logarithms or exponentials will use tables or our own integer
functions, never the ones of the platform.
