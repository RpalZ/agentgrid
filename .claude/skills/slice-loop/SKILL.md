---
name: slice-loop
description: Run AgentGrid's build loop for one slice - pick, spec, failing tests, code, check on the spare laptop, independent review, doc sync, commit. Use at the start of every coding session in this repository and whenever someone says "next slice", "continue M1", "build S1.x", "keep going" or asks to implement anything in the escrow program, broker or harness.
---

# Slice loop

The full loop and its gates are in `docs/loop.md`. This is the checklist to follow.

1. **Orient.** Read `docs/slices.md`. If a slice is `doing`, finish it. Otherwise take the top `todo` whose dependencies are `done`, set it to `doing`.
2. **Spec.** Read the system-design sections the slice points to. Write down in two or three lines what the slice will do and which rejections it must test. If the design is unclear, fix `docs/system-design.md` first and say so in the reply.
3. **Red.** Write the tests first (the `anchor-program` skill says where and how). Run `scripts/spare test`. They must fail, and fail because the behaviour is missing, not because of a typo.
4. **Green.** Smallest code that passes. Run `scripts/spare test` until green.
5. **Check.** `scripts/spare check` (fmt, clippy with warnings as errors, build, all tests). At most three tries on the same failure; then mark the slice `blocked` with the reason and stop.
6. **Review.** For any slice that moves money or changes a check: start one reviewer subagent that did not write the code. Give it the diff (`git diff`), `docs/system-design.md` and `.claude/skills/escrow-security/SKILL.md`, and ask for `pass` or `fix` with file:line reasons. Apply fixes, then back to step 5. Never review your own code as the only review.
7. **Sync.** Run the `doc-sync` skill.
8. **Commit.** `git add` the slice's files by name (never `-A`), commit as `<area>: <what> (S<id>)`, set the slice to `done`.
9. **Report** in three lines: slice done, tests added, anything new added to `slices.md`. Then the next slice, unless the session's time is up.

Stop and ask Raya before: changing an invariant in system-design §4, adding a dependency, deploying to Devnet, or anything that spends real money.
