--  Method selection as in src/dispatch.rs. Evaluate calls the chosen
--  correlation; it must preserve that function's arithmetic and errors.

generic
   with package Values is new Generic_Values (<>);
   with
     function Evaluate
       (Choice : Method; Re, Ed : Values.Number) return Values.Result;
package Ricemath_Fluid_Friction.Generic_Dispatch with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Name (Choice : Method) return String;
   --  The Rust fixture name. No formula, units, or errors.
   function Friction_Factor (Re, Ed : Values.Number) return Values.Result;
   --  Dimensionless Darcy factor: 64/Re below Re=2040, else Clamond.
   --  Invalid_Input checks Re before Ed; No_Value comes from the formula.
   function Friction_Factor_With
     (Choice : Method; Re, Ed : Values.Number) return Values.Result;
   --  Dimensionless Darcy factor: 64/Re below Re=2040, else Choice.
   --  Both inputs are checked even for one-input formulas.
   --  Invalid_Input: nonfinite inputs, Re <= 0, Ed < 0.
   --  No_Value: the chosen formula has no positive finite factor.
end Ricemath_Fluid_Friction.Generic_Dispatch;
