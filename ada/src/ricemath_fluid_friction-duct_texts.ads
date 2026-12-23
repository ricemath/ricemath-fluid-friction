--  Static texts of the duct errors. They sit at library level so that
--  an error value can point to them from any instance.

package Ricemath_Fluid_Friction.Duct_Texts
  with SPARK_Mode => Off  --  Access to static texts is outside SPARK.
is
   Aspect_Name : aliased constant String := "aspect_ratio";
   Radius_Name : aliased constant String := "radius_ratio";
   Width_Name  : aliased constant String := "width";
   Height_Name : aliased constant String := "height";
   Inner_Name  : aliased constant String := "inner_radius";
   Outer_Name  : aliased constant String := "outer_radius";
   Ratio_Text  : aliased constant String :=
     "must be at most 1 for a rectangle, and less than 1 for an annulus";
   Less_Text   : aliased constant String := "must be less than outer_radius";
end Ricemath_Fluid_Friction.Duct_Texts;
