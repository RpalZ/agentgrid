# Slices

The backlog the build loop works from ([`loop.md`](loop.md)). Status: `todo`, `doing`, `done`, `blocked`. One `doing` at a time. Design references point into [`system-design.md`](system-design.md).

## M1 escrow program (due 3 Jan 2027)

| Id | Slice | Design | Needs | Status |
| --- | --- | --- | --- | --- |
| S1.0 | Toolchain on the spare laptop; `anchor init` scaffold (LiteSVM tests); `scripts/spare check` green on the empty program | architecture "Where things run" | Raya runs the installer | done |
| S1.1 | Config: `initialize_config` (upgrade authority only; mint, min verdict window), `update_config` (admin only, admin rotation) | §2 Config, §5 | S1.0 | done |
| S1.2 | `create_job`: Job + Vault PDAs, price locked, balance-increase check (I10), Config mint, `expected_*`, distinct roles (I11), window bounds, non-zero hashes | §2 Job, §5, §6 | S1.1 | done |
| S1.3 | `award` (distinct roles) and `cancel` (Open/Awarded); the `payout` function and owed amounts | §3, §5 | S1.2 | done |
| S1.4 | `accept`: deposit locked, deliver_by set; deposit 0 allowed with the 24 h deliver cap | §5, §6 | S1.3 | done |
| S1.5 | `deliver`: delivery hash, verdict_by set, rejects after deliver_by | §5 | S1.4 | done |
| S1.6 | `post_verdict`: job checker only, before verdict_by, pass and fail owed amounts | §3 table, §5, I4, I6 | S1.5 | done |
| S1.7 | `expire_delivery` and `expire_verdict`, callable by anyone, clock-driven tests | §3, §5, I5 | S1.6 | done |
| S1.8 | `claim` (pull settlement, surplus to buyer, last claim closes the vault) and events for every transition | §3, §5, I1, I2, I5 | S1.7 | done |
| S1.9 | End-to-end tests for every row of §3's table with claims, asserting I1 and all three balances; the attack tests in §8; Token-2022 mint variant | §4, §8 | S1.8 | done |
| S1.10 | Full `escrow-security` pass over the whole program; fix findings | loop.md Gates | S1.9 | done |
| S1.11 | Devnet deploy, test mint, a scripted job run end to end on Devnet (`scripts/devnet/run-job.mjs`); program id in README | architecture | S1.10, Raya's goal "complete m1" (20 Dec) | done 21 Dec: deployed as SBPF v3, pass and fail jobs run on Devnet, see `docs/devnet.md` |
