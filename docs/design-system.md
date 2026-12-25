# Design system contract

Superpolitical has one design system and every screen follows it strictly. The reference lives in [`design/`](../design/README.md): the
tokens, the components, the icons and the picture of each screen. The app implements it in `apps/desktop/src/lib`: the kit in `ui/` and
`charts/`, the frame of every screen in `shell/`. Both can be seen live in the app: *Ver o design system* in the first window, or the address
`#/gallery/foundations`.

## The contract

1. **Look first.** Before building or changing a screen, open its picture in `design/screens/` and its line in [Screens](screens.md).
2. **Tokens only.** Colours, sizes, spaces, radii and durations come from [`design/tokens.json`](../design/tokens.json). A literal value in the
   app's code fails the build. An exception needs its reason in the lint's list.
3. **The kit only.** Screens are assembled from the components of the kit. A part that appears in the reference and not in the kit is added
   to the kit, not to the screen.
4. **Missing in the reference? Draw it there first.** New screens and states enter `design/` before the code.
5. **Missing in the game? Leave it out.** A part of a screen whose system does not exist yet is not shown and not filled with invented data.
   The [roadmap](roadmap.md) says when it comes.
6. **Done means compared.** The real app at 1920 × 1080 beside the picture, on the three systems, with every remaining difference listed under
   [Known differences](#known-differences).

## Principles

- **The map is the stage.** Whenever a subject has a place, the map takes the largest part of the screen and panels sit around it.
- **Every person has a face.** Whoever has a name on the screen has a portrait.
- **Orange is always you.** The accent marks the player: their action, country, person, party, seat and the current item. Nothing else is
  orange, so the player finds themselves in any chart, map or vote.
- **Dense, never crowded.** A lot of information, in few sizes, aligned, separated by thin lines and space. No shadow, no gradient, no glow.
- **Colour is never alone.** A state also has a word, a number or an icon.
- **Numbers open.** Any figure can show what it is made of and where it came from.
- **People first in the words.** Short sentences, everyday words, the consequence before the mechanism.

## Colour

| Token | Value | Use |
|---|---|---|
| `bg` | `#0C1B19` | The window; text on a solid accent or on ink |
| `panel` | `#11241F` | Header, rail, side panels, cards |
| `raised` | `#1D3A33` | Selected item, tracks of bars |
| `line` / `line-strong` | `#2A443D` / `#5C7A70` | Dividers and cards / buttons, chips and fields |
| `ink` / `body` / `muted` | `#E8EFE4` / `#C4D3CB` / `#9DB5AA` | Main text / explanations / labels and units |
| `you` | `#FF7A4D` | The player, and the main action |
| `positive` / `warning` / `critical` | `#7FB0A1` / `#E3C27A` / `#F08CA0` | Good or in favour / attention or against / bad or destructive |
| `party-1` / `party-2` / `party-3` | `#8FB4DB` / `#C7A3C9` / `#6F8F85` | Rivals and extra series |

The full list, with scales for maps and the colours reserved for illustrations, is in `tokens.json`. Text and accents pass 4.5:1 on the three
surfaces and the border of controls passes 3:1; `tools/check-design.mjs` measures it.

The theme is dark, with three palettes the player chooses in Settings: **standard**; **safe**, where the states stay apart for red-green
colour blindness (in the standard one, positive and critical look alike to those players); and **contrast**, with at least 7:1 for every text.
The same script measures the three, and simulates how the safe one looks with deuteranopia and protanopia.

## Type

Schibsted Grotesk in three weights: 400 for text, 600 for names and values in rows, 800 for titles and figures. Titles are tight (−.02em to
−.055em as they grow). Nothing is smaller than 13 px, except the rail (12.5 px). The tabular figures of the font are not used, because they
also widen commas and points; columns of numbers align by their right edge. The player can scale every text from 90% to 130%.

| Role | Size | Seen in |
|---|---|---|
| Screen title | 32 | [Laws](../design/screens/laws.webp) |
| Panel title / card title | 22 / 20 or 18 | [Relations](../design/screens/relations.webp) |
| Figure | 26 | [Society](../design/screens/society.webp) |
| Row name / text / detail / caption | 14.5 / 14 / 13.5 / 13 | [Cabinet](../design/screens/cabinet.webp) |
| Display | 46 to 84 | [Main menu](../design/screens/main-menu.webp), [Monthly summary](../design/screens/monthly-summary.webp) |

## Shape and layout

- Buttons, chips, tags and bars are pills. Cards have a radius of 18, panels over the map 16, fields 14.
- Header 66, submenu 42, rail 92. The content of a screen has 1828 × 972 at the reference size.
- Cards are 14 apart, with 16 × 18 inside. The page has 16 × 20 of margin.
- One main action per area, in orange, last at the right or at the bottom of the panel. Destructive actions have a critical border, never a fill.
- Below 1920 px, side panels shrink to their minimum, then charts lose detail, then cards go to fewer columns. Text never shrinks.

## Anatomy of a screen

| Kind | Structure | Examples |
|---|---|---|
| Map and panel | Map with floating title and legend, information at the right | [World](../design/screens/world.webp), [Conflict](../design/screens/conflict.webp) |
| Board | Title with figures at the right, cards in a grid | [Society](../design/screens/society.webp), [Companies](../design/screens/companies.webp) |
| Person at the centre | Large portrait, facts at the side | [Dossier](../design/screens/dossier.webp), [Central bank](../design/screens/central-bank.webp) |
| Conversation | Who speaks, what was said, the possible answers with their effects | [Debate](../design/screens/debate.webp), [Advisors](../design/screens/advisors.webp) |
| Moment | Full screen, large type, few choices | [Monthly summary](../design/screens/monthly-summary.webp), [Legacy](../design/screens/legacy.webp) |

## The kit

Screens import these and nothing else. Each file starts with a comment that says when to use it, and the gallery shows it in every state.

| Group | Components |
|---|---|
| Actions | `Button` (primary, secondary, soft, quiet, danger), `IconButton`, `Chips` (one choice), `ChipSet` (any number), `Segmented`, `Menu`, `Tooltip` |
| Fields | `TextField`, `SearchField`, `Select`, `Slider`, `Switch`, `Stepper`, `Swatches`, `PalettePreview` |
| Surfaces | `Card`, `Panel` (beside, or floating over a map), `DecisionCard`, `ChoiceCard`, `Dialog` (dialog or sheet), `Toaster` |
| Texts | `ScreenTitle`, `CardTitle`, `Figure`, `KeyValues`, `Tag`, `OriginTag`, `Legend` |
| Lists | `Table` (sorts, and draws only the rows in sight), `Rows`, `ItemRow`, `PersonRow`, `EventRow`, `Message` |
| People | `Portrait` (a drawn picture, or a face generated from numbers with `faceKey`), `PortraitCard`, `Network` |
| Progress | `Bar`, `Meter`, `SegmentedBar`, `Steps`, `Timeline`, `CauseChain` |
| Charts | `LineChart` (with a band or a fan of scenarios), `BarChart`, `Pyramid`, `Ring`, `Treemap`, `Radar`, `Scatter`, `Sparkline` |
| Politics | `Hemicycle`, `IdeologyMap`, `TechTree` |
| Map | `Pin`, `PlaceLabel`, `LayerBar` |
| States | `Loading`, `EmptyState`, `ErrorState`, `StaleNote` |
| Frame | `Shell`, `Header`, `Subnav`, `Rail`, `Board` |

## How it is enforced

| Check | What it catches | Run it |
|---|---|---|
| `tools/check-design.mjs` | A colour outside the tokens in the reference, broken links, low contrast, a safe palette that is not safe | from the root |
| `tools/tokens.mjs --check` | Stale CSS and TypeScript, or a window with another background | from the root |
| `tools/check-ui.mjs` | A colour, size, radius or duration written by hand, or a sentence outside the catalogues | from the root |
| `tests/layout.mjs` | Text cut or outside the window, in every screen at up to five sizes, with small and large text, in two languages | `npm run test:screens` |
| `tests/access.mjs` | Faults of WCAG 2.2 AA in the three palettes, and seven keyboard paths | `npm run test:screens` |
| `tests/compare.mjs` | A rebuilt screen that moves away from its reference | `npm run test:screens` |
| `scripts/launch-check.mjs` | The same layout faults, inside the real webview of each system | after a build |

`npm run verify`, in `apps/desktop`, runs all the ones of the interface.

## Known differences

Six screens of the reference were rebuilt with the kit and the same sample data (*Telas* in the gallery). Drawn by the same browser at
1920 × 1080, between 1% and 7% of the pixels differ. The limits are in `apps/desktop/tests/accepted.json`. What remains, and why:

| Where | Difference | Reason |
|---|---|---|
| Everywhere | Small lines beside the figures of the header have another shape | They come from random sample data |
| Everywhere | Titles of small cards use 18 px where the reference sometimes has 17 | One size instead of two that nobody can tell apart |
| World | Names of the decision cards are 14.5 px and not 14 | The same role has the same size in all screens |
| Floor vote | The half circle and the cards below sit a few pixels away | The kit gives the free height to the cards, so the screen fits other windows |
| Companies | The rectangles of the sectors have other proportions | In the reference they were placed by hand; here the area is exactly the value |
| Profile | Some lists sit up to 3 px away | The kit has one spacing for all meters and rows |
| Settings | The slider and the arrow of the selects are drawn by us | Each system would draw its own |
| Screens with a date | A real minus sign (−) in place of a hyphen | It has the width of the plus sign |

The screens that show the living world leave out what has no system yet, and say in the page of their phase what it is:
[phase 3](phases/03-living-map.md) and [phase 4](phases/04-economy-society.md). A list of countries takes the place of the buttons of who governs.

At narrower windows the screens leave out what the reference shows only at full width: below 1840 px the small lines of the header, below
1540 px three of its seven figures (GDP, inflation, unemployment and popularity always stay).
