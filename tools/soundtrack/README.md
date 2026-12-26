# Soundtrack

The original music of Superpolitical, composed as code and played by instruments that are code. It uses no recordings and no
dependencies, so nothing here needs somebody else's licence.

It is a grave political drama, like the screens: dark, slow, in the minor. It takes its ideas from the [requirements](../../docs/requirements.md):

- *The world advances without you*: a low pulse that never stops.
- *Cause before event*: the **chain**, a bass of eight notes that goes down, each one pulling the next. Every track is built on it, and the
  crisis is the one place where it breaks.
- *The orange dot is always you*: the **voice**, one line against the mass of strings, low brass and choir: a hum, mouths
  closed, over soft horns. It leaps and falls back by half a
  step; each leap wants more, and the phrase ends lower than it began.
- *The State*: a **chorale** that belongs to nobody.

| Track | For | Loops |
|---|---|---|
| 01 Tema principal | Main menu | |
| 02 Um mundo que não espera | World and observer | Yes |
| 03 Primeiro mandato | City council and city hall | |
| 04 Gabinete | Cabinet, laws, budget and votes | Yes |
| 05 Campanha | Campaign and debate | Yes |
| 06 Noite de apuração | Election night | Yes |
| 07 Sala de crise | Crisis room, conflicts | Yes |
| 08 Dossiê | Dossiers, lobby, intelligence, justice | Yes |
| 09 Posse | Winning an office, transition | |
| 10 Queda e legado | Fall from office, legacy | |

The tracks are approved, and the game plays them: [phase 11](../../docs/phases/11-immersion.md#soundtrack) says which screens each one belongs to and
how it behaves. `node tools/encode-music.mjs <folder>` turns what is rendered here into what the game carries.

## Rendering

One track at a time, from this folder:

```bash
cargo run --release -j 4 -- <folder> 01
```

The program uses four threads in all (`THREADS` in `src/synth.rs`); the number does not change the sound. `probe` instead of a number
writes one note of each instrument, to measure them, and `list` checks the bars of every score without playing. The same code gives the same file on the same computer.
