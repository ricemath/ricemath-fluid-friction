with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Math
  with SPARK_Mode => Off  --  Elementary float functions are not proved.
is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Ln (X : Real) return Real
   is (Math.Log (X));
   function Exp (X : Real) return Real
   is (Math.Exp (X));
   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Math.Log (U) * (X / (U - 1.0));
   end Ln_1p;
end Ricemath_Fluid_Friction.Generic_Math;
