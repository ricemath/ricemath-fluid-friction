Plan: make ada/ crate (alire.toml, gpr, gnatcheck.rules, root package, generic Constants child, Errors child), AUnit tests, gate steps, AGENTS item.
Why: owner decision D49, Ada port; Go port is the guide, src/ the definition.
Gate tools for Ada are missing or unknown here, so the steps print SKIPPED when a tool is absent.
Built lib and tests with gprbuild (warnings as errors, OK). Could not run test_runner, gnatformat, gnatcheck or gnatprove: approval denied here.
