# The build loop

How every coding session in this repository works, for Claude, Codex or any other agent. One **slice** (a small piece of behaviour from [`slices.md`](slices.md)) per loop. The skill `slice-loop` runs it step by step.

```
 1 Pick ──► 2 Spec ──► 3 Red ──► 4 Green ──► 5 Check ──► 6 Review ──► 7 Sync ──► 8 Commit
   ▲                                │           │            │
   │                                └── fails ──┴── fix ◄────┘
   └────────────────────────── next slice ◄──────────────────────────────────────────┘
```

1. **Pick.** Take the top `todo` slice in `slices.md` whose dependencies are `done`. Mark it `doing`. Never two slices at once.
2. **Spec.** Re-read the slice's lines in `system-design.md`. If the design is unclear or wrong, stop and fix the design first (and say so); code never quietly diverges from the design.
3. **Red.** Write the tests for the slice first: the happy path and every rejection the design lists. Run them; they must fail for the right reason.
4. **Green.** Write the smallest code that makes them pass. Follow the `anchor-program` skill.
5. **Check.** `scripts/spare check` runs format, lint (clippy, warnings are errors), build and the full test suite on the spare laptop. All green, or back to 4. At most three attempts on the same failure, then stop and write down what is blocking.
6. **Review.** A separate reviewer (a subagent that did not write the code) reads the diff against `system-design.md` and the `escrow-security` checklist, and answers pass or fix with specific lines. Fixes go back through 5. Any slice that moves money gets this review; pure docs or tooling slices may skip it.
7. **Sync.** Run the `doc-sync` skill: design, slices, decisions and README match the code.
8. **Commit.** One commit per slice: `<area>: <what>` plus the slice id, e.g. `escrow: accept locks deposit (S1.4)`. Mark the slice `done`.

## Gates (a human looks)

- End of each milestone: the milestone check from Automata's align card (`brain/align/2026-12-20-agentgrid-m1-repo.md`), compared with the PRD.
- Before any Devnet deploy and before the demo: a full security pass with `escrow-security` over the whole program, not just the last diff.
- Any change to an invariant in `system-design.md` §4 needs Raya's yes.

## Rules for the loop

- Tests come before code, every time. A bug fix starts with a test that reproduces it.
- No new dependency without a line in `decisions.md`.
- Never commit keypairs, seed phrases, `.env` files or RPC keys.
- If the loop finds work outside the slice, add it to `slices.md` as a new slice; do not do it now.
- Each session ends with the repo green and `slices.md` honest about what is done.
