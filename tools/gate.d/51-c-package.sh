step "C library: parts list and pkg-config file"
c_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-fluid-friction-capi "$c_tmp/capi.cdx.json"
test -s "$c_tmp/capi.cdx.json"
mkdir -p "$c_tmp/pkg/include" "$c_tmp/pkg/lib"
cp capi/include/*.h "$c_tmp/pkg/include/"
cp target/release/libricemath_fluid_friction_capi.so "$c_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$c_tmp/pkg" ricemath_fluid_friction_capi
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c -o "$c_tmp/example" \
    $(PKG_CONFIG_PATH="$c_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_fluid_friction_capi)
LD_LIBRARY_PATH="$c_tmp/pkg/lib" "$c_tmp/example"
