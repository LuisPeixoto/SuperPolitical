# Store guide

What is ready to put the game in a store, and what only its owner can do. Nothing here was sent to any store yet.

## Ready

- Installers of the three systems, made by `release.yml` from a tag: dmg, msi, exe, deb, rpm and AppImage, with their sums.
- The game works without the internet and asks for no account.
- Achievements are counted on the computer (`medals` in `crates/sp-session/src/callings.rs`), with short names that a store can use as its own.
- One folder has everything of a player, so a store can keep it in the cloud.

| System | Folder to keep in sync |
|---|---|
| Windows | `%APPDATA%\Superpolitical` |
| macOS | `~/Library/Application Support/Superpolitical` |
| Linux | `~/.local/share/Superpolitical` |

`SUPERPOLITICAL_HOME` puts it somewhere else, such as a folder of a service that syncs files. Close the game on one computer before opening it on another: a game
is one file, and two computers cannot write to it at once.

## Only the owner

| What | Why |
|---|---|
| An account in each store, with its fee and its tax form | It belongs to a person or a company |
| A certificate of Apple and its notarization | Without it, macOS warns before opening |
| A certificate for Windows | Without it, SmartScreen warns |
| The age rating | The questionnaire is answered by who publishes. The game has war, coups and political violence, without images of it |
| The text and the pictures of the page | They are a promise to who buys |

Before selling, the use of the data of IBGE and of the other sources should be confirmed with each one: [real data](data.md) has the licences on record.
