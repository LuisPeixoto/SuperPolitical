# Working on Superpolitical

This file is the entry point for anyone who changes this repository, human or automated. Read it before you start.

## Read first

1. [Engineering guidelines](docs/engineering-guidelines.md): the rules every change follows. They are mandatory.
2. [Roadmap](docs/roadmap.md) and the page of the current phase: what to build now, in which order, and what "done" means.
3. [Design system contract](docs/design-system.md): for any change in the interface, open the picture of the screen in `design/screens/` first.
4. [Requirements](docs/requirements.md) and [content lists](docs/content-lists.md): what the feature must do, item by item.
5. [Architecture](docs/architecture.md), [platforms](docs/platforms.md) and the [decisions](docs/adr/README.md).

## The process

Every task follows the nine steps of [section 15](docs/engineering-guidelines.md#15-mandatory-development-process): understand, investigate, plan,
implement, validate, check for regressions, review your own change, document, deliver. It is done only when the criteria of
[section 17](docs/engineering-guidelines.md#17-final-approval-criteria) that apply are met. Say plainly what was not verified.

## Rules of this project

- **Simulation before interface.** A system gets a screen when it already works without a player.
- **The reference is followed strictly.** Tokens and kit only. What is missing in `design/` is drawn there first.
- **No invented data on screen.** What does not exist yet is left out.
- **Same seed, same world, on the three systems.** No floating point in money or counts, no order of threads in results.
- **Every effect records its cause.**
- **Windows, macOS and Linux from the first commit.** A branch that fails on one is not merged.

## Repository conventions

- Code, comments, docs, commits and issues are in **English**. Text of the interface lives in the catalogues, `pt-BR` first.
- [Conventional Commits](https://www.conventionalcommits.org): `type(scope): imperative summary`, one purpose per commit, files added by path.
- One branch per piece of work (`feat/…`, `fix/…`, `docs/…`, `test/…`, `ci/…`, `chore/…`), cut from `main` and merged with `--no-ff`.
- Never force-push `main`, skip hooks or rewrite published history.
- Dependency updates opened by bots are not merged without the maintainer's say.

## The gates

Run them chained, and read the real exit status:

```bash
node tools/plan.mjs --check && node tools/check-design.mjs && node tools/tokens.mjs --check && node tools/check-ui.mjs && node tools/check-docs.mjs
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace && cargo deny check
node tools/check-world.mjs
```

In `apps/desktop`:

```bash
npm run format:check && npm run check && npm test && npx tauri build --debug --no-bundle
node scripts/launch-check.mjs ../../target/debug/superpolitical
```

The last one opens the app, which measures its own screens and closes. `main` is watched after each push, on the three systems.

`check-world` lives thirty years and compares the result with the one in the repository. Read the [engine guide](docs/engine-guide.md) before
accepting another one.

## The plan is data

Phases, requirements and content lists are in `docs/plan/*.json`; screens and what they deliver in each phase are in `design/screens.json`. Change
the JSON and run `node tools/plan.mjs`. Never edit a table between the `plan:start` and `plan:end` marks by hand.

## Safety

- Try things with a throwaway `SUPERPOLITICAL_HOME`. Never touch someone's own games.
- Never commit a secret, and never write one to a log.
- Saves, scenarios, laws and data packages are untrusted input: validate them, limit their size, and never run code from them.
- No data source enters without its licence on record.
