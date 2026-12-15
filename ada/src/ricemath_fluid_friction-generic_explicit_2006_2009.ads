--  Formulas and behavior: src/explicit_2006_2009.rs.
--  Math domain errors and invalid factors return No_Value.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Explicit_2006_2009 with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Sonnad_Goudar_2006 (Re, Ed : Values.Number) return Values.Result;
   --  S = 0.1240 Ed Re + ln(0.4587 Re).
   --  fd = (0.8686 ln(0.4587 Re / S^(S/(S+1))))^-2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Rao_Kumar_2007 (Re, Ed : Values.Number) return Values.Result;
   --  B = 1 - 0.55 exp(-0.33 ln(Re/6.5)^2).
   --  fd = (2 log10((1/(2 Ed)) / (((0.444+0.135 Re)/Re) B)))^-2.
   --  Ed = 0 gives No_Value.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Buzzelli_2008 (Re, Ed : Values.Number) return Values.Result;
   --  B1 = (0.774 ln(Re)-1.41)/(1+1.32 sqrt(Ed)).
   --  B2 = Ed Re/3.7 + 2.51 B1.
   --  fd = (B1 - (B1+2 log10(B2/Re))/(1+2.18/B2))^-2.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
   function Avci_Karagoz_2009 (Re, Ed : Values.Number) return Values.Result;
   --  fd = 6.4/(ln(Re)-ln(1+0.01 Re Ed (1+10 sqrt(Ed))))^2.4.
   --  Re, Ed, fd are dimensionless; Ed is roughness/diameter.
   --  Invalid_Input: Re not finite or <= 0, then Ed not finite or < 0.
   --  No_Value: fd not positive and finite, or a math domain error.
end Ricemath_Fluid_Friction.Generic_Explicit_2006_2009;
