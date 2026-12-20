---
name: escrow-security
description: Security checklist for AgentGrid's Solana escrow program - the known Solana and Anchor bug classes plus AgentGrid's own invariants I1-I10. Use for every review of code that moves money or changes a check, for the full security pass before any Devnet deploy or demo, and whenever someone asks "is this safe", "security review" or "audit the program".
---

# Escrow security

Read `docs/system-design.md` §4 (invariants) first. Go through every item below for each instruction in scope. Report each finding as `file:line — item — what goes wrong — fix`. End with `pass` (no findings left) or `fix`.

## AgentGrid invariants

- I1-I10 in system-design §4 hold for this instruction. For each money path, name who can receive funds and confirm it is only buyer, seller or fee receiver of *this* job.
- The deposit can never reach the buyer (I4).
- Every non-terminal state the buyer does not control can be ended by anyone after a deadline (I5).

## Solana and Anchor bug classes

1. **Missing signer check:** every party that authorises a change is a `Signer` and matches the stored key (`has_one` or constraint).
2. **Missing owner / type check:** program accounts are `Account<T>` (discriminator and owner checked); no `AccountInfo` used as data.
3. **Account substitution:** each token account's mint and authority are constrained; recipients are the expected associated token accounts, not any account the caller picks.
4. **Duplicate accounts:** the same account passed twice (buyer token = seller token, fee = seller) cannot break the accounting.
5. **PDA issues:** seeds include everything that makes the account unique (buyer and job_id); canonical bump stored and reused; no seed collision between Config, Job and Vault.
6. **Arbitrary CPI:** the token program is `Interface<TokenInterface>` and must own the mint; no CPI to a program id taken from the caller.
7. **Arithmetic:** checked operations; no truncating casts; deadlines cannot overflow with MAX_WINDOW.
8. **Re-initialisation:** `init`, never `init_if_needed`, for Config, Job and Vault.
9. **Closing:** closed accounts are emptied and their data zeroed by Anchor's `close`; the vault is empty before `close_account`; a closed Job cannot be revived and used again in the same transaction.
10. **State checks:** every handler checks the state it starts from; terminal states have no exits except `close_job`.
11. **Clock:** time comes from `Clock::get()`; windows are long enough (≥ 60 s) that validator clock drift does not matter.
12. **Token-2022 extensions:** transfer fee and transfer hook are caught by the exact-balance check (I10); permanent delegate and freeze authority on the mint can still drain or freeze a vault. Devnet test mint has neither; record this as an accepted risk until a mint allowlist exists.
13. **Config front-running:** `initialize_config` checks the upgrade authority through ProgramData.
14. **Remaining accounts:** not used; if they appear, each one is validated.
15. **Errors and events:** every rejection returns its named error; every state change emits its event with the job key.

## Full pass (before Devnet deploy and before the demo)

Run the list over the whole program, not just the diff. Then try to break it: write a test for each attack you can think of (wrong signer, wrong recipient, early and late timing, duplicate accounts, zero amounts, max amounts). Add any new bug class you find to this list.
