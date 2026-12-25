--  Static texts of the uncertainty API. They sit at library level so that
--  an error value can point to them from any instance.

package Ricemath_Fluid_Friction.Uncertain_Texts
  with SPARK_Mode => Off  --  Access to static texts is outside SPARK.
is
   Re_Name           : aliased constant String := "re";
   Ed_Name           : aliased constant String := "ed";
   Std_Dev_Name      : aliased constant String := "std_dev";
   Std_Dev_Text      : aliased constant String :=
     "must be finite and at least 0";
   Correlation_Name  : aliased constant String := "correlation";
   Correlation_Text  : aliased constant String :=
     "must be finite and between -1 and 1";
   Width_Name        : aliased constant String := "width";
   Height_Name       : aliased constant String := "height";
   Inner_Name        : aliased constant String := "inner_radius";
   Outer_Name        : aliased constant String := "outer_radius";
   Aspect_Ratio_Name : aliased constant String := "aspect_ratio";
   Radius_Ratio_Name : aliased constant String := "radius_ratio";
   Fd_Name           : aliased constant String := "fd";
   L_Name            : aliased constant String := "l";
   D_Name            : aliased constant String := "d";
   Rho_Name          : aliased constant String := "rho";
   V_Name            : aliased constant String := "v";
   M_Name            : aliased constant String := "m";
   Mu_Name           : aliased constant String := "mu";
   Roughness_Name    : aliased constant String := "roughness";
end Ricemath_Fluid_Friction.Uncertain_Texts;
