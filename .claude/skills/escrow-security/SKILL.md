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
9. **Closing:** the Job is never closed; the vault is closed only by the claim that empties it, and only when every owed amount is 0.
10. **State checks:** every handler checks the state it starts from; terminal states have no exits; only `claim` acts on them.
11. **Clock:** time comes from `Clock::get()`; windows are long enough (≥ 60 s) that validator clock drift does not matter.
12. **Token-2022 extensions:** a mint with a permanent delegate, freeze authority or transfer hook can drain, freeze or block the vault, and I10 does not catch these. Jobs may only use Config.mint; check `job.mint == config.mint` and that the Devnet test mint has none of these extensions.
13. **Config front-running:** `initialize_config` checks the upgrade authority through ProgramData.
14. **Remaining accounts:** not used; if they appear, each one is validated.
15. **Errors and events:** every rejection returns its named error; every state change emits its event with the job key.
16. **Donation griefing:** anyone can send tokens to any token account. No check may require an exact *total* balance, and no close may fail because of surplus (measure increases; sweep surplus to the buyer).
17. **Push payouts:** a recipient can close, freeze or (legacy SPL Token) reassign its own token account. An exit must never depend on paying a party directly; use owed amounts and `claim`.
18. **Role collisions:** one key in two roles (buyer = checker is self-approval; buyer = fee receiver breaks I4; seller = fee receiver makes a fail free). Check I11 wherever a role is set.
19. **Config changes in flight:** a value the user relies on (checker, fee receiver) is confirmed by the user's own argument, so an admin change between signing and landing makes the transaction fail instead of binding the user to new terms.
20. **Account reuse:** a PDA that can be closed and re-created with the same seeds mixes up history; either never close it or add a nonce to the seeds.
21. **Upgrade authority:** whoever can upgrade the program can drain it. Print and check the upgrade authority on every deploy; multisig or immutable before mainnet.
22. **Order of checks:** Anchor creates `init` accounts before it runs other fields' custom constraints, and rejects duplicate writable accounts itself (error 2040). Do not rely on a custom constraint on a later field to stop an `init` CPI.

## Full pass (before Devnet deploy and before the demo)

Run the list over the whole program, not just the diff. Then try to break it: write a test for each attack you can think of (wrong signer, wrong recipient, early and late timing, duplicate accounts, zero amounts, max amounts). Add any new bug class you find to this list.
