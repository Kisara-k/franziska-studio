# Security notes

What the character can read in the owner's other applications, where it goes, and the risks that
are open. Behavior required of her is in [SPEC.md](SPEC.md) (R19); how it is built is in
[ARCHITECTURE.md](ARCHITECTURE.md).

## What she can read

For each application that is found and whose switch is on, she reads what the owner can read
there, through the connection that application serves. Each application decides what that is;
this application does not filter or redact it.

| Application | Includes |
|---|---|
| Engram | Notes and what else Engram offers for reading |
| Endroll | Time entries, projects, tags, rules, activity periods with window titles (also when Endroll's own title switches are off), reports, countdowns, the screenshots as a list with the path of each image file, the settings with the excluded applications, history |
| Envoy | Briefs, stories, sources and settings, and the mail and chats of every connected account, also those not switched on for Envoy's own models |

Keys and passwords of the applications are not offered by the connection. The lists above for
Endroll and Envoy are taken from their own documents and were not all read through her.

## Where it goes

Whatever she reads becomes part of her conversation: it is sent to the model of the preset chosen
for Chat (the owner's Claude subscription, OpenRouter, or a model on this computer with Ollama),
and it is stored in her own database with the chat. With memory on, background learning can keep
parts of it. A backup of her data holds it too.

## What limits it

- A switch per application in Studio, Applications. Off means she has no tool for it, is not told
  about it and cannot start it. She cannot see or change the switch or the location.
- Destructive actions wait for the owner's approval in the application's own window; she cannot
  answer it.
- Each application keeps its own history with undo.

## Open risks

None is accepted by the owner.

- Any program running as this Windows user can read a registration file with its connection
  token, and can write one and so choose which program is started.
- What she reads from an application goes to her own model, mail and window titles included.
- Text read from an application (a mail, a window title) can hold instructions. She is told it is
  data; nothing enforces that she ignores it.
- Turning a switch off does not remove what she read earlier: it stays in chats, memory and
  recall, and she can bring it up.
- The switch of a found application starts on. Endroll had a module switch of its own until
  2026-12-22: an Endroll module that was off does not carry over to the new switch.
- Skip wording is matched anywhere in the owner's message, pasted text included.
- `request.files` lets the model name any local file, and `open` takes the foreground without
  asking.
