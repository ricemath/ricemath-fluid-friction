Plan: gate fails because tools/lint/ruff.toml was edited away from lint standard v1 (check_lints.py TEXTS) and python/ has ruff findings.
Step 1: restore ruff.toml to the exact standard text. Step 2: fix python/ findings with inline noqa / code fixes. Step 3: run ruff on python and the gate.
- 2026-12-24T03:04:32Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-edcf09db25fe4e92b2ab53d6243af00e.md, python/pyrmathfluidfriction/_functions.py, python/pyrmathfluidfriction/_uncertain.py, tools/lint/ruff.toml.
