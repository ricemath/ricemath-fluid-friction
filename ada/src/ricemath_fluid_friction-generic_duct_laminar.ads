--  Laminar flow in straight ducts; formulas: src/duct_laminar.rs.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Duct_Laminar with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Rectangular_Laminar_Product
     (Aspect_Ratio : Values.Number) return Values.Result;
   --  Darcy factor times Reynolds number, rectangular duct, dimensionless.
   --  Aspect_Ratio is height/width, finite in [0, 1]; 0 gives 96.
   --  Invalid_Input: a nonfinite ratio or one outside [0, 1].

   function Annular_Laminar_Product
     (Radius_Ratio : Values.Number) return Values.Result;
   --  Darcy factor times Reynolds number, concentric annulus, dimensionless.
   --  Radius_Ratio is inner/outer radius, finite in [0, 1); 0 gives 64.
   --  Invalid_Input: a nonfinite ratio or one outside [0, 1).

   function Rectangular_Hydraulic_Diameter
     (Width, Height : Values.Number) return Values.Result;
   --  4 area / wetted perimeter. Both sides in the same length unit (m).
   --  Invalid_Input: Width and Height must be finite and positive.
   --  No_Value: the result is not positive and finite.

   function Annular_Hydraulic_Diameter
     (Inner_Radius, Outer_Radius : Values.Number) return Values.Result;
   --  2 (Outer_Radius - Inner_Radius). Radii in the same length unit (m).
   --  Invalid_Input: finite Inner_Radius >= 0, finite Outer_Radius > 0,
   --  and Inner_Radius < Outer_Radius.
   --  No_Value: the result is not positive and finite.
end Ricemath_Fluid_Friction.Generic_Duct_Laminar;
