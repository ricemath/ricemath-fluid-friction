# Provenance

Code sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| fluids (Caleb Bell), `fluids/friction.py` | git commit `7737f7051109d4de62cfccfc38af37a9214c3103` | MIT (notice in `NOTICE`) | source, docstrings | the formulas, constants, stated ranges (table `fmethods` and docstring notes) and reference lists of the friction factor functions; the behaviour to match; route X calls these functions |
| fluids, `tests/test_friction.py` | same commit | MIT | source | test inputs only (the Colebrook input `Re = 104800000000, eD = 2.55e-08` of `test_Colebrook_hard_regimes`) |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (route O), imported by `tools/oracle/gen_fixtures.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | float64 and float32 evaluation of the formulas in the generator (tolerance factor k) |
| Papers of the correlations (Colebrook 1939, Moody 1947, Churchill 1973 and 1977, Haaland 1983, Clamond 2009, Winning and Coole 2013 and the others in `spec/*.yaml`) | as published | not code | text | the formulas; none of them was read for the seed (`read: via` fluids) |
| Fritsch, Shafer and Crowley 1973; Winitzki 2003 (Lambert W iteration and start value) | as published | not code | text | `src/lambert.rs`; written from the formulas as commonly given; not read (`read: none`) |

The Rust code is written new from the formula of each spec. fluids is a reference for the formula, the
behaviour and the oracle, not a text to translate line by line.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code, the source of Boost. Their existence may be named; their text and code may not be read or
copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of Boost while writing this repository.
