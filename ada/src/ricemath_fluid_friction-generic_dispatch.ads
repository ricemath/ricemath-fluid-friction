with Ada.Characters.Handling;

generic
   with package Values is new Generic_Values (<>);
   with
     function Evaluate
       (Choice : Method; Re, Ed : Values.Number) return Values.Result;
package Ricemath_Fluid_Friction.Generic_Dispatch with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   use type Values.Number;
   function Name (Choice : Method) return String
   is (if Choice = Brkic_2011_One
       then "brkic_2011_1"
       elsif Choice = Brkic_2011_Two
       then "brkic_2011_2"
       else Ada.Characters.Handling.To_Lower (Method'Image (Choice)));
   --  The Rust fixture name. No formula, units, or errors.
   function Friction_Factor_With
     (Choice : Method; Re, Ed : Values.Number) return Values.Result
   is (declare
         Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
       begin
         (if not Check.Success
          then Check
          elsif Re < Values.Laminar_Transition_Pipe
          then Evaluate (Laminar, Re, Ed)
          else Evaluate (Choice, Re, Ed)));
   --  Dimensionless Darcy factor: 64/Re below Re=2040, else Choice.
   --  Invalid_Input checks Re before Ed; No_Value comes from Evaluate.
   function Friction_Factor (Re, Ed : Values.Number) return Values.Result
   is (Friction_Factor_With (Clamond, Re, Ed));
   --  Dimensionless Darcy factor: 64/Re below Re=2040, else Clamond.
   --  Invalid_Input checks Re before Ed; No_Value comes from the formula.
end Ricemath_Fluid_Friction.Generic_Dispatch;
