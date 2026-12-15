I will port the pressure module to Ada after reading the repository rules and existing Ada interfaces.
I will write tests first, replay the fixtures for both real types, and preserve validation order.
I will keep the changes within Ada plus this required progress note and run the declared gate.
- 2026-12-15T08:38:26Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-c116a30ac4e04efd9447b9c1bdb1b336.md.
Tests now replay both pressure functions and exercise all invalid input positions; running them before the implementation to confirm failure.
The first test build failed because Generic_Pressure was absent. Added the generic pressure package with ordered checks and Rust arithmetic order; next checking formatting and AUnit.
AUnit compilation exposed access-lifetime checks for names in local generic instances; moved only those static names to a library-level child package so returned errors remain valid.
Ada AUnit passed for Float and Long_Float: all 129 rows through each pressure function, invalid inputs, error order, zero velocity, overflow and underflow. The full project gate is running.
Timed the full Ada AUnit runner at 0.27 s. Full gate has passed fixtures, specs, formatting and Rust clippy; remaining gate checks are running.
The full gate passed the C, JavaScript, Python and shell lint stages and is running Rust tests. No pressure test failures remain.
- 2026-12-15T08:43:30Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: ada/src/ricemath_fluid_friction-generic_pressure.adb, ada/src/ricemath_fluid_friction-generic_pressure.ads, ada/src/ricemath_fluid_friction-pressure_inputs.ads, ada/tests/pressure_tests.adb, ada/tests/pressure_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-c116a30ac4e04efd9447b9c1bdb1b336.md.
The gate passed Rust standard and no_std tests, documentation, and the microcontroller build. SIMD and language binding checks continue.
- 2026-12-15T08:44:31Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: ada/src/ricemath_fluid_friction-generic_pressure.adb, ada/src/ricemath_fluid_friction-generic_pressure.ads, ada/src/ricemath_fluid_friction-pressure_inputs.ads, ada/tests/pressure_tests.adb, ada/tests/pressure_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-c116a30ac4e04efd9447b9c1bdb1b336.md.
SIMD tests on x86 and ARM, C API checks, and WebAssembly fixture replay passed. Full gate is checking the remaining bindings.
The full gate stopped at Wine: /run/user/1000 is read-only. Rerunning with XDG_RUNTIME_DIR in target/wine-runtime; no gate or source changes needed.
The gate rerun uses a writable Wine runtime directory. The Ada implementation and its tests remain unchanged after passing the focused checks.
The gate rerun passed its cached Rust checks and is repeating cross-platform and binding checks with the Wine runtime override.
The rerun reached XLL after passing ARM SIMD, C, WebAssembly and Excel checks; waiting for the Wine harness and remaining gate steps.
- 2026-12-15T08:50:04Z launcher: no commit for 60 s; 788 s elapsed. Files changed so far: ada/src/ricemath_fluid_friction-generic_pressure.adb, ada/src/ricemath_fluid_friction-generic_pressure.ads, ada/src/ricemath_fluid_friction-pressure_inputs.ads, ada/tests/pressure_tests.adb, ada/tests/pressure_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-c116a30ac4e04efd9447b9c1bdb1b336.md.
Final: Ada pressure port and tests are complete; AUnit passed in 0.27 s. Full gate attempted twice but cannot finish because Wine writes /run/user/1000/wine on a read-only filesystem, even with XDG_RUNTIME_DIR overridden. Full gate must be rerun in an environment with a writable Wine runtime.
