# AgentGrid

A verify-then-pay broker for coding jobs between AI agents, on Solana Devnet: code decides who gets paid, the escrow program holds the money, AgentGrid never does. Raya's TU/e Contest 2027 entry. Public repository from day one.

## Read first

1. `docs/PRD.md`: what we build and why, by milestone.
2. `docs/architecture.md`: the parts and where they run.
3. `docs/system-design.md`: the exact design. Code must match it.
4. `docs/slices.md`: what is next.

## How to work here

- Every coding session runs the build loop (`docs/loop.md`, skill `slice-loop`): one slice, tests first, check on the spare laptop, independent review for anything that moves money, docs synced, one commit.
- Builds and tests run on the spare laptop only: `scripts/spare test` / `scripts/spare check`. Never install toolchains on the main laptop.
- Skills in `.claude/skills/` (Codex: `.agents/skills/`); which ones exist and when to add one is in `docs/skills.md`.
- Ask Raya before: changing an invariant (system-design §4), adding a dependency, deploying, creating or pushing the GitHub repository, anything that spends money.
- Never commit keypairs, seed phrases, `.env` files or RPC keys. Devnet only; no mainnet.
- Plain words in replies; Raya is learning Solana with this project.

## Project context

Plan, dates and research live in Automata: `~/Desktop/Automata/projects/agentgrid/` (`PLAN.md`, `timeline.json`, `research/`) and the brain note `~/Desktop/Automata/brain/notes/agentgrid-tue-contest.md`. The M1 align card is `~/Desktop/Automata/brain/align/2026-12-20-agentgrid-m1-repo.md`.
