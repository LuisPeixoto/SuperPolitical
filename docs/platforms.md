# Windows, macOS and Linux

The game must work the same on the three systems from the first release. This page says what that means and how it is checked.

## What is supported

| System | Minimum | Webview | Installers |
|---|---|---|---|
| Windows | 10 (22H2), x86-64 | WebView2 (Chromium) | `.msi`, `.exe` |
| macOS | 13, Apple silicon and Intel | WKWebView (Safari) | `.dmg` for each processor |
| Linux | Ubuntu 22.04 or equivalent, x86-64 | WebKitGTK 4.1 | `.AppImage`, `.deb`, `.rpm` |

The pipeline builds and opens the app on Ubuntu 22.04 and on the current runners of GitHub for macOS (Apple silicon) and Windows. The disk image for Macs
with Intel was opened from the download, on macOS 26. The oldest systems of the table were not tried by anyone yet, nor were the installers of
Windows and Linux by hand.

## Installing an unsigned version

The installers are not signed ([#20](https://github.com/LuisPeixoto/SuperPolitical/issues/20)), so the system asks before the first opening:

- **Windows:** in the blue window, choose *More info* and then *Run anyway*.
- **macOS:** try to open it once, then go to *System Settings*, *Privacy & Security*, and choose *Open Anyway*.
- **Linux:** the `.AppImage` needs permission to run: `chmod +x Superpolitical*.AppImage`.

Each release has a `SHA256SUMS` file to check what was downloaded.

## Where they differ, and the rule for each case

| Difference | Rule |
|---|---|
| Three webviews draw the interface | Only web features present in all three; sliders, switches and selects are drawn by the kit; pictures are compared on each system |
| WebGL is slower on WebKitGTK | Measured in [ADR 0009](adr/0009-map.md): without a graphics card the whole planet moves at 6 to 8 frames per second. A real Linux computer is measured in phase 3, before the interface depends on the map |
| Floating point and threads | The engine uses integers and fixed point, and one random generator per system; the fingerprint of the state is compared between systems on every run |
| Paths, case and line endings | Paths only through one function; no file names that differ by case; text files with LF in `.gitattributes` |
| Data folder | One function returns it, and `SUPERPOLITICAL_HOME` replaces it for tests and demonstrations |
| Keyboard | Shortcuts use Ctrl on Windows and Linux and ⌘ on macOS, through one table |
| Window | Controls on the side each system expects; 100% to 200% scaling; more than one monitor |
| Fonts | The font is in the package, so text has the same width everywhere |
| Small stack of the main thread on Windows | Long work and large parsers run on threads with their own stack |
| Files in use on Windows | Saves are written to a new file and swapped, with a retry; the same path is tested on the three |

## How it is checked

- **Every push**: format, lint, tests, build, and the app opening on the three systems and measuring its own screens inside the real webview
  ([ADR 0004](adr/0004-the-app-measures-itself.md)).
- The same seed gives the same fingerprint on Windows, macOS (ARM and Intel) and Linux.
- **From phase 3**: an end-to-end run opens the app, creates a world, advances a year, saves, closes and opens it again.
- **Before each release**: the installers of the three systems are installed and opened by hand, and what was not tried is said in the release notes.

A branch that fails on one system is not merged, even when the fault looks like a problem of that system.
