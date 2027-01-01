step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
gcc -std=c99 -Wall -Wextra -Werror -Icapi/include -fsyntax-only capi/tests/number_forms.c
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
RICEMATH_FF_WASM="$PWD/target/wasm/ricemath_fluid_friction_wasm.wasm" node --test wasm/tests/number_forms.mjs wasm/tests/coverage_checks.mjs
