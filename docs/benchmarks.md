# Benchmarks of the batch API

Rerun with:

```sh
cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

For a scalar-only run:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

SIMD timings require `--features simd`; without it the benchmark reports `scalar`.

Each set and type (f64, f32) measures a scalar loop, batch with the scalar kernel, and batch with the SIMD kernel in nanoseconds per lane. The batch kernels run in separate child processes because selection is cached. Each way checks scalar equality bit for bit before timing. Inputs and outputs are allocated before timing.

Lane counts: 1000 and 100000; median of 7 runs per way.

For lane k of n, turbulent Re = 4000 + 1e7 * k / n (Blasius and Clamond), laminar Re = 100 + 1900 * k / n, and ed = 1e-5 + 1e-3 * k / n. Darcy-Weisbach uses fd = 0.02 + 0.01 * k / n, l = 10, d = 0.1, rho = 1000, v = 1 + k / n. Blasius uses friction_factor_with_batch(Method::Blasius); laminar and Clamond use friction_factor_batch; pressure uses darcy_weisbach_batch. Every Clamond lane stays scalar, showing the cost of the batch path. Only laminar, Blasius and Darcy-Weisbach lanes use vector code: the libm methods stay scalar for equal bits.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

Forced scalar child kernel: scalar. SIMD speed-up is batch scalar kernel / batch SIMD kernel.

| set | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| blasius | f64 | 1000 | 18.920000 | 22.743000 | 19.044000 | 1.1942x |
| blasius | f64 | 100000 | 21.102410 | 22.138000 | 23.741980 | 0.9324x |
| blasius | f32 | 1000 | 15.709000 | 19.008000 | 14.411000 | 1.3190x |
| blasius | f32 | 100000 | 16.025170 | 19.811130 | 15.425270 | 1.2843x |
| laminar | f64 | 1000 | 13.691000 | 15.729000 | 20.539000 | 0.7658x |
| laminar | f64 | 100000 | 14.087990 | 16.180760 | 17.210630 | 0.9402x |
| laminar | f32 | 1000 | 13.322000 | 16.296000 | 14.617000 | 1.1149x |
| laminar | f32 | 100000 | 13.534460 | 24.787420 | 15.542340 | 1.5948x |
| clamond | f64 | 1000 | 126.389000 | 204.991000 | 198.168000 | 1.0344x |
| clamond | f64 | 100000 | 127.991780 | 140.349290 | 209.758280 | 0.6691x |
| clamond | f32 | 1000 | 95.244000 | 148.152000 | 166.365000 | 0.8905x |
| clamond | f32 | 100000 | 103.363340 | 107.790500 | 121.536480 | 0.8869x |
| darcy_weisbach | f64 | 1000 | 17.828000 | 18.159000 | 10.441000 | 1.7392x |
| darcy_weisbach | f64 | 100000 | 17.791150 | 19.017340 | 10.707520 | 1.7761x |
| darcy_weisbach | f32 | 1000 | 15.108000 | 15.991000 | 7.223000 | 2.2139x |
| darcy_weisbach | f32 | 100000 | 15.056520 | 29.131660 | 7.538480 | 3.8644x |

The SIMD kernel is slower than the scalar kernel for: blasius f64 (100000 lanes), laminar f64 (1000 lanes), laminar f64 (100000 lanes), clamond f64 (100000 lanes), clamond f32 (1000 lanes), clamond f32 (100000 lanes).

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.


Measured head: `4e58e2fc73e76c547d139b9208588eb101977821`. Crate version: 0.1.2.

## Plain scalar calls

Run `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.

Median of seven runs of 100000 calls, release profile, black-box inputs and results, no timing threshold.
The default dispatcher, Clamond solver and Darcy-Weisbach pressure calculation represent the three common entry points; no usage telemetry is available.
Inputs: re=100000, ed=0.0001; pressure fd=0.02, l=10 m, d=0.1 m, rho=1000 kg/m³, v=2 m/s.

| function | type | ns/call |
| --- | --- | ---: |
| `friction_factor` | f64 | 199.806 |
| `clamond` | f64 | 157.164 |
| `darcy_weisbach` | f64 | 20.388 |
| `friction_factor` | f32 | 124.458 |
| `clamond` | f32 | 114.418 |
| `darcy_weisbach` | f32 | 30.903 |
