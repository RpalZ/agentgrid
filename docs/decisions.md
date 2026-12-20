# Decisions

One line per technical decision, newest first: date, decision, why, who. Product decisions live in Automata's brain note `agentgrid-tue-contest`; this file is for the code.

- 2026-12-20: Program dependencies: `anchor-spl =1.1.2` (token, token_2022, associated_token features; part of the token-interface decision). Test-only: `solana-account`, `solana-clock`, `solana-program-option`, `solana-program-pack` (v3, the versions Anchor and LiteSVM already use) to write mint and token accounts straight into LiteSVM. Large accounts are boxed in every `Accounts` struct (create_job overflowed the 4 KB stack without it). Claude.
- 2026-12-20: S1.1-S1.9 built in one session under Raya's goal "complete m1", with one combined independent review at S1.10 instead of one per slice. Why: the design had just had its own independent review, and the attack tests from it are in the suite. Claude.
- 2026-12-20: Scaffold from `anchor init` (Anchor 1.1.2, LiteSVM tests, Rust 1.89 via rust-toolchain.toml); `anchor-lang` pinned to `=1.1.2` to match the CLI (it had resolved to 1.2.2). Program id `4n5A72V2ee3KvQJ1jj42qEEPEJakLNi6vh5uow7XUva7`; its keypair lives only on the spare laptop (`~/agentgrid/target/deploy/`) and needs a backup before the Devnet deploy (S1.11). The counter example code stays until S1.1 replaces it. Claude.
- 2026-12-20: Design v0.2 after an independent review (9 findings, all accepted): pull settlement with `claim`, balance-increase check, one mint in Config, checker trust stated openly, distinct roles, `expected_*` and admin rotation, Job accounts never closed, minimum verdict window and a 24 h deliver cap without a deposit. Details in system-design §7. Claude; two points left for Raya (§7).
- 2026-12-20: Builds and tests run on the spare laptop (`ssh spare`), not the main one. Why: the main laptop has 16 GB free disk. Raya.
- 2026-12-20: Program tests in Rust with LiteSVM (Anchor 1.x's default) instead of TypeScript/mocha. Why: in-process, fast, and it can set the clock for the deadline tests. TypeScript comes with the broker and SDK in M2. Claude.
- 2026-12-20: Anchor 1.x, SPL token interface (SPL Token and Token-2022), a Devnet test mint standing in for USDC. Why: USDC on Solana is the plan; the interface keeps both token programs open. Claude, from the align card.
- 2026-12-20: Deadlines are relative windows, and the job copies checker and fee receiver at creation. Why: see system-design §2 and §7. Claude.
- 2026-12-20: Repository practices: PRD, architecture, system design, build loop, slices, repo skills. Raya.
