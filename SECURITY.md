# Security policy

## Reporting a vulnerability

**Please do not open a public issue.** Use GitHub's private reporting:
<https://github.com/LuisPeixoto/SuperPolitical/security/advisories/new>

Include a description, the steps to reproduce it, and the version and operating system. We answer as soon as we can, keep you informed while
it is fixed, and credit you unless you prefer otherwise.

## Supported versions

There is no release yet. While the project is below 1.0, only the latest release receives security fixes.

## Principles the code follows

- **Files are untrusted.** Saves, scenarios, laws and data packages are validated and limited in size and depth. They never contain code that runs.
- **Offline by default.** The solo game opens no connection. Anything that leaves the computer needs consent, and the settings show it.
- **The interface has few powers.** The window can call only the commands it needs, loads nothing from the internet and has a strict content policy.
- **Generated text has no powers.** From phase 10 on, text written by a model cannot act on the world, and numbers come only from queries.
- **The player's keys** are kept in the system's own store and never appear in logs, saves or error messages.
- **The server** of phase 12 has its own review before it ships.
