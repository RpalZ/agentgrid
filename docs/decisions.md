# Decisions

One line per technical decision, newest first: date, decision, why, who. Product decisions live in Automata's brain note `agentgrid-tue-contest`; this file is for the code.

- 2026-12-20: Design v0.2 after an independent review (9 findings, all accepted): pull settlement with `claim`, balance-increase check, one mint in Config, checker trust stated openly, distinct roles, `expected_*` and admin rotation, Job accounts never closed, minimum verdict window and a 24 h deliver cap without a deposit. Details in system-design §7. Claude; two points left for Raya (§7).
- 2026-12-20: Builds and tests run on the spare laptop (`ssh spare`), not the main one. Why: the main laptop has 16 GB free disk. Raya.
- 2026-12-20: Program tests in Rust with LiteSVM (Anchor 1.x's default) instead of TypeScript/mocha. Why: in-process, fast, and it can set the clock for the deadline tests. TypeScript comes with the broker and SDK in M2. Claude.
- 2026-12-20: Anchor 1.x, SPL token interface (SPL Token and Token-2022), a Devnet test mint standing in for USDC. Why: USDC on Solana is the plan; the interface keeps both token programs open. Claude, from the align card.
- 2026-12-20: Deadlines are relative windows, and the job copies checker and fee receiver at creation. Why: see system-design §2 and §7. Claude.
- 2026-12-20: Repository practices: PRD, architecture, system design, build loop, slices, repo skills. Raya.
