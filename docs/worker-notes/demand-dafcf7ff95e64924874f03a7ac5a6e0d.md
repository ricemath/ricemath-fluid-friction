# Worker notes: demand-dafcf7ff95e64924874f03a7ac5a6e0d

Call the shared platform-tests and platform-wheels workflows at commit 6cf2475ec82d46cb8d273a26d73ce2a2e5d3d3cb. Keep the PyPI publish job. Add LF attributes, skip repository-tool tests when Python or git is missing, and compare C string characters as u8 or c_char.

The local beams history shows the caller inputs. This library uses crate ricemath-fluid-friction, capi ricemath-fluid-friction-capi, wasm ricemath-fluid-friction-wasm, Python pyrmathfluidfriction, results variable RICEMATH_FLUID_FRICTION_RESULTS, and library stem ricemath_fluid_friction_capi.

No workflow names macos-13 or macos-14. The wheels gate self-test looks for a checkout step inside the build job. A reusable call has no steps, so that self-test anchor must move to the wheels job key or the gate stays red.

Attributes go in `.gitattributes` and `.github/.gitattributes`. The shared workflow reads the folder file. A new root file may not be kept by the launcher, so the folder copy is the one the checkout uses.
