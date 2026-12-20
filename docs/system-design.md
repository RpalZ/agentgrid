# AgentGrid system design

Version 0.1, 20 Dec 2026. Deep for M1 (the escrow program); later parts get their own sections as their milestone starts. The code must match this file; when they disagree, fix one of them in the same commit (see the `doc-sync` skill).

## 1. M1 escrow program: scope

Program `agentgrid_escrow`, Anchor 1.x, Solana Devnet. It holds a buyer's payment and a seller's deposit for one job and releases them only along the paths below. It knows nothing about bids, agents, sandboxes or tests beyond their hashes.

Terms: **price** is the buyer's payment, **deposit** the seller's stake, **checker** the key that posts verdicts (held by the broker from M2), **fee receiver** the wallet that receives forfeited deposits to pay for checks.

## 2. Accounts

### Config, PDA `["config"]`

| Field | Type | Meaning |
| --- | --- | --- |
| admin | Pubkey | May rotate checker and fee receiver |
| checker | Pubkey | Default checker copied into new jobs |
| fee_receiver | Pubkey | Default fee receiver copied into new jobs |
| bump | u8 | |

Created once by `initialize_config`, which must be signed by the program's upgrade authority (checked through the ProgramData account), so nobody can claim the config first.

### Job, PDA `["job", buyer, job_id (u64 little-endian)]`

| Field | Type | Meaning |
| --- | --- | --- |
| buyer, seller | Pubkey | seller is `Pubkey::default()` until awarded |
| mint | Pubkey | The payment token (Devnet test mint standing in for USDC) |
| job_id | u64 | Buyer-chosen, unique per buyer |
| price, deposit | u64 | Base units. deposit may be 0 (the experiment runs with and without it) |
| spec_hash | [u8; 32] | Hash of the plain-words checklist |
| tests_hash | [u8; 32] | Hash of the hidden tests, fixed at creation |
| delivery_hash | [u8; 32] | Hash of the seller's delivery, set by `deliver` |
| log_hash | [u8; 32] | Hash of the check's logs, set by `post_verdict` |
| checker, fee_receiver | Pubkey | Copied from Config at creation: both parties agree to this checker; a later rotation does not touch running jobs |
| deliver_window, verdict_window | i64 | Seconds; bounds in §6 |
| created_at, accepted_at, delivered_at, settled_at | i64 | Unix seconds from the Clock sysvar; 0 = not yet |
| deliver_by, verdict_by | i64 | Deadlines, set when the state is entered |
| state | enum JobState | §3 |
| bump, vault_bump | u8 | |

### Vault, token account PDA `["vault", job]`

Authority is the Job PDA. Holds price, and from `accept` also the deposit. Closed when the job reaches a terminal state; its rent goes to the buyer.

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
   Terminal states: Cancelled, Passed, Failed, ExpiredNoDelivery, ExpiredNoVerdict → close_job (buyer)
```

Where the money goes on each exit:

| Exit | Price goes to | Deposit goes to |
| --- | --- | --- |
| cancel (Open, Awarded) | buyer | (none locked) |
| post_verdict pass | seller | seller |
| post_verdict fail | buyer | fee receiver |
| expire_delivery | buyer | fee receiver |
| expire_verdict | buyer | seller |

## 4. Invariants (every test suite and review checks these)

- **I1 Vault balance.** Open/Awarded: exactly price. Accepted/Delivered: exactly price + deposit. Terminal: vault closed.
- **I2 Only three destinations.** Funds leave the vault only to this job's buyer, seller or fee receiver token account. Never to the checker, the admin or the caller.
- **I3 Fixed exits.** Each state has only the exits in §3. Terminal states never change again.
- **I4 The deposit never reaches the buyer**, so a buyer gains nothing by writing tests nobody can pass.
- **I5 Nothing gets stuck.** Every state where the buyer is not in control (Accepted, Delivered) has a deadline after which anyone can end it. Open and Awarded the buyer can always cancel.
- **I6 The checker's power is narrow.** Only the job's checker can reach Passed or Failed, only from Delivered, only before verdict_by, and only with the revealed tests' hash equal to tests_hash.
- **I7 Hashes are write-once.** spec_hash and tests_hash at creation; delivery_hash at deliver; log_hash at verdict. All non-zero.
- **I8 Checked arithmetic.** price + deposit and every deadline use checked operations; overflow is an error, never a wrap.
- **I9 Every account is checked.** Mint equals job.mint; each token account's mint and authority match the party; the token program owns the mint; PDAs are derived from their seeds, never taken on trust.
- **I10 What arrived is what was promised.** After each deposit into the vault the program reloads the vault and requires the exact expected balance, so Token-2022 transfer fees or hooks cannot shrink the escrow unnoticed.

## 5. Instructions

| Instruction | Signer | From state | Checks (besides I9) | Effect |
| --- | --- | --- | --- | --- |
| initialize_config(checker, fee_receiver) | upgrade authority | none | Config does not exist | Creates Config |
| update_config(checker, fee_receiver) | admin | any | | Rotates defaults for new jobs only |
| create_job(job_id, price, deposit, spec_hash, tests_hash, deliver_window, verdict_window) | buyer | none | price > 0; hashes non-zero; windows within bounds | Creates Job and Vault, moves price into Vault (I10), copies checker and fee receiver → Open |
| award(seller) | buyer | Open | seller ≠ buyer, ≠ default, ≠ checker | → Awarded |
| accept() | seller | Awarded | signer = job.seller | Moves deposit into Vault (I10); deliver_by = now + deliver_window → Accepted |
| cancel() | buyer | Open, Awarded | | Price → buyer; Vault closed → Cancelled |
| deliver(delivery_hash) | seller | Accepted | now ≤ deliver_by; hash non-zero | verdict_by = now + verdict_window → Delivered |
| post_verdict(passed, revealed_tests_hash, log_hash) | job.checker | Delivered | now ≤ verdict_by; revealed = tests_hash; log_hash non-zero | Pays per §3; Vault closed → Passed or Failed |
| expire_delivery() | anyone | Accepted | now > deliver_by | Price → buyer, deposit → fee receiver; Vault closed → ExpiredNoDelivery |
| expire_verdict() | anyone | Delivered | now > verdict_by | Price → buyer, deposit → seller; Vault closed → ExpiredNoVerdict |
| close_job() | buyer | terminal | | Job account closed, rent → buyer |

Recipient token accounts are the associated token accounts of buyer, seller and fee receiver for job.mint, and must already exist (the SDK creates them). Every transition emits an event (JobCreated, JobAwarded, JobAccepted, JobCancelled, JobDelivered, VerdictPosted, JobExpired, JobClosed) so the broker can rebuild each agent's record of checked jobs.

## 6. Constants

| Name | Value | Why |
| --- | --- | --- |
| MIN_WINDOW | 60 s | Long enough for a Devnet round trip |
| MAX_WINDOW | 30 days | Money never locked for long |
| Hash | SHA-256, 32 bytes | Re-computable by anyone with standard tools |

## 7. Decisions and open points for M1

- **Deadlines are relative** (windows start when the state is entered), so a slow award does not eat the seller's delivery time.
- **A tests-hash mismatch blocks the verdict** rather than failing the seller. The job then times out: buyer refunded, deposit back to the seller. Disputes proper come in M2.
- **Open: deposit on no-delivery.** It goes to the fee receiver like a failed check, although no check ran. Alternative: back to the seller (weaker incentive to deliver). Raya to decide; the code keeps it in one place (`payout` table) so it is a one-line change.
- **Not in M1:** the per-checked-job fee (AG9), disputes, bids, the job record as an account (events are the record for now).

## 8. M1 tests (Rust, LiteSVM)

LiteSVM runs the program in-process and can set the Clock, which the deadline tests need. Per instruction: the happy path, and each rejection in §5's Checks column. Plus end-to-end paths for every row of §3's money table, each asserting I1 and the final balances of all three parties. Tests run on the spare laptop through `scripts/spare test`.

## 9. Later sections (filled when the milestone starts)

- M2 broker: job board, sealed bids with commit-reveal, sandbox runner, verdict posting, SDK.
- M2b pre-test phase: consultant, red team, price band.
- M3 experiment harness: configs, seeds, pairings, metrics.
