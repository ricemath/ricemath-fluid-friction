Plan: add Measured overloads + *Propagate methods to FluidFriction.java via Uncertainty helpers; BDD test + feature. Starting by inspecting FluidFriction.java and C header.
- read types; generating overloads with new tools/capi/gen_java_uncertain.py (double Measured overloads + double/float Propagate)
- generator + Uncertainty.propagate written; next: build capi lib, javac, write test + feature
- PropagateTest passes; adding to gate list, feature file, changelog; then gate
