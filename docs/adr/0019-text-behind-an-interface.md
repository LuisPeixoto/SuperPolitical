# 0019. Generated text behind an interface, and forecasts with other luck

**Status:** accepted, phase 10.

## Situation

Advisers could speak with the words of a language model, and forecasts could be worked out with a formula. The first one invents facts and depends on
somebody else; the second one says what we think that the game does, and not what it does.

## Decision

**Text.**

- An answer is a key with facts. Each fact is a number of the game, with its source and the screen where it can be checked. A template turns it into words.
  This is what everybody gets, and the game is complete with it.
- A writer is an interface with two forms: `none`, the default, and `local`, a server in the same computer that speaks the format most of them use. The
  address has to be of this computer. The game never talks to another one, so there is no key to keep and nothing of the player leaves.
- The writer receives the finished answer and the facts, as data, and can only say it in other words. If its text has a number that is not in the facts, an
  address, code or too many words, it is thrown away and the template stays.
- What comes back is only shown. There is no path from it to an action: actions are typed values that the engine checks, and none of them is read from text.

**Forecasts.**

- A forecast copies the world and lives the days. The seed of a copy carries another luck that is valid only for the days after today, so the past is the
  same and the future is not. That luck is never saved.
- An idea is a list of the tools of the free world. Each copy lives with the idea and without it, with the same luck, and the difference is what the idea
  did.
- Low and high are the parts 5 and 95 of the copies, a twelfth wider, because few copies see less than what may happen.

## Consequences

- A service of somebody else, with a key of the player, is left out. It would send names and numbers of the game to a company and ask the game to keep a
  secret. The interface allows it, and it would need its own decision.
- A forecast takes time: the screen says how much in this computer, corrects itself after the first one, and can be stopped.
- A mistake in the engine is also in the forecast. That is why a test compares a forecast of the past with what happened.
