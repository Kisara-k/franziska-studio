# Documentation map

Each fact lives in exactly one document. Link to it instead of copying it. One deliberate exception:
the root [README.md](../README.md) repeats the prerequisites and the install and run commands from
`AGENTS.md`, so a person can start the project from it. It holds no status or other changing facts.

| Document | Holds | Update when |
|---|---|---|
| [VISION.md](VISION.md) | Product intent, the intended experience and product principles | The product direction changes (with the user's agreement) |
| [SPEC.md](SPEC.md) | Required behavior: objective, journeys, requirements, constraints, acceptance criteria | Requirements change (with the user's agreement) |
| [SCENARIOS.md](SCENARIOS.md) | Acceptance scenarios S01 to S50 and the rules for running and recording them | A requirement or its expected observable behavior changes |
| [ARCHITECTURE.md](ARCHITECTURE.md) | How it is built: components, dependencies, interfaces, quality strategy, design decisions (current outcome) | The design changes |
| [DESIGN.md](DESIGN.md) | Interface specification: surfaces, the main and configuration workspaces, their destinations and sections, navigation, interaction behavior, cross-interface flows | The interface structure or expected behavior changes |
| [security.md](security.md) | What the character can read and where it goes, and the open security risks | What she can read or send, or an open risk, changes |
| [DEFERRED.md](DEFERRED.md) | Topics deliberately set aside: not required, not designed for, not in any milestone (currently data protection, privacy and disclosure control) | The owner defers a topic or adopts one back into the other documents |
| [directions/](directions/README.md) | Possible directions: never part of the product definition, not scheduled, kept with any findings | A direction is proposed or researched, or the owner adopts one |
| [PLAN.md](PLAN.md) | Milestones, sequencing rules, milestone gates and one status per milestone with a link to its evidence | The build order, dependencies or gates change, or a milestone starts, finishes or is set aside |
| [plans/](plans/README.md) | Detailed milestone plans; finished ones move to `plans/archive/` | A milestone starts or finishes |
| [ACCEPTANCE.md](ACCEPTANCE.md) | The latest observed result of every acceptance scenario, with its evidence | A scenario is run, or a change touches one |
| [ISSUES.md](ISSUES.md) | Observations from using the application, classed blocking, important or refinement | Something is noticed in use, or an issue is fixed |
| [issues/](issues/README.md) | A ticket file for an issue that needs steps to reproduce or a screenshot (screenshots in `screenshots/`) | Such an issue is found or fixed |
| [HANDOFF.md](HANDOFF.md) | Where the work stands right now and how to resume | Before stopping work |
| [handoffs/archive/](handoffs/archive/README.md) | Snapshots of past handoffs at milestone boundaries | A milestone finishes |
| [history/](history/README.md) | Why things are as they are: dated, append-only records (including decision records) with an index | After a significant decision or finding |
| [reviews/](reviews/README.md) | Independent review reports and the review protocol | A milestone or risky change is reviewed |
| [DEVELOPMENT.md](DEVELOPMENT.md) | Command and verification convention, conditional rules, optional tooling | The workflow changes |
How they differ: the specification says what must be true; the architecture says how it is arranged
now; plans say what to do next and where each milestone stands; the handoff says what is true right now; the history keeps the
reasoning over time, including decisions that were later superseded; reviews record an independent
check of the work against the specification.

## Identifiers
Every numbered item has one defining document; everywhere else it is cited by id. Each prefix means
one thing across the whole repository.

| Prefix | Means | Defined in | Range |
|---|---|---|---|
| R | Functional requirement | SPEC.md | R01 to R20 |
| N | Non-functional requirement | SPEC.md | N1 to N10 (N3 retired) |
| AC | Acceptance criterion | SPEC.md | AC1 to AC17 (AC4 retired) |
| J | User journey | SPEC.md | J1 to J7 |
| S | Acceptance scenario | SCENARIOS.md | S01 to S50 |
| U | Surface (window, panel, tray) | DESIGN.md | U1 to U8 |
| P | Main-workspace destination | DESIGN.md | P01 to P12 |
| C | Configuration section | DESIGN.md | C01 to C16 (C13 reserved) |
| W | Cross-interface flow | DESIGN.md | W01 to W10 |
| D | Design decision (current outcome) | ARCHITECTURE.md | D1 to D15 |
| M | Milestone | PLAN.md | M1 to M22 |
| T | Task, local to one detailed plan | plans/ | cite as "M1 T3" |
| F | Review finding, local to one report | reviews/ | cite with the report |

Rules:
- An id is a permanent name. It carries no meaning in its number: not order, not priority, not
  status. Order and delivery are stated in PLAN.md.
- Never renumber an id and never reuse a retired one; a removed item leaves a gap. A new item takes
  the next unused number in its series, in the padding that series already uses.
- Write ranges as "S10 to S12". Ids that are local to one document (T, F) are cited together with
  that document.
- Do not introduce a new prefix, or a single-letter abbreviation that matches one, without adding
  it here.

## Decision records
Decision records are history records of kind `decision` (see [history/README.md](history/README.md));
there is no separate decision-record folder. The architecture lists the current outcome of each
significant decision and links to its record.
