# 0002. Charts drawn by our own components

**Status:** accepted, phase 1.

## Situation

The reference has twelve kinds of chart and some no library offers as drawn here: the half circle of seats, the fan of scenarios inside a
line, the ideology map. They must follow the tokens, the palettes and the text size, and be readable by a screen reader.

## Decision

Each chart is a small Svelte component that receives data and draws SVG. The geometry lives in plain functions with tests. Every chart has a
sentence that says what it shows.

## Cost

We maintain axes and scales ourselves. Series longer than a few thousand points will need canvas; that is measured when the first one
appears (phase 4), behind the same component.
