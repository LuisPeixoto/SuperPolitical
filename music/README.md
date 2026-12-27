# Music of the game

`music.json` says which tracks the game plays, how long they are and where each loop begins. The files themselves are not in the repository:

```bash
node tools/fetch-music.mjs
```

Without them the game works in silence, and says so in *Settings*. The tracks are composed and rendered by
[`tools/soundtrack`](../tools/soundtrack/README.md) and encoded by `tools/encode-music.mjs`.
