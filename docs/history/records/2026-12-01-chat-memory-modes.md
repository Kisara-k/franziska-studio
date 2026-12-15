---
id: 2026-12-01-chat-memory-modes
title: Chat memory modes: a memory switch that controls saving only, and private chats
date: 2026-12-01
kind: decision
summary: Normal chats carry a switch for saving to memory; private chats never save and are never referenced, are kept like any chat, and are enforced in the core.
tags: [memory, conversation, ui, safety]
decided-by: owner
owner-words: "Ensure the memory toggle in the normal chat interface controls only long-term memory updates, not conversation retrieval." (2026-11-30)
related: [2026-12-01-layered-memory]
---

# Chat memory modes: a memory switch that controls saving only, and private chats

## Context
The owner asked for distinct chat memory modes (R13, S45, S46): a normal chat that other chats can
refer to, with a switch for whether it updates long-term memory, and a private chat that neither
updates memory nor can be referred to. They stated that this is about what the character
references, not about data privacy.

## Decision
- `threads.mode` is `normal` or `private`, fixed when the chat is created. One switch per chat
  (`thread.set_memory`): in a normal chat it is `memory_writes` (saving only); in a private chat it
  is `use_memory` (whether the chat may read memory and other chats; on by default).
- A private chat is stored, listed, backed up and deleted like any chat. Its messages are never
  written to the search index or given vectors, and every cross-chat query also filters on mode.
- Enforcement is in the core, not the prompt: `memory::guard` refuses `memory.remember` and
  `topic.note` for a private chat or one with memory off, and those tools are not offered there.
  Reading (`memory.search`, `memory.search_chats`, the prompt) is refused for a private chat with
  memory use off.
- Each message stores `memory_eligible` when it is sent, so switching inside one chat is exact for
  background learning.
- Speech, shortcuts and remarks nobody typed for never go to a private chat.
- A private chat can still run operations (create a task): those are application state, not memory.

## Alternatives considered
- Private chats held only in memory and gone when closed (the design review's proposal, and what
  ChatGPT's temporary chat does): rejected by the owner, who wants them kept like normal chats.
- Telling the model not to remember: rejected, a model that ignores it would still save.
- A flag per chat only: rejected, a later reading could not tell which part was said with memory off.
- Turning a private chat into a normal one: not offered; it would need re-indexing and was not asked.

## Evidence
- Verified: Rust tests `only_a_normal_chat_with_memory_on_saves_even_when_the_model_tries_anyway`
  (all four rows, with a stub model that calls the tools anyway),
  `a_private_chat_reads_memory_only_while_its_switch_is_on`,
  `a_normal_chat_with_memory_off_still_recalls_and_can_be_found`,
  `another_chat_finds_a_normal_chat_and_never_a_private_one`,
  `speech_and_unprompted_remarks_never_go_to_a_private_chat`.
- Verified in the running dev profile: what was said in a chat with memory off was found from
  another chat by keyword and by meaning; what was said in a private chat was not found by either.
- Not verified: the character's own replies in each mode against a live model; the owner's local
  endpoint was not running during the check.
- Reported: Claude's incognito and memory-off behaviour and ChatGPT's temporary chat, from their
  help pages (links in the archived plan).

## Consequences
- Anything new that reads across chats must filter `mode = 'normal'` and must not index private
  messages.
- Records created from a private chat (a task, a journal entry) keep their link to it.
