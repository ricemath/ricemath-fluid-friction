package body Ricemath_Fluid_Friction.Errors
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input =>
            return "invalid input " & E.Name.all & ": " & E.Reason.all;
         when No_Value =>
            return "no value: " & E.Reason.all;
      end case;
   end Message;

end Ricemath_Fluid_Friction.Errors;
