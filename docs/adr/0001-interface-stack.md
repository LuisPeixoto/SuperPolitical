# 0001. Svelte 5, with styles in each component and values only from tokens

**Status:** accepted, phase 1.

## Situation

The interface has seventy dense screens with numbers that change every simulated day. It must follow a design reference strictly, and run in
three webviews.

## Decision

- **Svelte 5 with TypeScript and Vite.** Updates touch only what changed, the output is small, and the maintainer already works with it.
- **Plain CSS inside each component**, with variables written from `design/tokens.json`. No utility framework.
- `tools/check-ui.mjs` fails the build on a colour, size, space, radius or duration that is not a token, and on a sentence outside the
  catalogues.

## Why not a utility framework

The reference has its own scale (13, 13.5, 14, 14.5 px; spaces of 6, 10, 14, 18). A utility framework would have to be reconfigured until
nothing of its own scale was left, and arbitrary values would still slip in through brackets. With variables, the lint reads plain CSS.

## Cost

Class names are written by hand, and shared patterns must become components instead of copied classes. That is what the kit is for.
