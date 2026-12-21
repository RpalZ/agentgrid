---
name: anchor-program
description: How to write, build and test AgentGrid's Solana program with Anchor 1.x in this repository - project layout, account and PDA patterns, token transfers through the token interface, LiteSVM tests with clock control, and running everything on the spare laptop. Use whenever writing or changing code under programs/, writing program tests, or debugging a build or test failure.
---

# Anchor program

## Where things are

- Program: `programs/agentgrid_escrow/src/` in Anchor's modular layout: `lib.rs` (entry points only), `instructions.rs` plus `instructions/<name>.rs` (one file per instruction: its `Accounts` struct and `handle_<name>`), `state.rs`, `error.rs`, `events.rs`, `constants.rs`.
- Tests: Rust with LiteSVM in `programs/agentgrid_escrow/tests/` (Anchor 1.x default; they load the built `.so`, so `anchor test` builds first). One test file per instruction plus `e2e.rs` for the money-table paths.
- The design these follow: `docs/system-design.md`. Names in code match the names there (instructions, fields, states, errors).

## Build and test (never on the main laptop)

```bash
scripts/spare test          # sync to the spare laptop and run anchor test
scripts/spare check         # fmt + clippy -D warnings + build + tests
scripts/spare fmt           # cargo fmt there, formatted sources copied back
scripts/spare run <cmd>     # any command in the repo on the spare laptop
```

The toolchain (Rust, Solana CLI, Anchor via avm) lives only on the spare laptop. If a command is missing there, stop and tell Raya; do not install things on either laptop without a yes.

## Patterns to use

- **Look up the current API first.** Anchor changed between 0.30 and 1.x. Check the Anchor docs (Context7 `/websites/anchor-lang`) before writing an unfamiliar construct; do not write from memory.
- **Accounts:** `Account<'info, T>` for program state, `InterfaceAccount<'info, Mint/TokenAccount>` and `Interface<'info, TokenInterface>` for tokens, `Signer` for every party that must sign. No raw `AccountInfo` / `UncheckedAccount` without a `/// CHECK:` comment that says exactly why it is safe.
- **PDAs:** `seeds = [...]`, `bump` on init; store the bump in the account and use `bump = job.bump` afterwards.
- **Constraints over handler code:** `has_one`, `constraint = ... @ ErrorCode::X`, `token::mint`, `token::authority`, `associated_token::...`. State checks (`job.state == JobState::Delivered`) as constraints with a named error.
- **Moving tokens:** `token_interface::transfer_checked` with the mint's decimals. Out of the vault only in `claim`: signer seeds `["job", buyer, job_id_le, &[job.bump]]`. Into the vault: read the balance, transfer, `reload()`, require the balance rose by exactly the amount (I10).
- **Settlement is pull:** exits only set `buyer_owed` / `seller_owed` / `fee_owed` through the one `payout` function; `claim` moves tokens.
- **Closing:** the Job is never closed. The last `claim` closes the Vault with `token_interface::close_account`, rent to the buyer.
- **Time:** `Clock::get()?.unix_timestamp`; never accept a clock account from the caller.
- **Arithmetic:** `checked_add` / `checked_sub` with `ErrorCode::Overflow`; no `as` casts that can truncate.
- **Errors:** one named error per rejection in system-design §5; tests assert the exact error.

## Tests

- Each instruction: one happy-path test and one test per rejection.
- Deadlines: move the clock with LiteSVM's `set_sysvar::<Clock>()`; test both one second before and one second after each deadline.
- After every money-moving test, assert the balances of buyer, seller, fee receiver and vault (I1).
- Helpers (create mint, fund wallets, create job in state X) live in one `tests/common` module so tests read as the design.

## Deploy (Devnet)

- One command from the main laptop: `scripts/spare run 'bash scripts/devnet/deploy.sh'`. It builds, deploys, checks the upgrade authority and runs the pass and fail jobs. Record new runs in `docs/devnet.md`.
- Devnet only deploys **SBPF v3**. `anchor build` (Anchor 1.1) makes v0, which Devnet refuses with "sbpf_version ... not enabled". The script builds v3 with `cargo build-sbf --tools-version v1.58 --arch v3` and deploys with the Solana CLI 4.5.1 release; the active CLI on the spare laptop stays 3.1.10 for `anchor build` and the tests. Don't switch the active CLI to 4.x: it ships without `cargo-build-sbf`.
- The deployer needs about 3 SOL for a fresh deploy (rent of the 353 KB program), about 1 SOL more while the upload buffer exists. Devnet SOL comes from faucet.solana.com, which Raya does by hand. If a deploy fails mid-way, get the buffer's SOL back with `solana program close --buffers` (from the deployer key).
- Never deploy to mainnet; ask Raya before any deploy (slice-loop's stop rule).
