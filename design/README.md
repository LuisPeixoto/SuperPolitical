# Design reference

This folder is what the game must look like. It was drawn before the code and it settles any question about appearance. How to follow it
is in the [design system contract](../docs/design-system.md).

| Folder or file | What it holds |
|---|---|
| [`tokens.json`](tokens.json) | Every colour, text size, space, radius, size and duration, with its use |
| [`screens/`](screens) | 70 screens of the game at 1920 × 1080 and the [screen map](screens/screen-map.webp), each as a picture (`.webp`) and as the page it came from (`.html`) |
| [`screens.json`](screens.json) | The list of screens with their area, their requirements and what each one delivers in each phase |
| [`boards/`](boards) | [Logo](boards/logo.webp), [colour and type](boards/color-and-type.webp), [symbol](boards/symbol.webp), [icons](boards/icons.webp), [components](boards/components.webp) and [states](boards/states.webp) |
| [`icons/`](icons) | The 31 icons, 24 × 24, drawn with `currentColor` and a dot that takes the accent |
| `app-icon.png` | The icon of the program, drawn from the symbol |
| `symbol.svg`, `symbol-small.svg` | The symbol with three rings, and with two for sizes below 32 px |
| [`portraits/`](portraits) | The faces of the characters: full (398 × 478), `-face` (160 × 160) and `-large` (796 × 954) |
| [`map/`](map) | Relief of the world and of Brazil used behind the maps |
| [`fonts/`](fonts) | Schibsted Grotesk and its licence |

![The world screen](screens/world.webp)

## Open the pages

The pages open straight from the disk, with no server and no internet. Open `design/screens/main-menu.html` and click through: buttons and
menus link to the other screens. They are static: measure them, copy text and inspect values, but do not copy their code. Their styles are
inline on purpose, so that each page stands alone; the app uses the tokens and the kit.

## What the drawings are not

- **The numbers are examples.** Population, money and votes in the screens are illustrative. The game calculates them.
- **The people are fictional**, as are parties and companies. Countries, cities and institutions are real.
- **Dates differ between screens** on purpose: the same character is shown as councillor (2013), mayor (2017), president (2026) and in
  later years.
- **The screens show the resting state only.** Hover, focus, pressed, disabled, loading, empty, error and old data are in the [states board](boards/states.webp).

## Changing the reference

1. Change the page in `screens/` or the value in `tokens.json`.
2. Take the picture again at 1920 × 1080 and save it beside the page as `.webp`.
3. Run `node tools/check-design.mjs`: it checks that every colour is a token, that links and images exist, that nothing comes from the
   internet and that text is readable.
4. Say in the commit what changed and why. Code follows the reference, never the other way round.

## Sources and licences

- Relief and borders: [Natural Earth](https://www.naturalearthdata.com), public domain.
- Schibsted Grotesk: © 2023 The Schibsted-Grotesk Project Authors, [SIL Open Font License 1.1](fonts/OFL.txt).
- Portraits, icons, symbol and screens: drawn for this project.
