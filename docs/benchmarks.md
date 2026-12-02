# Benchmarks of the batch API

Rerun with:

```sh
cargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note "$(rustc -V)"
```

Each set and type (f64, f32) measures a scalar loop, batch with the scalar kernel, and batch with the SIMD kernel in nanoseconds per lane. The batch kernels run in separate child processes because selection is cached. Each way checks scalar equality bit for bit before timing. Inputs and outputs are allocated before timing.

Lane counts: 1000 and 100000; median of 7 runs per way.

For lane k of n, turbulent Re = 4000 + 1e7 * k / n (Blasius and Clamond), laminar Re = 100 + 1900 * k / n, and ed = 1e-5 + 1e-3 * k / n. Darcy-Weisbach uses fd = 0.02 + 0.01 * k / n, l = 10, d = 0.1, rho = 1000, v = 1 + k / n. Blasius uses friction_factor_with_batch(Method::Blasius); laminar and Clamond use friction_factor_batch; pressure uses darcy_weisbach_batch. Every Clamond lane stays scalar, showing the cost of the batch path. Only laminar, Blasius and Darcy-Weisbach lanes use vector code: the libm methods stay scalar for equal bits.

Machine: x86_64, 2 logical CPUs, features: avx2, fma, kernel: x86-64-v3 avx2, rustc 1.100.1 (20ddd0171 2026-11-25)

Forced scalar child kernel: scalar. SIMD speed-up is batch scalar kernel / batch SIMD kernel.

| set | type | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| blasius | f64 | 1000 | 18.986000 | 30.814000 | 16.738000 | 1.8410x |
| blasius | f64 | 100000 | 21.390690 | 32.110320 | 22.237290 | 1.4440x |
| blasius | f32 | 1000 | 15.723000 | 27.268000 | 12.691000 | 2.1486x |
| blasius | f32 | 100000 | 16.618900 | 18.147380 | 15.112170 | 1.2008x |
| laminar | f64 | 1000 | 13.709000 | 13.773000 | 11.196000 | 1.2302x |
| laminar | f64 | 100000 | 14.826240 | 14.408850 | 13.183030 | 1.0930x |
| laminar | f32 | 1000 | 13.290000 | 14.309000 | 9.996000 | 1.4315x |
| laminar | f32 | 100000 | 19.083950 | 22.908500 | 23.893390 | 0.9588x |
| clamond | f64 | 1000 | 126.408000 | 145.663000 | 298.818000 | 0.4875x |
| clamond | f64 | 100000 | 170.488680 | 286.936370 | 168.536400 | 1.7025x |
| clamond | f32 | 1000 | 144.743000 | 217.485000 | 117.217000 | 1.8554x |
| clamond | f32 | 100000 | 115.758780 | 107.788690 | 227.869900 | 0.4730x |
| darcy_weisbach | f64 | 1000 | 28.059000 | 18.056000 | 10.374000 | 1.7405x |
| darcy_weisbach | f64 | 100000 | 19.385530 | 19.880620 | 11.119050 | 1.7880x |
| darcy_weisbach | f32 | 1000 | 15.078000 | 26.870000 | 7.204000 | 3.7299x |
| darcy_weisbach | f32 | 100000 | 28.584360 | 18.851300 | 13.875940 | 1.3586x |

The SIMD kernel is slower than the scalar kernel for: laminar f32 (100000 lanes), clamond f64 (1000 lanes), clamond f32 (100000 lanes).

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.
