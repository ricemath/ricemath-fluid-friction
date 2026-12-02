Review the existing pyo3 replay, wheel checks, benchmark, and documentation.
Fix the reported unused test and reuse shared replay helpers to reduce function count.
Run focused checks and the declared project gate without changing Rust or Cargo files.
Reused the existing missing-input test directly and removed three benchmark helper functions; the bit decoder already delegates to ctypes.
