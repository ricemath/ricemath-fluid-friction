step "Python: assistant descriptions, examples, search and installed wheel resource"
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" python3 tools/check_assistant.py pyrmathfluidfriction --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" python3 tools/check_assistant.py pyrmathfluidfriction
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FLUID_FRICTION_LIB="$PWD/target/release/libricemath_fluid_friction_capi.so" node --test tests/assistant.mjs
(
    unset PYTHONPATH RICEMATH_FLUID_FRICTION_LIB
    ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" PYTHONDONTWRITEBYTECODE=1 node --test tests/assistant.mjs
)
