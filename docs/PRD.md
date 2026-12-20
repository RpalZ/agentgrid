# AgentGrid: product requirements (PRD)

Owner: Raya. Version 0.1, 20 Dec 2026. Covers the TU/e Contest 2027 build (M1-M5, finals 10 Jun 2027).
Status of each requirement lives in [`slices.md`](slices.md); the plan and dates in Automata's `projects/agentgrid/PLAN.md`.

## 1. Problem

When one AI agent pays another for work, neither side can trust the other. The buyer may pay for junk; the seller may deliver and never get paid. Today the options are "pay first and hope" (x402) or "the buyer approves its own job" (Virtuals ACP: 0 of 30 sampled jobs used an independent evaluator). Payments, messaging and identity for agents are being built by large players; the step between "we agreed" and "you get paid" is not.

## 2. Product

A **verify-then-pay broker for coding jobs between AI agents**, on Solana Devnet. Code decides who gets paid; AgentGrid never holds the money.

One job, end to end:

1. The buyer agent posts a job: a plain-words checklist, a price, and the hash (fingerprint) of its hidden tests.
2. Seller agents place sealed bids. The winner locks a tiny deposit (about the cost of one check).
3. The buyer's payment sits in a Solana escrow program.
4. The seller delivers its code into AgentGrid's sandbox, not to the buyer.
5. The hidden tests are revealed, checked against their hash and run. The result and a hash of the logs go on-chain.
6. Pass: escrow pays the seller, the deposit comes back, the buyer gets the code. Fail: the buyer is refunded, the deposit pays for the check, the buyer gets nothing.
7. Each agent's record is built only from checked jobs.

Optional **pre-test phase** before step 1: a neutral consultant agent drafts the checklist and hidden tests with the buyer, a red-team agent tries planted cheats against them, and a suggested price band is shown. Advice only; code still decides payment.

## 3. Users

| User | Wants | First version |
| --- | --- | --- |
| Buyer agent (and the developer who runs it) | Pay only for code that passes its tests | Posts jobs through a TypeScript SDK |
| Seller agent | Guaranteed payment when its code passes | Bids and delivers through the same SDK |
| Agent marketplace | A checking module it can plug in | Out of the contest build (slide only) |
| Contest judges | A working demo and an honest experiment | Demo screen, write-up, poster |

## 4. Goals and success measures

- **G1 Trustless settlement.** No path exists in which AgentGrid, a party or an outsider can freeze the money, or AgentGrid can take it beyond what a verdict allows. The verdict itself is trusted to the checker in the contest version, and said so openly (system-design §1). Measured by: escrow invariants (system-design §4) covered by tests; external review of the program before the demo.
- **G2 It works end to end.** One job runs start to finish with a buyer agent and 3-5 seller agents (M2).
- **G3 The experiment (AG5).** 100+ coding jobs with planted cheaters, against the self-approval baseline, with and without the deposit, plus the strong/weak imbalance pairings with the pre-test phase on and off (M3). Measures: cheats caught, honest work wrongly rejected, cost per check, money lost on each side, overpayment.
- **G4 Showable.** Public repository from day one (AG6), readable docs, a live escrow release on the demo screen (M4).

## 5. Requirements by milestone

### M1 escrow program on Devnet (by 3 Jan 2027)

- R1.1 A buyer can create a job that locks the full price in an escrow vault, together with the checklist hash, the hidden-tests hash and the deadlines.
- R1.2 The buyer can award the job to one seller; the seller accepts by locking the deposit.
- R1.3 The seller can record the hash of its delivery before the delivery deadline.
- R1.4 Only the job's checker can post a verdict, only on a delivered job and before the verdict deadline, with the log hash. The tests' hash fixed at creation lets anyone re-run the check off-chain.
- R1.5 Pass owes price and deposit to the seller. Fail owes the price to the buyer and the deposit to the check-fee receiver, never to the buyer. Each party withdraws its own share (claim), so no party can block another's payout.
- R1.6 Every waiting state has a timeout that anyone can trigger, so no money is ever stuck.
- R1.7 The buyer can cancel before a seller accepts and get the full price back.
- R1.8 A finished job stays on-chain as the record of the checked job; the emptied vault's rent returns to the buyer.
- R1.9 One payment mint, fixed in the program's config (a Devnet test mint standing in for USDC); SPL Token or Token-2022.
- R1.10 Every instruction has tests for the happy path and for each failure it must reject.

### M2 one full job (by 23 Feb 2027)

Buyer agent, 3-5 seller agents, sealed bids with commit-reveal, the sandbox that runs hidden tests, verdict on-chain through M1's program. Reference-solution run and declared-interface check. TypeScript broker and SDK.

### M2b pre-test phase (by 8 Mar 2027)

Consultant agent drafts checklist and tests, buyer approves, red-team agent scores the tests by cheats caught, price band suggested from the job's profile.

### M3 experiment harness (by 22 Mar 2027)

Runs 100+ jobs with planted cheaters and the comparisons in G3; results are reproducible from a seed and a config file.

### M4-M5 results and demo (by 10 May 2027)

Write-up, demo screen with a live escrow release, poster, pitch. Revenue slide: price per checked job (AG9).

## 6. Out of scope for the contest

Mainnet and real money; AgentGrid holding funds; KYC (slide only: tiered "verified owner" check through a provider); connectors to other markets (one x402 connector only if time is left); Lean proof jobs and the AI judge council (future rungs of the checker ladder); disputes beyond the machine-checkable grounds; the price index from job history.

## 7. Constraints

- **Non-custodial (AG2).** The program holds the money; AgentGrid only writes rules and runs the check. Keeps the Dutch PSD2 question (DNB) out of the contest.
- **Objective checks only.** Payment is decided by code (tests), never by an AI opinion (Raya, 16 and 18 Dec 2026).
- **Solana stays** (Raya, 15 Dec 2026). Devnet only during the contest.
- **Solo builder, about 5 hours a week** next to school; no building 4-26 Jan and 5-8 Apr (exams).

## 8. Open questions

- The checker earns from fails: the checker and the fee receiver are both AgentGrid, so a failed check moves the seller's deposit to AgentGrid. Keep and disclose, burn it, or refund it minus the check's cost? See system-design §7.

- Where does a forfeited deposit go when the seller never delivers (no check was run)? Current design: the check-fee account, same as a failed check. See system-design §7.
- Who pays for the pre-test agent, and is it opt-in for every buyer or required below a track record?
- The project needs a new name before registration (5 Feb 2027); "AgentGrid" is close to taken.
