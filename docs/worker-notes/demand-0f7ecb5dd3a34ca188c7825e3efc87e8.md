I will continue the existing CI gate implementation without changing its acceptance criteria.
I will reproduce retained failures and fix only gate and workflow code.
I will run prerequisite regressions and the declared full gate, recording outcomes here.
Initial prerequisite suite passed all 41 tests. Existing code includes JavaScript PATH and XLL fixes; full gate is running to reproduce any remaining failure.
Strengthened the target regression: an alternate installed toolchain must not mask a missing active target. It failed as expected before removing the automatic toolchain fallback; rerunning tests now.
