# Repo skills: which ones, and who keeps them up to date

Skills are instruction files an agent loads for one kind of task (`.claude/skills/<name>/SKILL.md`; Codex sees the same files through `.agents/skills`). They hold the **how** that would otherwise be re-explained every session. The **what** stays in the PRD and system design; skills point there instead of copying it.

## Current skills

| Skill | Use it when | Keep it up to date when |
| --- | --- | --- |
| `slice-loop` | Starting any coding session or slice | `loop.md` changes |
| `anchor-program` | Writing or testing program code | The Anchor or Solana version changes, or a pattern proves wrong in review |
| `escrow-security` | Every review of code that moves money; the full pass before deploys | A review finds a bug class the checklist missed (add it) |
| `doc-sync` | End of every slice | A new doc is added to `docs/` |

## Planned skills (made when their milestone starts, not before)

| Skill | Milestone | What it will hold |
| --- | --- | --- |
| `sandbox-runner` | M2 | How untrusted code is run: container limits, no network, time and memory caps, log hashing |
| `broker-service` | M2 | TypeScript service conventions, how it talks to the program, retries and idempotency |
| `agent-prompts` | M2/M2b | How buyer, seller, consultant and red-team agents are prompted and versioned |
| `experiment-harness` | M3 | Seeds, configs, metrics, how to run and reproduce a batch |
| `devnet-deploy` | M1 end | Deploy and upgrade steps, keys handling, verifying the program id |

## Rules

- A skill is made when the same instructions have been needed twice, or when a mistake shows an agent lacked them. Not ahead of time.
- Each skill stays short: the steps, the checks, and links to the docs. Under about 150 lines.
- When a review or Raya rejects work because of a missing rule, the rule goes into the matching skill in the same commit as the fix.
- Skills that stop being used are deleted, and this table updated.
