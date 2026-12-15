--  Formulas and behavior: src/explicit_1984_2002.rs.
--  Math domain errors and invalid factors return No_Value.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Explicit_1984_2002 with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Serghides_1 (Re, Ed : Values.Number) return Values.Result;
   --  A = -2 log10(Ed/3.7 + 12/Re); B = -2 log10(Ed/3.7 + 2.51 A/Re).
   --  C = -2 log10(Ed/3.7 + 2.51 B/Re); fd = (A - (B-A)^2/(C-2B+A))^-2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Serghides_2 (Re, Ed : Values.Number) return Values.Result;
   --  A = -2 log10(Ed/3.7 + 12/Re); B = -2 log10(Ed/3.7 + 2.51 A/Re).
   --  fd = (4.781 - (A-4.781)^2/(B-2A+4.781))^-2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Tsal_1989 (Re, Ed : Values.Number) return Values.Result;
   --  A = 0.11 (68/Re + Ed)^0.25.
   --  fd = A if A >= 0.018; otherwise fd = 0.0028 + 0.85 A.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Manadilli_1997 (Re, Ed : Values.Number) return Values.Result;
   --  s = -2 log10(Ed/3.7 + 95/Re^0.983 - 96.82/Re); fd = 1/s^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Romeo_2002 (Re, Ed : Values.Number) return Values.Result;
   --  I = (Ed/7.7918)^0.9924 + (5.3326/(208.815+Re))^0.9345.
   --  M = Ed/3.827 - (4.567/Re) log10(I).
   --  fd = 1/(-2 log10(Ed/3.7065 - (5.0272/Re) log10(M)))^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
end Ricemath_Fluid_Friction.Generic_Explicit_1984_2002;
