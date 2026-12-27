# demand-b33315 notes
- Plan: drop registry version numbers and release dates from the install lines and release sentences of the README and docs pages.
- Add a gate check in tools/ that refuses a three-part version on an install line.
- Keep Go tags, crate requirement strings, archive names, least language version, CHANGELOG.md, and not-yet sentences.
- Edited README lines 30, 43, 44. Added tools/check_install_lines.py and its gate step. Self-test passes; old README fails the check.
