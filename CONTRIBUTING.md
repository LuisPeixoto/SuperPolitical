# Contributing to Superpolitical

Thank you for helping. By participating you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

The project is at its beginning and its [licence](README.md#licence) has not been chosen yet, so code from outside cannot be merged for now.
Ideas, corrections to the documents and reports are welcome.

## Before you start

Read [AGENTS.md](AGENTS.md): it has the rules, the order of reading and the gates. The [roadmap](docs/roadmap.md) says what is being built now.

## Setup

You need [Node.js](https://nodejs.org) 22 or newer. From phase 1 on you will also need [Rust](https://rustup.rs) (stable) and, on Linux, the
[system packages of Tauri](https://tauri.app/start/prerequisites/#linux).

```bash
git clone https://github.com/LuisPeixoto/SuperPolitical.git
cd SuperPolitical
node tools/plan.mjs --check && node tools/check-design.mjs && node tools/check-docs.mjs
```

To see the design, open `design/screens/main-menu.html` in a browser and click through.

## Workflow

1. Open an issue for anything bigger than a small correction.
2. Create a branch from `main`: `feat/…`, `fix/…`, `docs/…`, `test/…`, `ci/…` or `chore/…`.
3. Make small commits with [Conventional Commits](https://www.conventionalcommits.org).
4. Run the gates, then open a pull request and fill in the template.

## Changing the plan

Phases, requirements, content lists and screens are data. Edit `docs/plan/*.json` or `design/screens.json`, then run `node tools/plan.mjs` to write
the tables again.

## Changes in the interface

Follow the [design system contract](docs/design-system.md). Put the picture of the app beside the picture of the reference in the pull request,
and say on which systems you tried it.
