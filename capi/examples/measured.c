/* Measured call: always inspect out.note after a call that returns 0. */
#include <stdio.h>
#include "ricemath_fluid_friction_uncertain.h"

int main(void) {
    rm_measured_out out;
    rm_measured re = {1e5, 1e3};
    rm_measured ed = {1e-4, 1e-5};
    const char *detail = NULL;
    int32_t st = rm_friction_colebrook_u(re, ed, &out, &detail);
    if (st != 0) {
        printf("error %d (%s)\n", (int)st, detail ? detail : "");
        return 1;
    }
    if (out.note != 0) {
        printf("note: %s\n", rm_friction_note_text(out.note));
    }
    printf("f = %.6f +/- %.6f\n", out.value, out.std_dev);
    return 0;
}
