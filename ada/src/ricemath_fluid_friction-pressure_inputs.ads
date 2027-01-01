--  Static pressure input names keep error values valid after a call.

package Ricemath_Fluid_Friction.Pressure_Inputs
  with SPARK_Mode => On
is
   Fd_Name          : aliased constant String := "fd";
   L_Name           : aliased constant String := "l";
   D_Name           : aliased constant String := "d";
   Rho_Name         : aliased constant String := "rho";
   V_Name           : aliased constant String := "v";
   M_Name           : aliased constant String := "m";
   Mu_Name          : aliased constant String := "mu";
   Roughness_Name   : aliased constant String := "roughness";
   Volume_Flow_Name : aliased constant String := "volume_flow";
   Density_Name     : aliased constant String := "density";
   Viscosity_Name   : aliased constant String := "viscosity";
   Diameter_Name    : aliased constant String := "diameter";
   Length_Name      : aliased constant String := "length";
   Gravity_Name     : aliased constant String := "gravity";
end Ricemath_Fluid_Friction.Pressure_Inputs;
