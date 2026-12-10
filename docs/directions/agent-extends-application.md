# An agent that extends the application

Proposed by the owner 2026-12-10. Status: a possible direction, not researched and not adopted (see
[README.md](README.md)).

## The idea

Within reasonable limits, the agent can change parts of the application: rearrange interfaces,
enable or disable components, modify existing functionality and create new functionality. The
application grows through normal interaction, without a separate development effort for every new
feature.

For example, the owner reads *Storyworthy* and discusses its practice of recording a meaningful
moment each day. The agent could then:

- create an interface to record and view these moments;
- set up reminders to the owner's preferences;
- read the daily journal and suggest potential storyworthy moments;
- modify or extend all of this in later conversations.

## Keeping its changes apart

- Changes the owner makes through external development and changes the agent makes in normal use are
  clearly distinguished, and both are tracked.
- What the agent creates or changes (interfaces, functionality and the rest) has its own history,
  which the owner can review and undo.
- Personal changes do not automatically become part of the publicly shared application.

## What it would meet today

Read in the documents and code on 2026-12-10:

- The limits it would have to revise: agents get no arbitrary file or system access, only the user
  saves an automation rule (D11, both in [ARCHITECTURE.md](../ARCHITECTURE.md)), and a universal
  plugin platform is out of scope ([SPEC.md](../SPEC.md)).
- Interfaces and operations are compiled into the application, so a running build cannot gain new
  ones.
- A window's calls run with the user's authority: the permission gate applies only to calls from a
  conversation (`capability::gate`), and the content security policy is off (`tauri.conf.json`).
  An interface the agent wrote needs a boundary of its own.

## To research first

1. What an agent-made feature is: a definition the application renders, a sandboxed page, or changed
   source and a rebuild; and how much of the example each covers.
2. The limits: what it may change unasked, what needs approval, what it may never change.
3. Where its changes live (a Git repository or worktree apart from this one), how they survive an
   update of the application, and what undoing a feature does to the data it recorded.
