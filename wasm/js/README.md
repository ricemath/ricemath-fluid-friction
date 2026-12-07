# @ricemath/fluid-friction

Darcy friction factor correlations (Colebrook, Clamond, Haaland and 31 more) as a WebAssembly module
with a small JavaScript wrapper. The numbers come from the Rust crate `ricemath-fluid-friction`; the
wrapper computes nothing.

## Install

```sh
npm install @ricemath/fluid-friction
```

## Use from Node (22 or later)

```js
import { load, FrictionError } from '@ricemath/fluid-friction';

const ff = await load(); // loads the .wasm file shipped in this package
console.log(ff.f64.colebrook(1e5, 1e-4));
try {
  ff.f64.colebrook(-1, 1e-4);
} catch (error) {
  if (error instanceof FrictionError) console.log(error.code, error.input);
}
```

`load(bytes)` still accepts module bytes or a compiled `WebAssembly.Module`. In a browser,
`load()` fetches the .wasm file next to `fluid-friction.js`.

The full API is in [docs/wasm.md](https://github.com/ricemath/ricemath-fluid-friction-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See LICENSE-MIT, LICENSE-APACHE and NOTICE.
