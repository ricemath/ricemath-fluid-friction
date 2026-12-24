--  Static texts of the uncertainty API. They sit at library level so that
--  an error value can point to them from any instance.

package Ricemath_Fluid_Friction.Uncertain_Texts
  with SPARK_Mode => Off  --  Access to static texts is outside SPARK.
is
   Re_Name      : aliased constant String := "re";
   Ed_Name      : aliased constant String := "ed";
   Std_Dev_Name : aliased constant String := "std_dev";
   Std_Dev_Text : aliased constant String := "must be finite and at least 0";
end Ricemath_Fluid_Friction.Uncertain_Texts;
