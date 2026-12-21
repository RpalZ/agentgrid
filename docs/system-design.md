# AgentGrid system design

Version 0.2, 20 Dec 2026 (0.1 plus the fixes from the first independent design review, see §7). Deep for M1 (the escrow program); later parts get their own sections as their milestone starts. The code must match this file; when they disagree, fix one of them in the same commit (see the `doc-sync` skill).

## 1. M1 escrow program: scope

Program `agentgrid_escrow`, Anchor 1.x, Solana Devnet. It holds a buyer's payment and a seller's deposit for one job and releases them only along the paths below. It knows nothing about bids, agents or sandboxes, and of the tests only their hash.

Terms: **price** is the buyer's payment, **deposit** the seller's stake, **checker** the key that posts verdicts (held by the broker from M2), **fee receiver** the wallet that receives forfeited deposits to pay for checks.

**Trust assumption (stated, not hidden).** The program cannot see whether the tests really passed. The verdict is trusted to the checker. What the program guarantees is narrower: the checker can only choose between the two payouts in §3, only for a delivered job, only before the deadline, and the tests' hash was fixed before bidding so anyone can re-run the check off-chain from the published tests and log. Spreading this trust (several checkers, re-runs by anyone) is roadmap, not M1.

**Second trusted party: the upgrade authority.** The program is upgradeable (initialize_config requires it), and whoever holds the upgrade key can deploy new code that empties every vault. On Devnet that is Raya's deployer key. Before any mainnet use, the upgrade authority moves to a multisig or the program is made immutable (security pass, 20 Dec 2026).

## 2. Accounts

### Config, PDA `["config"]`

| Field | Type | Meaning |
| --- | --- | --- |
| admin | Pubkey | May rotate admin, checker, fee receiver and min verdict window |
| checker | Pubkey | Checker copied into new jobs |
| fee_receiver | Pubkey | Fee receiver copied into new jobs |
| mint | Pubkey | The only payment token jobs may use (the Devnet test mint) |
| min_verdict_window | i64 | Shortest verdict window a buyer may set; long enough for the sandbox to run |
| bump | u8 | |

Created once by `initialize_config`, which must be signed by the program's upgrade authority (checked through the ProgramData account), so nobody can claim the config first.

### Job, PDA `["job", buyer, job_id (u64 little-endian)]`

| Field | Type | Meaning |
| --- | --- | --- |
| buyer, seller | Pubkey | seller is `Pubkey::default()` until awarded |
| mint | Pubkey | Equal to Config.mint at creation |
| job_id | u64 | Buyer-chosen, unique per buyer. The Job account is never closed, so an id can never be reused |
| price, deposit | u64 | Base units. deposit may be 0 (the experiment runs with and without it) |
| spec_hash | [u8; 32] | Hash of the plain-words checklist |
| tests_hash | [u8; 32] | Hash of the hidden tests, fixed at creation |
| delivery_hash | [u8; 32] | Hash of the seller's delivery, set by `deliver` |
| log_hash | [u8; 32] | Hash of the check's logs, set by `post_verdict` |
| checker, fee_receiver | Pubkey | Copied from Config at creation and confirmed by the buyer (`expected_*` arguments) |
| deliver_window, verdict_window | i64 | Seconds; bounds in §6 |
| created_at, accepted_at, delivered_at, settled_at | i64 | Unix seconds from the Clock sysvar; 0 = not yet |
| deliver_by, verdict_by | i64 | Deadlines, set when the state is entered |
| state | enum JobState | §3 |
| buyer_owed, seller_owed, fee_owed | u64 | Set when the job reaches a terminal state; each party withdraws its share with `claim` |
| bump, vault_bump | u8 | |

The Job stays on-chain after the job ends: it is the record of the checked job (rent about 0.004 SOL, Devnet). This removes the id-reuse problem and gives M2 an on-chain history to build reputation from.

### Vault, token account PDA `["vault", job]`

Authority is the Job PDA. Holds price, and from `accept` also the deposit. Emptied by the claims; closed (rent to the buyer) by the last `claim`.

## 3. State machine

```
           create_job (buyer locks price)
                  │
                  ▼
   cancel ◄──── Open ──── award(seller) ───► Awarded ──── cancel ───► Cancelled
  (buyer)                                    │
                                accept (seller locks deposit)
                                             ▼
                 expire_delivery ◄──── Accepted ──── deliver(hash) ───► Delivered
             (anyone, after deliver_by)                                 │      │
                    │                         post_verdict (checker) ───┘      └── expire_verdict
                    ▼                                │                         (anyone, after verdict_by)
          ExpiredNoDelivery                 Passed  or  Failed                         ▼
                                                                              ExpiredNoVerdict
   Terminal states: Cancelled, Passed, Failed, ExpiredNoDelivery, ExpiredNoVerdict.
   Entering one sets buyer_owed / seller_owed / fee_owed; then each party calls claim.
```

Settlement is **pull, not push**: a terminal transition only records who is owed what. No exit needs any party's token account, so no party can block an exit by closing, freezing or reassigning its own account.

| Exit | Price is owed to | Deposit is owed to |
| --- | --- | --- |
| cancel (Open, Awarded) | buyer | (none locked) |
| post_verdict pass | seller | seller |
| post_verdict fail | buyer | fee receiver |
| expire_delivery | buyer | fee receiver |
| expire_verdict | buyer | seller |

Any tokens in the vault beyond price + deposit (someone sent extra) are owed to the buyer.

## 4. Invariants (every test suite and review checks these)

- **I1 Vault accounting.** Before a terminal state the vault holds at least what is locked (price; price + deposit from Accepted). At the terminal transition buyer_owed + seller_owed + fee_owed equals the vault balance, surplus included. The vault is closed by the claim that empties it; a party that never claims keeps only its own share (and the vault's rent) waiting.
- **I2 Only three destinations.** Funds leave the vault only through `claim`, only to the buyer, seller or fee receiver of this job, each up to its owed amount. Never to the checker, the admin or a caller.
- **I3 Fixed exits.** Each state has only the exits in §3. Terminal states never change again; only claims follow.
- **I4 The deposit never reaches the buyer**, so a buyer gains nothing by writing tests nobody can pass.
- **I5 Nothing gets stuck.** Accepted and Delivered have a deadline after which anyone can end them; Open and Awarded the buyer can always cancel. No party and no outsider can make an exit or a claim of another party fail (pull settlement; surplus tolerated).
- **I6 The checker's power is narrow.** Only the job's checker can reach Passed or Failed, only from Delivered, only before verdict_by, choosing only between the two payouts in §3.
- **I7 Hashes are write-once and non-zero.** spec_hash and tests_hash at creation; delivery_hash at deliver; log_hash at verdict.
- **I8 Checked arithmetic.** Sums of amounts and every deadline use checked operations; overflow is an error, never a wrap.
- **I9 Every account is checked.** Job mint equals Config mint; each token account's mint matches; the token program owns the mint; PDAs are derived from their seeds, never taken on trust.
- **I10 What arrived is what was sent.** Each transfer into the vault must raise its balance by exactly the amount sent (balance after minus balance before), so transfer fees or hooks cannot shrink the escrow unnoticed, and a stranger's extra tokens cannot block `accept`.
- **I11 Distinct roles.** In one job, buyer, seller, checker and fee receiver are four different keys.

## 5. Instructions

| Instruction | Signer | From state | Checks (besides I9) | Effect |
| --- | --- | --- | --- | --- |
| initialize_config(checker, fee_receiver, min_verdict_window) + mint account | upgrade authority | none | Config does not exist; checker ≠ fee_receiver, neither default; mint has no freeze authority and no Token-2022 extensions (82-byte mint); window within bounds | Creates Config |
| update_config(new_admin, checker, fee_receiver, min_verdict_window) | admin | any | checker ≠ fee_receiver, neither default; new_admin not default; window within bounds | Rotates for new jobs only; mint is fixed |
| create_job(CreateJobArgs: job_id, price, deposit, spec_hash, tests_hash, deliver_window, verdict_window, expected_checker, expected_fee_receiver) | buyer | none | price > 0; price + deposit fits in u64; hashes non-zero; expected_* equal Config; buyer ≠ checker, ≠ fee receiver; windows within §6 | Creates Job and Vault, moves price into Vault (I10), copies checker and fee receiver → Open |
| award(seller) | buyer | Open | seller ≠ buyer, ≠ default, ≠ job.checker, ≠ job.fee_receiver | → Awarded |
| accept() | seller | Awarded | signer = job.seller | Moves deposit into Vault (I10); deliver_by = now + deliver_window → Accepted |
| cancel() | buyer | Open, Awarded | | buyer_owed = vault balance → Cancelled |
| deliver(delivery_hash) | seller | Accepted | now ≤ deliver_by; hash non-zero | verdict_by = now + verdict_window → Delivered |
| post_verdict(passed, log_hash) | job.checker | Delivered | now ≤ verdict_by; log_hash non-zero | Owed amounts per §3 → Passed or Failed |
| expire_delivery() | anyone | Accepted | now > deliver_by | Owed amounts per §3 → ExpiredNoDelivery |
| expire_verdict() | anyone | Delivered | now > verdict_by | Owed amounts per §3 → ExpiredNoVerdict |
| claim() | buyer, seller or fee receiver | terminal | signer's owed amount > 0; rent account = job.buyer | Pays the signer's owed amount (the buyer's also includes any surplus beyond total owed) to a token account of job.mint the signer chooses; sets it to 0; when nothing is owed and the vault is empty after the claim, closes the vault, rent to the buyer |

Owed amounts are computed in one function (`payout`) from the exit and the vault balance, so §3's table lives in exactly one place in code. Every transition emits an event (JobCreated, JobAwarded, JobAccepted, JobCancelled, JobDelivered, VerdictPosted, JobExpired, Claimed). VerdictPosted carries the job, passed, tests_hash and log_hash; the broker publishes the revealed tests and the log at a place derived from those hashes so anyone can re-run the check.

## 6. Constants

| Name | Value | Why |
| --- | --- | --- |
| MIN_WINDOW | 60 s | Shortest deliver window; a Devnet round trip |
| MAX_WINDOW | 30 days | Money never locked for long |
| MAX_DELIVER_WINDOW_NO_DEPOSIT | 24 h | With deposit 0 a seller risks nothing, so it may hold the buyer's price only briefly. A default guard for the buyer, not a security property: the buyer chooses the window, and a 1-unit deposit lifts the cap |
| min_verdict_window | Config, default 1 h | The sandbox needs time; a buyer cannot set a window so short that every job times out into a refund |
| Hash | SHA-256, 32 bytes | Re-computable by anyone with standard tools |

## 7. Decisions and open points for M1

- **Deadlines are relative** (windows start when the state is entered), so a slow award does not eat the seller's delivery time.
- **Review of 20 Dec 2026** (independent subagent, 9 findings, all accepted): pull settlement with `claim` (a party could block push payouts by breaking its own token account); I10 measures the increase, not the total, and surplus goes to the buyer (a stranger could lock a job by sending 1 unit); one mint fixed in Config (a buyer-chosen Token-2022 mint could drain or freeze the vault); the on-chain "revealed tests hash" check was removed because it proved nothing, and the trust in the checker is stated in §1 instead; distinct roles (I11); buyer confirms checker and fee receiver (`expected_*`) and the admin can be rotated; Job accounts are never closed (ids could be reused, mixing up records); min verdict window and a short deliver cap without a deposit.
- **Decided 21 Dec 2026 (Raya): keep and disclose.** A failed seller's deposit goes to AgentGrid's fee receiver, and AgentGrid says so openly (docs, deck, demo). The deposit is sized to one check's cost, so AgentGrid breaks even on a fail rather than profiting. Background: The checker and the fee receiver are both AgentGrid, so a fail moves the seller's deposit to AgentGrid. The deposit is sized at about one check's cost, so the gain is small, but it is a conflict of interest that judges may raise. Options: (a) keep it and say so (contest); (b) send forfeited deposits to a burn or public-goods address so AgentGrid never gains from a fail; (c) refund the deposit minus the measured check cost. Code keeps it in `payout`, so it is a one-line change.
- **Decided 21 Dec 2026 (Raya): deposit on no-delivery goes to the fee receiver**, like a failed check, although no check ran. Refunding the seller would make walking away from a won job free while the buyer's price sits locked.
- **Not in M1:** the per-checked-job fee (AG9), disputes, bids, several checkers.

## 8. M1 tests (Rust, LiteSVM)

Built 20 Dec 2026: 73 tests (`programs/agentgrid_escrow/tests/`: config, create_job, lifecycle, claim, e2e, accounts; payout unit tests in `src/payout.rs`). Security pass (S1.10, independent reviewer): verdict pass; fixes applied: claim destination may not be the vault (Anchor 1.x also rejects it as a duplicate writable account, error 2040), ConfigUpdated event, fee receiver and mint in JobCreated, tests for vault substitution and the wrong token program, upgrade authority named as a trusted party in §1.


LiteSVM runs the program in-process and can set the Clock, which the deadline tests need. Per instruction: the happy path, and each rejection in §5's Checks column. Plus end-to-end paths for every row of §3's table, each asserting I1 and the final balances of all three parties after their claims. Attack tests: a stranger sends tokens to the vault in every state; a party closes or freezes its own token account before an exit; same key in two roles; admin rotates the checker before `create_job` lands. Tests run on the spare laptop through `scripts/spare test`.

## 9. Later sections (filled when the milestone starts)

- M2 broker: job board, sealed bids with commit-reveal, sandbox runner, verdict posting, publishing tests and logs, SDK.
- M2b pre-test phase: consultant, red team, price band.
- M3 experiment harness: configs, seeds, pairings, metrics.
