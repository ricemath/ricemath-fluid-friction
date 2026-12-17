# X26: curved pipes, helical coils, non-round ducts

Status on 2026-12-15: nothing built. A search of `src/` for curved, helical, coil, Dean, annulus,
rectangular and hydraulic-diameter code found no hit. Each function below is left out.

## Functions left out

- Curved-pipe friction factor (Dean-number based, for example the Ito and the White methods): left out.
- Helical-coil friction factor and the laminar-to-turbulent transition of a coil (Ito, Srinivasan and
  Mishra methods): left out.
- Non-round ducts (rectangular, annular, hydraulic diameter): left out.

No signatures exist yet. No function is already present.

## Reason

1. `PLAN.md` lists these items under "Later, not in 0.1". It is a deferral, not a ban.
2. AGENTS.md section 2: a test needs independent reference values made by `tools/oracle/gen_fixtures.py`,
   and a function row may not change `tools/oracle/`, `tests/fixtures/` or `tests/common/`. Those paths are
   outside this task. A fixture value must not be typed by hand.
3. AGENTS.md section 3.1: a new module needs a line in `src/lib.rs`, and a row may not edit it.
4. AGENTS.md section 4: the papers were not read here (offline), so no locator can be written.
5. `PROVENANCE.md` lists fluids `friction.py` only; the curved-pipe formulas need a new row first.

## Needed to proceed

An owner row that adds the oracle formulas and fixtures, the `PROVENANCE.md` row for the papers, and the
`src/lib.rs` module line. A later task can then add the functions, each method with its abbreviation in
the name.

## C and wasm/TypeScript part

Status on 2026-12-15: nothing built in Rust, so no C ABI (`capi/`) or wasm/JavaScript/TypeScript export is added for this part.

## Python part

Status on 2026-12-15: nothing built in Rust, so no Python (ctypes or pyo3) binding is added for this part.

## Go part

Status on 2026-12-16: nothing built in Rust, so no Go function (`go/`) is added for this part.

## Ada and Perl part

Status on 2026-12-16: nothing built in Rust, so no Ada port (`ada/`) or Perl binding (`perl/`) is added for this part.

## MATLAB/Octave and Excel part

Status on 2026-12-16: nothing built in Rust, so no MATLAB/Octave function (`matlab/`) and no Excel function (`excel/`, `excel-xll/`) is added for this part.
