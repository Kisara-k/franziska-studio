# franziska-studio

Windows-first, local-first desktop character: a context-aware agent with personality, presence and voice, extended by productivity, time, wellbeing and desktop utilities.

<!-- Maintainer notes (block comments are not loaded into Claude's context):
     - Always-loaded core budget: 500 estimated tokens (this file, its imports, unconditional
       .claude/rules files). Without a checker, keep this file under about 1,400 characters.
     - Only facts that matter for nearly every task belong here. Path-specific constraints go in
       .claude/rules/<topic>.md with `paths:` frontmatter, procedures in skills, knowledge in docs/.
     - When the first conditional rule exists, add this bullet under "Read on demand":
       - Path-scoped constraints: `.claude/rules/*.md` (each file's `paths:` frontmatter says where it applies). Read the matching file before editing those paths. -->

## Commands
- Install `pnpm install`; run `pnpm app:dev` (dev profile); build `pnpm app:build`.
- Verify all: `pnpm verify`. Format: `pnpm format`, `cargo fmt`.
- Driving the running app: `docs/DEVELOPMENT.md`, "This project".

## Rules
- Requirements and acceptance criteria only in `docs/SPEC.md`, design in `docs/ARCHITECTURE.md` and `docs/DESIGN.md` (UI); link, don't restate. Never commit design files (`.fig`, mockups, `design/`); commit app screenshots to `docs/screenshots/`.
- Meaningful change: follow `docs/DEVELOPMENT.md` (instruction edits: merge, don't append; check budget). Over 3 substantive files: plan first. Over 3 relevant files: delegate exploration.
- Done means the check ran; report command and result. Label claims verified, reported, proposed or unknown.
- Personal use until told otherwise: no code for distribution, compatibility or migration; convert data in place.
- Commit, branch and merge locally without asking. With a remote, push finished, verified work (ordinary pushes only); force, delete or mirror pushes need approval; leave pushed commits intact.
- Record decisions and failed approaches in `docs/history/`. Update `docs/HANDOFF.md` before stopping; on resuming, read it and check `git status`.

## Read on demand
- `docs/README.md` maps every document.
