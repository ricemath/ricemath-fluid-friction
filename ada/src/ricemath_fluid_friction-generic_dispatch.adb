with Ada.Characters.Handling;

package body Ricemath_Fluid_Friction.Generic_Dispatch
  with SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   use type Values.Number;
   function Name (Choice : Method) return String is
   begin
      case Choice is
         when Brkic_2011_One =>
            return "brkic_2011_1";

         when Brkic_2011_Two =>
            return "brkic_2011_2";

         when others         =>
            return Ada.Characters.Handling.To_Lower (Method'Image (Choice));
      end case;
   end Name;

   function Friction_Factor (Re, Ed : Values.Number) return Values.Result is
   begin
      return Friction_Factor_With (Clamond, Re, Ed);
   end Friction_Factor;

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
