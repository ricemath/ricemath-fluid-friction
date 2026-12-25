# Methods: batch

## batch_kernel

What it calculates: the name of the kernel the batch functions use: `scalar`, `aarch64 neon` or `x86-64-v3 avx2`.

Steps: with the feature `simd` it returns the name that `crate::simd::kernel_name()` gives; without the feature it returns `scalar`. No input, no error.
