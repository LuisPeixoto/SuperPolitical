# Story guide

Version 2 puts a person in the middle of the world: days with a morning, an afternoon and an evening, people who remember, and scenes with a choice. This page
says how it works and how to write a scene.

## A day

Each part of a day has at most one thing to live. What the player leaves goes on without them, and is told in one sentence at the end of the day. A scene comes
because something called it (a vote, a war, a promise that is due), or because it fits who the player is today. After a hard day there is a light one.

| Part | Crate |
|---|---|
| Days, scenes, people around the player, goals, plots, scandals, speeches, ways to live | `crates/sp-story` |
| Bread, meat, fuel and medicine from the field to the table, and what the State really delivers | `crates/sp-supply` |
| What a country remembers, and what people accept in each decade | `crates/sp-ages` |
| Constitutions, coups, crowns, regions that want to leave | `crates/sp-regimes` |
| The war from the table of who decides it | `crates/sp-war` |
| Weak signs, projects of decades, summits, secrets, what only one country has | `crates/sp-planet` |

Each of them looks at the world and writes events with their causes, as every other system. The same seed and the same answers give the same life.

## Scenes are data

They are in `data/story/*.json`. The program has no scene written in code, and a test reads them all.

```json
[{
  "id": "goat-at-the-gate", "slot": "morning", "set": "gate",
  "title": { "pt": "A cabra", "en": "The goat" },
  "teaser": { "pt": "Tem uma cabra no portão.", "en": "There is a goat at the gate." },
  "cast": [{ "as": "aide", "key": "aide" }],
  "when": { "office": ["mayor"], "after": 30 }, "weight": 10, "again": 900, "pull": 1,
  "beats": { "start": {
    "lines": [{ "who": "aide", "mood": "laugh", "pt": "Ela tem uma coleira. Ela tem um nome.", "en": "It has a collar. It has a name." }],
    "choices": [
      { "pt": "Deixar entrar", "en": "Let it in", "hint": { "pt": "o jardim é novo", "en": "the garden is new" },
        "do": [{ "do": "fame", "by": 4 }, { "do": "trust", "who": "aide", "by": 6 }] },
      { "pt": "Procurar o dono", "en": "Look for the owner", "do": [{ "do": "later", "scene": "goat-owner", "days": [3, 9] }] }
    ] } }
}]
```

- `slot` is `morning`, `afternoon` or `evening`. `set` is one of the pictures: elevator, bus, office, car, gate, home, kitchen, street, plenary, school, hospital,
  square, door, phone, party, letter, yard and palace.
- `cast` names who is there. `aide`, `rival`, `partner`, `child`, `mother`, `reporter` and others are the ones the player already has. A new name makes somebody
  new, who needs an `age` and a `title`, and who stays in the life of the player.
- `when` says what must be true. `weight` above zero lets it come alone; at zero something has to call it. `again` is how many days until it can come back, and
  `pull` is how heavy it is, from 0 to 3.
- `do` says what an answer changes: `trust`, `respect`, `fear`, `owe`, `strength`, `fame`, `money`, `tired`, `peace`, `family`, `tension`, `group`, `mark`,
  `later`, `promise`, `cross` and others. The whole list is `Effect` in `crates/sp-story/src/book.rs`.
- `{aide}` is a first name, `{aide.full}` the whole one, and `{aide:ele|ela}` changes with who it is.

A line has at most 28 words in Portuguese and 32 in English, an answer 14 and 16. Nobody reads a wall of text while somebody waits.

## Scenes of your own

Put the same list in `scenes`, in a [scenario](scenarios-guide.md), and the scenes come with that world. Or keep the file and turn it on in *Workshop*: its
scenes enter every new life. A game keeps the text of the scenes it began with, so it opens on another computer without the file.

The reader refuses a pack with a mistake, and says which one. It is data: there is nothing in it that runs. [ADR 0024](adr/0024-packs-of-scenes.md) says why.

## Checking it

```bash
cargo test -p sp-story --lib
cargo test -p sp-engine --test story
```
