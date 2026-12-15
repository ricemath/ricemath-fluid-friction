--  Limit laws and Clamond's solution; formulas: src/limits.rs.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Limits with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Clamond (Re, Ed : Values.Number) return Values.Result;
   --  Two corrections solve 1/sqrt(fd) = -2 log10(Ed/3.7+2.51/(Re sqrt(fd))).
   --  Re, Ed (roughness/diameter), and Darcy factor fd are dimensionless.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: the formula has no positive finite result.

   function Blasius (Re : Values.Number) return Values.Result;
   --  fd = 0.3164/sqrt(sqrt(Re)). Re and fd are dimensionless.
   --  Developed for 3000 < Re < 200000; no range check.
   --  Invalid_Input: finite Re > 0. No_Value: no positive finite result.

   function Prandtl_Von_Karman_Nikuradse
     (Re : Values.Number) return Values.Result;
   --  Smooth pipe: fd = c*c/(W*W), W = W0(c Re/2.51), c = ln(10)/2.
   --  Re and Darcy factor fd are dimensionless.
   --  Invalid_Input: finite Re > 0. No_Value: no positive finite result.

   function Von_Karman (Ed : Values.Number) return Values.Result;
   --  Rough pipe: fd = 1/(-2 log10(Ed/3.7))^2 at infinite Re.
   --  Ed (roughness/diameter) and Darcy factor fd are dimensionless.
   --  Invalid_Input: finite Ed >= 0. No_Value: no positive finite result,
   --  including Ed = 0 or Ed = Real(3.7).
end Ricemath_Fluid_Friction.Generic_Limits;
