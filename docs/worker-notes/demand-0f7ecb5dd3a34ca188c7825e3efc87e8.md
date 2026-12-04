I will continue the existing CI gate implementation without changing its acceptance criteria.
I will reproduce retained failures and fix only gate and workflow code.
I will run prerequisite regressions and the declared full gate, recording outcomes here.
Initial prerequisite suite passed all 41 tests. Existing code includes JavaScript PATH and XLL fixes; full gate is running to reproduce any remaining failure.
Strengthened the target regression: an alternate installed toolchain must not mask a missing active target. It failed as expected before removing the automatic toolchain fallback; rerunning tests now.
Removed toolchain switching; all 41 regressions now pass, including alternate-toolchain masking coverage. Full gate has passed prerequisite checks and C, JavaScript, Python, and shell lint; Rust tests continue.
The first full gate was interrupted because gate.sh changed while Bash was executing it, shifting its read position. Syntax checks pass. Restarting the full gate against the final script.
Final-script prerequisite regressions are running within the restarted gate. No further gate edits will be made while it runs.
