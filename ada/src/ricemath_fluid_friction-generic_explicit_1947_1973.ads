--  Formulas and behavior: src/explicit_1947_1973.rs.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Explicit_1947_1973 with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Moody (Re, Ed : Values.Number) return Values.Result;
   --  fd = 0.0055 * (1 + cbrt(20000 Ed + 1e6/Re)).
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Alshul_1952 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 0.11 * (68/Re + Ed)^0.25.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Wood_1966 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 0.094 Ed^0.225 + 0.53 Ed + 88 Ed^0.4 Re^(-1.62 Ed^0.134).
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Churchill_1973 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 0.25 / log10(Ed/3.7 + (7/Re)^0.9)^2.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
   function Eck_1973 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 0.25 / log10(Ed/3.715 + 15/Re)^2.
   --  Re, Ed and fd are dimensionless. Ed is roughness/diameter.
   --  Invalid_Input: finite Re > 0, then finite Ed >= 0.
   --  No_Value: no positive finite fd, including a math domain error.
end Ricemath_Fluid_Friction.Generic_Explicit_1947_1973;
