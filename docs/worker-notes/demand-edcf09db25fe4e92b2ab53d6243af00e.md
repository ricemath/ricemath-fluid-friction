Plan: gate fails because tools/lint/ruff.toml was edited away from lint standard v1 (check_lints.py TEXTS) and python/ has ruff findings.
Step 1: restore ruff.toml to the exact standard text. Step 2: fix python/ findings with inline noqa / code fixes. Step 3: run ruff on python and the gate.
