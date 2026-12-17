package body Ricemath_Fluid_Friction.Generic_Laminar is
   use type Values.Number;
   function Laminar (Re : Values.Number) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, 0.0);
      C64   : constant Long_Float := 64.0;
   begin
      if not Check.Success then
         return Check;
      end if;
      return Values.Checked_Value (Values.Number (C64) / Re);
   exception
      when Constraint_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Laminar;
end Ricemath_Fluid_Friction.Generic_Laminar;
