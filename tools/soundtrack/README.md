# Soundtrack

The original music of Superpolitical, composed as code and played by instruments that are code. It uses no recordings and no
dependencies, so nothing here needs somebody else's licence.

Everything grows from four notes, D A G A, in the rhythm 3 + 3 + 2: one voice that rises above the others, like the orange dot of the symbol.

| Track | For | Loops |
|---|---|---|
| 01 Tema principal | Main menu | |
| 02 Um mundo que não espera | World and observer | Yes |
| 03 Praça da Matriz | Town and city council | |
| 04 Gabinete | Daily decisions of government | Yes |
| 05 Corpo a corpo | Campaign | Yes |
| 06 Noite de apuração | Election night | Yes |
| 07 Sala de crise | Crisis and conflict | Yes |
| 08 Bastidores | Lobby, dossiers and betrayal | Yes |
| 09 Posse | Winning an office | |
| 10 Legado | Fall from office and legacy | |

The game does not play them yet: sound is part of [phase 11](../../docs/phases/11-immersion.md).

## Rendering

One track at a time, from this folder:

```bash
cargo run --release -j 4 -- <folder> 01
```

The program uses four threads in all (`THREADS` in `src/synth.rs`); the number does not change the sound. `probe` instead of a number
writes one note of each instrument, to measure them. The same code gives the same file on the same computer.
