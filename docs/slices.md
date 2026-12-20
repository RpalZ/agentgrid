# Slices

The backlog the build loop works from ([`loop.md`](loop.md)). Status: `todo`, `doing`, `done`, `blocked`. One `doing` at a time. Design references point into [`system-design.md`](system-design.md).

## M1 escrow program (due 3 Jan 2027)

| Id | Slice | Design | Needs | Status |
| --- | --- | --- | --- | --- |
| S1.0 | Toolchain on the spare laptop; `anchor init` scaffold (LiteSVM tests); `scripts/spare check` green on the empty program | architecture "Where things run" | Raya runs the installer | blocked |
| S1.1 | Config: `initialize_config` (upgrade authority only), `update_config` (admin only) | §2 Config, §5 | S1.0 | todo |
| S1.2 | `create_job`: Job + Vault PDAs, price locked, exact-balance check (I10), bounds and non-zero hashes | §2 Job, §5, §6 | S1.1 | todo |
| S1.3 | `award` and `cancel` (Open/Awarded), vault closed on cancel | §3, §5 | S1.2 | todo |
| S1.4 | `accept`: deposit locked, deliver_by set; deposit 0 allowed | §5 | S1.3 | todo |
| S1.5 | `deliver`: delivery hash, verdict_by set, rejects after deliver_by | §5 | S1.4 | todo |
| S1.6 | `post_verdict`: checker only, tests-hash match, pass and fail payouts | §3 money table, §5, I4, I6 | S1.5 | todo |
| S1.7 | `expire_delivery` and `expire_verdict`, callable by anyone, clock-driven tests | §3, §5, I5 | S1.6 | todo |
| S1.8 | `close_job` and events for every transition | §5 | S1.7 | todo |
| S1.9 | End-to-end tests for every row of the money table, asserting I1 and all three balances; Token-2022 mint variant | §4, §8 | S1.8 | todo |
| S1.10 | Full `escrow-security` pass over the whole program; fix findings | loop.md Gates | S1.9 | todo |
| S1.11 | Devnet deploy, test mint, a scripted job run end to end on Devnet; program id in README | architecture | S1.10, Raya's yes to deploy | todo |
