# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and a clone of fluids (system Python is
enough; no virtual environment). The gate does not run them; it checks their output with
`tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the formulas, written once for three backends: mpmath (route O), numpy float64 and numpy float32 (the tolerance factor k). Also the function table (fluids name, stated range, input grid). |
| `gen_fixtures.py` | Writes `tests/fixtures/friction.tsv`, `friction_f32.tsv`, `pressure.tsv`, `pressure_f32.tsv` and `MANIFEST`. Route O: mpmath at 60 digits (Colebrook: bisection on the implicit equation, residual checked). Route X: the fluids functions in float64. Computes the columns k, band and mono by the rules in the file header. |

Run from the repository root (about 15 seconds):

```
git clone --depth 1 https://github.com/CalebBell/fluids /path/to/fluids-upstream
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --fluids-src /path/to/fluids-upstream --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

The fluids commit is written in each fixture header. A change of `formulas.py` or `gen_fixtures.py` changes
their sha256 in `MANIFEST`, so the gate fails until the generator is run again. Function rows do not run it
and do not edit this directory.
