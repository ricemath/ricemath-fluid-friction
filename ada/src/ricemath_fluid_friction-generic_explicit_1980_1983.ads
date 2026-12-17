--  Formulas and behavior: src/explicit_1980_1983.rs.
--  Math domain errors and invalid factors return No_Value.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Explicit_1980_1983 with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Shacham_1980 (Re, Ed : Values.Number) return Values.Result;
   --  a = Ed/3.7; t = -4 log10(a - (5.02/Re) log10(a + 14.5/Re)).
   --  fd = 4/t^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Barr_1981 (Re, Ed : Values.Number) return Values.Result;
   --  a = Ed/3.7 + 4.518 log10(Re/7)/(Re (1 + Re^0.52 Ed^0.7/29)).
   --  fd = 1/(-2 log10(a))^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Zigrang_Sylvester_1 (Re, Ed : Values.Number) return Values.Result;
   --  a = Ed/3.7; A5 = a + 13/Re; t = -4 log10(a - (5.02/Re) log10(A5)).
   --  fd = 4/t^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Zigrang_Sylvester_2 (Re, Ed : Values.Number) return Values.Result;
   --  a = Ed/3.7; A5 = a + 13/Re; A6 = a - (5.02/Re) log10(A5).
   --  fd = 4/(-4 log10(a - (5.02/Re) log10(A6)))^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Haaland (Re, Ed : Values.Number) return Values.Result;
   --  a = (Ed/3.7)^1.11 + 6.9/Re; fd = 4/(-3.6 log10(a))^2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
end Ricemath_Fluid_Friction.Generic_Explicit_1980_1983;
