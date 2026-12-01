#include "ricemath_fluid_friction.h"
#include <stdio.h>

int main(void)
{
    double value = 0.0;
    float value_f32 = 0.0f;
    int32_t status;
    rm_friction_colebrook(1e5, 1e-4, &value);
    printf("%.15g\n", value);
    rm_friction_haaland_f32(1e5f, 1e-4f, &value_f32);
    printf("%.6g\n", (double)value_f32);
    for (int32_t m = 0; m < rm_friction_method_count(); ++m) {
        rm_friction_friction_factor_with(m, 1e5, 1e-4, &value);
        printf("%s %.12g\n", rm_friction_method_name(m), value);
    }
    rm_friction_one_phase_dp(10.0, 1000.0, 1e-5, 0.1, 0.0, 1.0, &value);
    printf("%.12g Pa\n", value);
    status = rm_friction_colebrook(-1.0, 1e-4, &value);
    printf("status=%d kind=%s input=%d\n", (int)status,
           rm_friction_status_name(status), (int)rm_friction_status_input(status));
    return 0;
}
