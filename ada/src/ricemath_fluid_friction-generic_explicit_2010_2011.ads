--  Formulas and behavior: src/explicit_2010_2011.rs.
--  Math domain errors and invalid factors return No_Value.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Explicit_2010_2011 with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Papaevangelo_2010 (Re, Ed : Values.Number) return Values.Result;
   --  Q = 7-log10(Re); A = log10(Ed/3.615+7.366/Re^0.9142).
   --  fd = (0.2479-0.0000947 Q^4)/A^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Brkic_2011_1 (Re, Ed : Values.Number) return Values.Result;
   --  B = ln(Re/(1.816 ln(1.1 Re/ln(1+1.1 Re)))).
   --  fd = (-2 log10(10^(-0.4343 B)+Ed/3.71))^-2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Brkic_2011_2 (Re, Ed : Values.Number) return Values.Result;
   --  B = ln(Re/(1.816 ln(1.1 Re/ln(1+1.1 Re)))).
   --  fd = (-2 log10(2.18 B/Re+Ed/3.71))^-2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Fang_2011 (Re, Ed : Values.Number) return Values.Result;
   --  A = 0.234 Ed^1.1007 - 60.525/Re^1.1105 + 56.291/Re^1.0712.
   --  fd = 1.613/ln(A)^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
end Ricemath_Fluid_Friction.Generic_Explicit_2010_2011;
