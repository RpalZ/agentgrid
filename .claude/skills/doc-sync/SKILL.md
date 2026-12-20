---
name: doc-sync
description: Keep AgentGrid's docs in step with the code at the end of each slice - system design, slices, decisions, PRD requirement status, skills table and README. Use at step 7 of the slice loop, after any change to program behaviour, and whenever someone says "update the docs", "docs are stale" or "sync docs".
---

# Doc sync

For the change just made, check each file and edit only what is now untrue or missing:

1. **`docs/system-design.md`:** fields, states, instructions, checks, constants and invariants match the code exactly (names too). A behaviour change with no design change is a bug in one of the two.
2. **`docs/slices.md`:** the slice's status; any new work found during the slice added as a new `todo` slice with its design reference.
3. **`docs/decisions.md`:** a line for any new dependency, version change, or design choice made while coding (date, decision, why, who).
4. **`docs/PRD.md`:** only if a requirement changed or turned out impossible; say so to Raya, the PRD is Raya's.
5. **`docs/skills.md` and `.claude/skills/`:** a new rule learned from a review goes into the matching skill.
6. **`README.md`:** how to build and test, program id once deployed.
7. **`docs/architecture.md`:** only when a part, a boundary or where something runs changed.

Then show the doc diff (`git diff docs README.md .claude`) in the slice's commit, not a separate one.
