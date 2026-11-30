# franziska-studio

Windows-first, local-first desktop app for productivity, time, wellbeing and desktop utilities with an integrated context-aware agent and optional character, personality and voice.

<!-- Maintainer notes (block comments are not loaded into Claude's context):
     - Always-loaded core budget: 500 estimated tokens (this file, its imports, unconditional
       .claude/rules files). Without a checker, keep this file under about 1,400 characters.
     - Only facts that matter for nearly every task belong here. Path-specific constraints go in
       .claude/rules/<topic>.md with `paths:` frontmatter, procedures in skills, knowledge in docs/.
     - When the first conditional rule exists, add this bullet under "Read on demand":
       - Path-scoped constraints: `.claude/rules/*.md` (each file's `paths:` frontmatter says where it applies). Read the matching file before editing those paths. -->

## Commands
Documents only until the M1 Tauri bootstrap sets these (official Tauri docs, then run each once).
- Install, Run, Build, Lint/format, Type-check, Test: n/a, no code yet.
- Verify: n/a; for docs, check links and IDs by reading.

## Rules
- Requirements and acceptance criteria only in `docs/SPEC.md`, design in `docs/ARCHITECTURE.md` and `docs/DESIGN.md` (UI); link, don't restate. Never commit design files (`.fig`, mockup exports, `design/`); do commit screenshots of the running app to `docs/screenshots/`.
- Meaningful change: follow `docs/DEVELOPMENT.md` (instruction edits: merge, don't append; budget check before committing). Over 3 substantive files: plan first. Over 3 relevant files or a broad survey: delegate read-only exploration.
- Done means the check ran; report command and result. Label claims verified, reported, proposed or unknown.
- Commit, branch and merge locally without asking; never push unasked; leave pushed commits intact.
- Record decisions and failed approaches in `docs/history/`. Update `docs/HANDOFF.md` before stopping or clearing context; on resuming, read it and confirm `git status`.

## Read on demand
- `docs/README.md` maps every document, including the plan.
