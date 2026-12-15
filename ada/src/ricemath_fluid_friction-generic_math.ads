--  Ada elementary functions for dimensionless Colebrook arguments.

generic
   type Real is digits <>;
package Ricemath_Fluid_Friction.Generic_Math with
    SPARK_Mode => Off  --  Elementary float functions are not proved.
is
   function Ln (X : Real) return Real;
   --  Natural logarithm of X > 0; no result error value is needed here.
   function Exp (X : Real) return Real;
   --  Exponential of X; no units or input errors.
   function Ln_1p (X : Real) return Real;
   --  ln(1+X), X > -1. Compensates for rounding in 1+X. No units.
end Ricemath_Fluid_Friction.Generic_Math;
