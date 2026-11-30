# Documentation map

Each fact lives in exactly one document. Link to it instead of copying it. One deliberate exception:
the root [README.md](../README.md) repeats the prerequisites and the install and run commands from
`AGENTS.md`, so a person can start the project from it. It holds no status or other changing facts.

| Document | Holds | Update when |
|---|---|---|
| [VISION.md](VISION.md) | Product intent, the intended experience and product principles | The product direction changes (with the user's agreement) |
| [SPEC.md](SPEC.md) | Required behavior: objective, journeys, requirements, constraints, acceptance criteria | Requirements change (with the user's agreement) |
| [SCENARIOS.md](SCENARIOS.md) | Acceptance scenarios S01 to S43, test setup rules and the requirement coverage map | A requirement or its expected observable behavior changes |
| [ARCHITECTURE.md](ARCHITECTURE.md) | How it is built: components, dependencies, interfaces, quality strategy, design decisions (current outcome) | The design changes |
| [DESIGN.md](DESIGN.md) | Interface specification: surfaces, the main and configuration workspaces, their destinations and sections, navigation, interaction behavior, cross-interface flows | The interface structure or expected behavior changes |
| [DEFERRED.md](DEFERRED.md) | Topics deliberately set aside: not required, not designed for, not in any milestone (currently data protection, privacy and disclosure control) | The owner defers a topic or adopts one back into the other documents |
| [PLAN.md](PLAN.md) | Milestones, sequencing rules and milestone gates (no progress tracking) | The build order, dependencies or gates change |
| [plans/](plans/README.md) | Detailed milestone plans; finished ones move to `plans/archive/` | A milestone starts or finishes |
| [HANDOFF.md](HANDOFF.md) | Where the work stands right now and how to resume | Before stopping work |
| [handoffs/archive/](handoffs/archive/README.md) | Snapshots of past handoffs at milestone boundaries | A milestone finishes |
| [history/](history/README.md) | Why things are as they are: dated, append-only records (including decision records) with an index | After a significant decision or finding |
| [reviews/](reviews/README.md) | Independent review reports and the review protocol | A milestone or risky change is reviewed |
| [DEVELOPMENT.md](DEVELOPMENT.md) | Command and verification convention, conditional rules, optional tooling | The workflow changes |
How they differ: the specification says what must be true; the architecture says how it is arranged
now; plans say what to do next; the handoff says what is true right now; the history keeps the
reasoning over time, including decisions that were later superseded; reviews record an independent
check of the work against the specification.

Decision records are history records of kind `decision` (see [history/README.md](history/README.md));
there is no separate decision-record folder. The architecture lists the current outcome of each
significant decision and links to its record.
