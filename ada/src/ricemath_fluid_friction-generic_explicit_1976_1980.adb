with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Explicit_1976_1980 is
   subtype Real is Values.Number;
   use type Values.Number;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   function Jain_1976 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         S : constant Real :=
           C (2.28)
           - C (4.0)
             * Math.Log (Ed + Math."**" (C (29.843) / Re, C (0.9)), 10.0);
      begin
         Fd := C (4.0) / (S * S);
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Jain_1976;

   function Swamee_Jain_1976 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         S : constant Real :=
           C (-4.0)
           * Math.Log
               (Math."**" (C (6.97) / Re, C (0.9)) + Ed / C (3.7), 10.0);
      begin
         Fd := C (4.0) / (S * S);
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Swamee_Jain_1976;

   function Churchill_1977 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         L  : constant Real :=
           C (2.457)
           * Math.Log (Math."**" (C (7.0) / Re, C (0.9)) + C (0.27) * Ed);
         --  The even power accepts a negative logarithm, as Rust powf does.
         A2 : constant Real := Math."**" (abs L, C (16.0));
         A3 : constant Real := Math."**" (C (37530.0) / Re, C (16.0));
      begin
         Fd :=
           C (8.0)
           * Math."**"
               (Math."**" (C (8.0) / Re, C (12.0))
                + Math."**" (A2 + A3, C (-1.5)),
                C (1.0 / 12.0));
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Churchill_1977;

   function Chen_1979 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         A4 : constant Real :=
           Math."**" (Ed, C (1.1098))
           / C (2.8257)
           + Math."**" (C (7.149) / Re, C (0.8981));
         S  : constant Real :=
           C (-4.0)
           * Math.Log
               (Ed / C (3.7065) - C (5.0452) / Re * Math.Log (A4, 10.0), 10.0);
      begin
         Fd := C (4.0) / (S * S);
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Chen_1979;

   function Round_1980 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         S : constant Real :=
           C (-3.6) * Math.Log (Re / (C (0.135) * Re * Ed + C (6.5)), 10.0);
      begin
         Fd := C (4.0) / (S * S);
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Round_1980;
end Ricemath_Fluid_Friction.Generic_Explicit_1976_1980;
