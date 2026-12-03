/* One row per UDF: used by xll.c (registration) and by the test harness. */
#ifndef UDF_TABLE_H
#define UDF_TABLE_H

#define UDF_MAX_ARGS 6

struct udf_row {
  const char *proc;
  const char *types;
  const char *id;
  int nargs;
  const char *arg_names;
  const char *help;
  const char *arg_help[UDF_MAX_ARGS];
};

static const struct udf_row udf_rows[] = {
    {"ff_friction_factor", "QBB$", "FRICTION_FACTOR", 2, "re,ed",
     "Darcy friction factor (dimensionless)",
     {"Reynolds number (dimensionless)", "Relative roughness (dimensionless)"}},
    {"ff_friction_factor_with", "QBBB$", "FRICTION_FACTOR_WITH", 3, "method,re,ed",
     "Darcy friction factor by method number (dimensionless)",
     {"Method number 0 to 33", "Reynolds number (dimensionless)",
      "Relative roughness (dimensionless)"}},
    {"ff_darcy_weisbach", "QBBBBB$", "DARCY_WEISBACH", 5, "fd,l,d,rho,v",
     "Darcy-Weisbach pressure drop (Pa)",
     {"Friction factor (dimensionless)", "Pipe length (m)", "Pipe diameter (m)",
      "Density (kg/m3)", "Mean velocity (m/s)"}},
    {"ff_one_phase_dp", "QBBBBBB$", "ONE_PHASE_DP", 6, "m,rho,mu,d,roughness,l",
     "Single-phase pressure drop (Pa)",
     {"Mass flow (kg/s)", "Density (kg/m3)", "Dynamic viscosity (Pa s)", "Pipe diameter (m)",
      "Absolute roughness (m)", "Pipe length (m)"}},
};

#define UDF_ROW_COUNT (sizeof udf_rows / sizeof udf_rows[0])

#endif
