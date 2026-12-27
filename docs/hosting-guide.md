# Hosting a shared world

One world, several people, each one with a country (phase 12). There are two ways to have one.

## From the game

Open a game, go to *Shared world* and *Create a world*. Give it a name and a word, and tell the others the address that appears. The world lives while the program
is open, and the time is not yours any more: it passes at the pace that more than half of who is there wants.

*Other computers of the network can enter* decides whether anybody else reaches it. The system may ask whether the program can listen: that is the reason.

## A world that does not stop

The server is another program, `superpolitical-server`, in the files of each release. It has no window and needs about 2 GB of memory and 1 GB of disk.

```bash
superpolitical-server --games /srv/superpolitical --new "Terça do poder" --code "a word that you choose"
superpolitical-server --games /srv/superpolitical --game game-1798323541914 --code "a word that you choose"
```

| Option | What it does |
|---|---|
| `--new`, `--game` | Makes a world, or opens one of the folder again with the same people |
| `--base 1989`, `--scenario name` | Begins on a past day, or from a file in the folder `scenarios` |
| `--code` | The word that lets people in. It can also come from `SUPERPOLITICAL_CODE`, which does not stay in the list of processes |
| `--listen` | `127.0.0.1:7788` when nothing is said: only this computer |
| `--most` | How many people fit, up to 60 |

When it begins it writes a secret. It is of whoever runs the world, and is another one each time. The world is saved each month and copied each day, and the last
seven copies are kept.

## On the internet

**The talk between the game and the server is not encrypted**, except the notes between two people. Do not open its port to the internet. Put something that encrypts in front of it:

- A private network, such as WireGuard or Tailscale: `--listen` with the address of that network. It is the simplest one.
- A tunnel of SSH: `ssh -N -L 7788:127.0.0.1:7788 server`, and each one enters `127.0.0.1:7788`.

The game only speaks plain HTTP, so a proxy with HTTPS in front of the server does not help: use one of the two above.

## Who does not come back

After two and a half minutes without a sign, somebody is away. Their country goes on alone, as any other, and is theirs again when they return. If a vote takes
the office from them meanwhile, they come back as somebody without it.

## Taking care of it

Whoever hosts can silence somebody, send them away, erase a message, pause the time and keep a copy, in *Shared world*. In the server without a window, the same
orders go with the secret it wrote:

```bash
curl -X POST -H "Authorization: Bearer $SECRET" -d '{"do":"ban","member":2,"on":true}' http://127.0.0.1:7788/order
```

Orders: `mute`, `ban`, `erase` (with `line`), `pause`, `pace` (from 0, an hour, to 5, four seconds, and 6, a week of the world for each day of ours), `shelf` (with `number` and `stays`), `copy` and `code`. `POST /room` has the numbers of people and
lines.

What was reviewed, and what the server does not protect from, is in the [security review](security-review.md).
