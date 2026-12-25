# 0010. The shapes of the map cross once, as numbers

**Status:** accepted, phase 3. It replaces the vector tiles in PMTiles that requirement ARQ-06 asked for.

## Situation

The requirement chose vector tiles because a map of the world does not usually fit in one download. This one never leaves the computer, and what
it draws is small: the outline of the regions, the borders between them and one point for each place.

## Decision

- `data/shapes.pack` (3.2 MB) has the outlines and the borders, each border once and with the regions of both sides. The engine sends it to the
  interface in one binary answer, and the places in another.
- MapLibre receives the outlines as a source in memory and cuts its own tiles from it, in its worker. The places are the layer of
  [ADR 0009](0009-map.md), sorted by area.
- Colours are not in the shapes. A layer is one number for each region or municipality, asked again when the month changes.
- The relief is one picture in the projection of the map (`design/map/relief.jpg`), made by `apps/desktop/scripts/relief.mjs`. It fades from close.

## Why not PMTiles

- Tiles would need a second program to build them, a protocol to read them inside the app and a file for each zoom of the same lines.
- A region has to be painted whole when its value changes. With tiles it is cut into pieces that have to be matched again.

## What was measured

In the app itself, from the planet to Campos dos Goytacazes while the days pass, and then a year or more of observer mode.

| Computer | Webview | First map | Frames per second on the way | In observer mode |
|---|---|---|---|---|
| Mac with an AMD RX 6600 XT | WKWebView | 0.8 s | 110 to 169 | 186 for thirty years, the longest frame took 41 ms |
| Windows of the pipeline, **no graphics card** | WebView2 | 1.7 s | 40 to 61 | 60 |
| Linux of the pipeline, **no graphics card** | WebKitGTK | 2.3 s | 6 to 15 | 18 |

Linux with a graphics card was not measured ([#25](https://github.com/LuisPeixoto/SuperPolitical/issues/25)).

## What would change this decision

Outlines of the 100,904 municipalities, roads or rivers in detail. They would not fit in one answer, and then tiles come back.

## Cost

About 3 MB in memory more than with tiles. The outline is simplified to about 500 metres, which can be seen from the closest zoom.
