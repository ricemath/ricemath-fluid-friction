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
| blasius | f64 | 1000 | 26.567000 | 18.991000 | 28.059000 | 0.6768x |
| blasius | f64 | 100000 | 21.113790 | 19.980790 | 35.023860 | 0.5705x |
| blasius | f32 | 1000 | 15.712000 | 16.698000 | 19.464000 | 0.8579x |
| blasius | f32 | 100000 | 15.994360 | 25.624430 | 19.685930 | 1.3017x |
| laminar | f64 | 1000 | 13.702000 | 21.262000 | 16.432000 | 1.2939x |
| laminar | f64 | 100000 | 13.913110 | 22.184770 | 18.060670 | 1.2283x |
| laminar | f32 | 1000 | 13.290000 | 20.911000 | 14.631000 | 1.4292x |
| laminar | f32 | 100000 | 13.460050 | 15.169350 | 12.031750 | 1.2608x |
| clamond | f64 | 1000 | 126.516000 | 134.051000 | 153.461000 | 0.8735x |
| clamond | f64 | 100000 | 128.257870 | 135.715360 | 159.711370 | 0.8498x |
| clamond | f32 | 1000 | 102.831000 | 104.414000 | 162.761000 | 0.6415x |
| clamond | f32 | 100000 | 103.697200 | 108.344130 | 120.656030 | 0.8980x |
| darcy_weisbach | f64 | 1000 | 17.811000 | 18.106000 | 10.382000 | 1.7440x |
| darcy_weisbach | f64 | 100000 | 19.397740 | 19.201400 | 11.022430 | 1.7420x |
| darcy_weisbach | f32 | 1000 | 23.420000 | 15.962000 | 7.283000 | 2.1917x |
| darcy_weisbach | f32 | 100000 | 15.785860 | 16.489600 | 7.517350 | 2.1935x |

The SIMD kernel is slower than the scalar kernel for: blasius f64 (1000 lanes), blasius f64 (100000 lanes), blasius f32 (1000 lanes), clamond f64 (1000 lanes), clamond f64 (100000 lanes), clamond f32 (1000 lanes), clamond f32 (100000 lanes).

Numbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.
