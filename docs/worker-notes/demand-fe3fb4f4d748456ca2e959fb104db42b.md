Fix the reported assistant checker type errors without changing checker behavior.
Read project rules and inspect the existing checker and focused validation commands.
Run focused checks for the checker; leave the full gate to merge tests as instructed.
Focused wrapper treated the lint command as a Rust selection and ran no tests; run pyright directly and select the Node test file next.
Reproduced both original Pyright errors, then typed the dynamically retrieved callable result; Ruff check/format pass and all four assistant Node tests pass through mw-test.
Finished: Pyright reports 0 errors, 0 warnings; all four focused assistant tests pass. The full gate and installed-wheel environment remain merge-check validation, per the run instructions.
