--  Colebrook (1939), via fluids/friction.py; algorithm: src/colebrook.rs.
--  Supply the libm-compatible operations for the selected float type.

generic
   with package Values is new Generic_Values (<>);
   with function Ln (X : Values.Number) return Values.Number;
   with function Exp (X : Values.Number) return Values.Number;
   with function Ln_1p (X : Values.Number) return Values.Number;
package Ricemath_Fluid_Friction.Generic_Colebrook with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Colebrook (Re, Ed : Values.Number) return Values.Result;
   --  1/sqrt(fd) = -2 log10(Ed/3.7 + 2.51/(Re sqrt(fd))).
   --  Re, Ed, and fd are dimensionless. Check Re, then Ed.
   --  Invalid_Input: nonfinite inputs, Re <= 0, Ed < 0.
   --  No_Value: scaled Ed*Re overflow, Ed >= 3.7, or no positive finite fd.
end Ricemath_Fluid_Friction.Generic_Colebrook;
