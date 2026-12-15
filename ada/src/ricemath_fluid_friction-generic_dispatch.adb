with Ada.Characters.Handling;

package body Ricemath_Fluid_Friction.Generic_Dispatch
  with SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   use type Values.Number;
   function Name (Choice : Method) return String
   is (if Choice = Brkic_2011_One
       then "brkic_2011_1"
       elsif Choice = Brkic_2011_Two
       then "brkic_2011_2"
       else Ada.Characters.Handling.To_Lower (Method'Image (Choice)));

   function Friction_Factor (Re, Ed : Values.Number) return Values.Result
   is (Friction_Factor_With (Clamond, Re, Ed));

   function Friction_Factor_With
     (Choice : Method; Re, Ed : Values.Number) return Values.Result
   is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
   begin
      if not Check.Success then
         return Check;
      elsif Re < Values.Laminar_Transition_Pipe then
         return Evaluate (Laminar, Re, Ed);
      end if;
      return Evaluate (Choice, Re, Ed);
   end Friction_Factor_With;
end Ricemath_Fluid_Friction.Generic_Dispatch;
