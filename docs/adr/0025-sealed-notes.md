# 0025. Notes between two people are sealed on their computers

**Status:** accepted, version 2.

## Situation

Friends who play together want to bargain in private and betray in public. The server of a shared world belongs to one of them.

## Decision

- Each computer makes a pair of keys for each world (P-256). The open half goes to the room; the other stays in the storage of the interface.
- A note is sealed with a key made from both (ECDH, HKDF with SHA-256, AES-GCM), by the cryptography that the webview already has. No library was added.
- The server keeps up to 600 notes and gives each one only to its two people.
- Both sides see a code of twelve numbers made from the two open halves. When it is equal, nobody is in the middle.

## Consequences

- Whoever hosts can still give somebody a false half. Only comparing the code outside of the game shows it, and the screen says so.
- Who writes to whom, when, and how long a note is, stays visible to the host.
- There is one key for each world, and not a new one for each note: who takes a computer reads its old notes.
- On another computer, or without the storage, old notes stay closed.
- The rest of the talk with the server is still not encrypted. See the [hosting guide](../hosting-guide.md).
