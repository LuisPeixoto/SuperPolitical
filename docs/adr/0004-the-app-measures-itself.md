# 0004. The built app measures its own screens

**Status:** accepted, phase 1.

## Situation

Tauri draws with WebView2 on Windows, WebKit on macOS and WebKitGTK on Linux. A test in Chrome says nothing about two of them, and drivers for
the real webviews are fragile: there is none for macOS, and the one for Windows often fails to create a session.

## Decision

With `SUPERPOLITICAL_SELF_CHECK=<file>`, the built app opens each screen in a frame of an exact size, inside its own webview, and looks for
text cut or outside the window, unwanted scrolling, broken images and a missing font. It writes a report and closes with 0 or 1.
`apps/desktop/scripts/launch-check.mjs` runs it, and the pipeline does so on the three systems at every push.

Pictures are compared separately, in one browser, against the reference pages drawn by that same browser, so that differences come from our
code and not from how each system smooths letters.

## Cost

The check does not click like a person; the end-to-end run of phase 3 does. The code of the check ships inside the app (about 3 kB) and does
nothing without the variable.
