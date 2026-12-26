Plan: edit ada/gate.sh (gate-bin on PATH, red gnatcheck with findings, AUnit missing is an error), fix rule name in ada/gnatcheck.rules.
Done: self-test 7/7 pass; gnatcheck passes on clean tree; planted goto in ricemath_fluid_friction.adb made step red (exit 1, "goto statement" printed); goto removed.
Last: run tools/gate.sh, commit.
