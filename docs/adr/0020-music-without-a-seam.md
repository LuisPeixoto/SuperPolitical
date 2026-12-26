# 0020. Music without a seam, and outside of the repository

**Status:** accepted, phase 11.

## Situation

The soundtrack is ten tracks, and six of them repeat. The three webviews read different formats, and the only one that all of them read, MP3, adds a little
silence at both ends that would be heard in each turn. As sound without compression the tracks have 600 MB.

## Decision

- **MP3 at 192 kbps**, 37 MB in all. A track that repeats is written with the last second of itself before it and the first one after it. The player
  begins at the first second and goes back exactly one turn later: both points are inside of what repeats, so it does not matter how much silence each
  decoder leaves. `tests/music.mjs` measures the difference between the two sides, which is below 2% in the worst track.
- **Web Audio**, and not the audio element: it is the only one that goes back at an exact sample.
- **The sound of the system is opened only when there is a file to play.** Opening it can take long or fail, and a game without music must never wait for it.
- **The files are not in the repository.** `music/music.json` has their size and SHA-256, `tools/fetch-music.mjs` brings them from a release, and the
  installers carry them as resources. A test fails when a screen has no music and is not in the list of the ones that keep the current one.
- The interface asks the shell for the bytes, so the content policy still forbids every media address.

## Consequences

- An installer is about 37 MB larger.
- On Linux the webview decodes MP3 with GStreamer, so the package asks for `gstreamer1.0-plugins-good`. Without it the game is silent.
- A track in memory takes 45 to 80 MB while it plays, and only one is kept.
