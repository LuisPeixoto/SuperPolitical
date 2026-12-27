# 0023. Scenes are data, and the world calls them

**Status:** accepted, version 2.

## Situation

A simulator that only shows numbers is watched, not lived. A story written in code would be a second game beside the first, and each scene would need a programmer.

## Decision

- A scene is a record in `data/story`, with who is there, what must be true, lines, choices and effects from a closed list. The program knows effects, not scenes.
- Scenes read the world and change it only through those effects. The large systems call them by their names when something happens.
- What a life needs (days, people, promises, marks) is part of the state of the world and of the save. A choice is an order as any other, so a game can be lived again.
- One test reads every scene and refuses the ones with a name nobody has, a mark nobody leaves, or too many words.

## Consequences

- Scenes can be written by who does not program, in two languages at once.
- What an effect cannot say needs a new effect, with its limits.
- State only grows at its end. A game of 1.0 opens with an empty story, and a person who plays it begins one the next day.
