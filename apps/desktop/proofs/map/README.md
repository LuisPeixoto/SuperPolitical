# Map proof

A window with every place of the world and the borders of the countries, to know whether the webview of each system can draw the map before the
interface is built on it ([ADR 0009](../../../../docs/adr/0009-map.md)). It is not part of the game.

From the root of the repository:

```bash
cargo run --release -p sp-import --example map_proof -- <folder of the sources> apps/desktop/proofs/map/public
```

Then, in `apps/desktop`:

```bash
npx tauri build --debug --no-bundle --config proofs/map/tauri.json
node scripts/launch-check.mjs ../../target/debug/superpolitical-map-proof
```

It opens the window, moves the map for about 40 seconds, prints the numbers and closes. The same is in the workflow _Map proof_, which is started by
hand.
