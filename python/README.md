# pyrmathfluidfriction

Darcy friction factors and pipe pressure drop from the Rust crate `ricemath-fluid-friction`.
The wheel holds the crate's C library (`capi/`) and calls it through `ctypes`.

```sh
pip install pyrmathfluidfriction
```

```python
import pyrmathfluidfriction as friction

fd = friction.colebrook(1e5, 1e-4)
```

Repository and full documentation (`docs/python.md`):
https://github.com/ricemath/ricemath-fluid-friction-rust
