Fix the reported assistant checker type errors without changing checker behavior.
Read project rules and inspect the existing checker and focused validation commands.
Run focused checks for the checker; leave the full gate to merge tests as instructed.
Focused wrapper treated the lint command as a Rust selection and ran no tests; run pyright directly and select the Node test file next.
