--  Laminar flow in a round pipe; formula: src/laminar.rs.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Laminar with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Laminar (Re : Values.Number) return Values.Result;
   --  fd = 64/Re. Re and the Darcy factor fd are dimensionless.
   --  Invalid_Input: Re must be finite and positive. No regime check.
   --  No_Value: the result is not positive and finite.
end Ricemath_Fluid_Friction.Generic_Laminar;
