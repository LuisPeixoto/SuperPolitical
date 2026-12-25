# Phase 1: Design system (v0.1.0)

> **Done** on 25 December 2026. What was delivered differently from the plan:
>
> - The gallery is in every build, not only in development ones, until there is a world to show in phase 3.
> - Sliders keep the native element, for the keyboard and screen readers, and only its drawing is ours. The select is fully ours.
> - Pictures are compared in one browser. In the real webviews of the three systems the app measures its layout instead
>   ([ADR 0004](../adr/0004-the-app-measures-itself.md)).
> - The installers are built by the pipeline. The one for macOS was opened from the download, and a build of the same code ran with the network
>   off. On Windows and Linux nobody did it by hand yet ([#22](https://github.com/LuisPeixoto/SuperPolitical/issues/22)).

**Goal.** The visual language of the game exists as code, runs inside the desktop app on Windows, macOS and Linux, and is
proven equal to the reference screens. From here on nobody draws a button: every screen is assembled from this kit.

**Why first.** Seventy screens share the same few parts. Building the parts once, with tests, is what keeps the last screen
as faithful as the first.

**Depends on.** Nothing. The reference is [`design/`](../../design/README.md), and the rule is the
[design system contract](../design-system.md).

## What ships

### Foundations

| Part | What it is | Reference |
|---|---|---|
| Tokens | Colours, type, space, radii, sizes and motion generated from `design/tokens.json` into CSS variables, TypeScript constants and the Rust window background | [Colour and type](../../design/boards/color-and-type.webp) |
| Font | Schibsted Grotesk bundled in full (Latin and Latin Extended), never fetched from the internet, with tabular figures for numbers that change | `design/fonts/` |
| Symbol | The arc of seats in two sizes (three rings, and two rings below 32 px), app icons for the three systems | [Symbol](../../design/boards/symbol.webp) |
| Icons | The 31 icons as one component; the dot takes the accent when the item is current | [Icons](../../design/boards/icons.webp) |
| Portraits | Every character has a face. The component shows a portrait by size with a real text alternative, and a drawn placeholder while it loads | `design/portraits/` |
| Text and languages | One catalogue per language (`pt-BR` first, `en` beside it), and one formatter for dates, numbers, money and percentages | [Settings](../../design/screens/settings.webp) |

### Components

| Group | Components | See them in |
|---|---|---|
| Actions | Button (primary, secondary, quiet, destructive; three heights), link button, icon button, chip (single and multiple choice), segmented speed control | [Components](../../design/boards/components.webp), [World](../../design/screens/world.webp) |
| Fields | Text, text area, search, select, slider with value, switch, stepper | [Laws](../../design/screens/laws.webp), [Create character](../../design/screens/create-character.webp), [Settings](../../design/screens/settings.webp) |
| Surfaces | Card, side panel, panel floating over the map, decision card, choice card, dialog, sheet, tooltip, toast, menu | [Crisis room](../../design/screens/crisis-room.webp), [Debate](../../design/screens/debate.webp) |
| Text blocks | Screen title with figures at the right, card title with note, figure with change, label and value list, tag, legend, data origin tag | [Indicator](../../design/screens/indicator.webp) |
| Lists | Table (sortable, sticky header, thousands of rows without slowing down), item row, person row, event row, message bubble | [Companies](../../design/screens/companies.webp), [Advisors](../../design/screens/advisors.webp) |
| People | Portrait, portrait card, face with ring, network of relationships | [Cabinet](../../design/screens/cabinet.webp), [Dossier](../../design/screens/dossier.webp) |
| Progress | Bar, segmented bar, meter with text, steps of a process, timeline, chain of causes | [World history](../../design/screens/world-history.webp), [My decisions](../../design/screens/my-decisions.webp) |
| Charts | Line, line with band, fan of scenarios, bars, population pyramid, ring, treemap, radar, scatter, small trend line | [Forecasts](../../design/screens/forecasts.webp), [Society](../../design/screens/society.webp), [Reports](../../design/screens/reports.webp) |
| Politics | Half circle of seats, ideology map, technology tree, vote bar | [Floor vote](../../design/screens/floor-vote.webp), [Parties](../../design/screens/parties.webp), [Science](../../design/screens/science-technology.webp) |
| Map dressing | Pin, legend, layer bar, place label, floating title | [Country](../../design/screens/country.webp) |
| States | Empty, loading, error with a way out, disabled, stale data | Not in the reference: designed in this phase and added to `design/` first |

### Shell

The frame of every screen: header with the player, the live figures, the date, the speed control and the advance button; the
submenu strip; the rail with twelve areas; the content area. It follows the reference at 1920 × 1080 and adapts down to
1280 × 720 and up to ultrawide and 4K, with nothing cut or overlapping. A title-bar strategy per system is decided in an ADR.

### Gallery

A screen inside the app (development builds) that shows every token, icon and component in every state. It is what the tests
photograph and what a contributor opens first.

<!-- plan:start -->
## Screens

2 new, 0 that grow. Each one follows its picture in `design/screens/`.

| Screen |  | Delivers in this phase | Requirements |
|---|---|---|---|
| [Screen map](../../design/screens/screen-map.webp) | New | The index of the reference screens; the component gallery links to it | n/a |
| [Settings](../../design/screens/settings.webp) | New | Language, text size, colour palettes, reduced motion and privacy, on the real shell | NF-13, NF-14, NF-16 |

## Requirements

| ID | Requirement |
|---|---|
| NF-13 | Accessibility: keyboard, text scale and palettes safe for colour blindness |
| NF-14 | Languages: Portuguese in V1, with texts ready for translation |
| NF-15 | Offline: the solo game works fully without internet |
| NF-16 | Privacy: no data leaves the computer without consent |
<!-- plan:end -->

## Branches, in order

1. `chore/workspace`: Cargo workspace, `apps/desktop` with Tauri 2, Svelte 5, TypeScript and Vite, lint and format settings.
2. `ci/three-systems`: format, lint, tests, build and a launch check (the app opens, says it is ready and closes) on Windows, macOS and Linux.
3. `docs/adr-foundations`: decisions on the interface framework, the styling approach, chart drawing and the title bar.
4. `feat/tokens`: generator from `tokens.json`, and a lint that rejects any colour, size, radius or duration outside the tokens.
5. `feat/fonts-icons-symbol`: bundled font, icon component, symbol, app icons.
6. `feat/i18n`: catalogues, formatter, a check for missing keys and for text written inside components.
7. `feat/kit-actions-fields`
8. `feat/kit-surfaces`
9. `feat/kit-text-lists`
10. `feat/kit-people-progress`
11. `feat/kit-charts`
12. `feat/kit-politics-map`
13. `feat/kit-states`: the missing states, designed in the reference first.
14. `feat/shell`: header, submenu, rail, keyboard shortcuts, resizing.
15. `feat/gallery`
16. `feat/settings-reading`: the parts of Settings that already work: language, text size, palettes, motion, privacy.
17. `test/visual`: pictures of the gallery and of six rebuilt reference screens (World, Laws, Floor vote, Companies, Profile, Settings) compared with `design/screens`.
18. `test/accessibility`: keyboard paths, focus, names and roles, contrast in the three palettes.
19. `docs/design-system-guide` and `release/0.1.0`: installers for the three systems.

## Done when

- Six reference screens rebuilt only with the kit match their pictures at 1920 × 1080; every remaining difference is written down with its reason.
- The same screens show nothing cut, overlapping or scrolled by accident at 1280 × 720, 1440 × 900, 2560 × 1080 and 3840 × 2160.
- The token lint, the text lint and the visual comparison have each been seen failing on purpose.
- Everything can be operated by keyboard, with visible focus, and is named for screen readers.
- The app opens with the network off, on the three systems, from the installers.

## Risks

| Risk | Answer |
|---|---|
| The three webviews (WebView2, WKWebView, WebKitGTK) draw text and sliders differently | Custom-drawn slider and switch; pictures compared per system with their own tolerance; geometry checked by measuring elements, not pixels |
| The reference has no hover, focus, loading or error states | They are designed in the first weeks and added to `design/` before the code |
| Portuguese text is longer or shorter in other languages | The gallery has a mode that stretches every text by 40% |
