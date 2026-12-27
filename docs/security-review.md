# Security review of the shared world

Done on 26 December 2026, before version 1.0.0, by who wrote it. Reviewed again on 27 December 2026 for version 2, by the same
hands. Nobody from outside has looked at it yet.

## What there is to protect

Who a person is in a world, the world itself, the computer that hosts it, and the ones of the guests. There is no money and no personal data: a name, a
character and what somebody writes to the others.

## Who could attack

Somebody of the network without the word, somebody who was let in, whoever wrote a scenario, and whoever hosts a world that somebody else enters.

## What was decided

| Danger | Answer | Where it is tried |
|---|---|---|
| Entering without being invited | A word with at least six letters, compared in a time that says nothing; twelve tries, and then one every ten seconds for each address | `a_stranger_and_a_bad_guest_are_refused` |
| Being somebody else | A secret of 192 bits for each person, from the system. The server keeps only its print, and the game keeps it in a file that only its owner reads | `a_secret_is_not_kept…`, `two_people_play_talk_and_agree` |
| Doing what only the host can do | A closed list of questions. What is not in it is refused, whatever its name is | `what_belongs_to_the_host_is_not_open` |
| Cheating in the game | Every action goes through the same rules of a game alone, with the life of who asks. A treaty between people is signed by the engine only after both said yes | `two_people_play_talk_and_agree` |
| Asking until it stops | 40 questions a second for each person, 96 connections, 10 seconds of patience, 8 KB of head and 64 KB of body | `who_asks_too_much_waits` |
| Bytes that are not a question | They are read with those limits, and the connection ends | `a_stranger_and_a_bad_guest_are_refused` |
| A message that pretends to be something else | Marks that nobody sees and that turn the text around are taken out; names have only letters, numbers and `_`; the interface shows text as text | `words_and_names_have_nothing_hidden` |
| A scenario that does more than it says | It is data with a closed list of changes and limits, up to 256 KB. Nothing of it is a path, an address or a program | `a_scenario_of_a_stranger_can_only_say_what_it_changes` |
| A name of a file from outside | Made only of letters, numbers and `-` | `a_name_of_a_file_is_only_letters`, `a_scenario_is_kept_checked_and_played` |
| A host that lies to its guests | The game reads answers as data, with a limit of 64 MB, and the content policy runs no script that is not of the game | The policy in `tauri.conf.json` |
| Reading what two people wrote to each other | It is sealed on their computers and the server gives it only to them ([ADR 0025](adr/0025-sealed-notes.md)) | `friends_have_roles_secrets_and_a_shelf`, `seal.test.ts` |
| A bad scenario on the shelf | It is read as any file of a stranger before it is shown, up to 60 KB, 8 for each person and 40 for a room. Three reports hide it until the host looks | `a_shelf_and_a_note_keep_their_limits` |
| Scenes of a stranger | The reader of the game, with limits for size and for every number. A name never takes the place of one of the game | `a_pack_of_a_stranger_is_read_with_care` |

## What is not protected

- **Only notes between two people are encrypted.** Everything else is not: who is in the middle of the network can read it and take the secret of somebody. The server listens only on its own computer
  unless somebody says otherwise, the interface warns, and the [hosting guide](hosting-guide.md) says what to put in front of it.
- **Whoever hosts sees and can do everything** in their world: it is their computer.
- **A host can hand out a false key** to read notes. The code on the screen shows it, when both people compare it outside of the game.
- **There is no way to have a lost secret back.** The host sends the old person away, and they enter again as somebody else.
- **Many computers at once** can fill the 96 connections. A world for strangers needs something in front of it that stops that.
- A host of bad faith can send wrong numbers and strange names. They can fool a player, and not their computer.
