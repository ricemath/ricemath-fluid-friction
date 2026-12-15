--  Formulas and behavior: src/explicit_1976_1980.rs.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Explicit_1976_1980 with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Jain_1976 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 4 / (2.28 - 4 log10(Ed + (29.843/Re)^0.9))^2.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Swamee_Jain_1976 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 4 / (-4 log10((6.97/Re)^0.9 + Ed/3.7))^2.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Churchill_1977 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 8 * ((8/Re)^12 + (A2 + A3)^(-1.5))^(1/12).
   --  A2 = (2.457 ln((7/Re)^0.9 + 0.27 Ed))^16; A3 = (37530/Re)^16.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Chen_1979 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 4 / (-4 log10(Ed/3.7065 - (5.0452/Re) log10(A4)))^2.
   --  A4 = Ed^1.1098/2.8257 + (7.149/Re)^0.8981.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Round_1980 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 4 / (-3.6 log10(Re/(0.135 Re Ed + 6.5)))^2.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
end Ricemath_Fluid_Friction.Generic_Explicit_1976_1980;
