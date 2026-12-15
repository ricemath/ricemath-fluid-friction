with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Explicit_1947_1973 is
   subtype Real is Values.Number;
   use type Values.Number;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   function Moody (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      --  The cube-root argument is positive; use the native real power.
      Fd :=
        C (0.0055)
        * (1.0 + Math."**" (C (20000.0) * Ed + C (1.0E6) / Re, C (1.0 / 3.0)));
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Moody;

   function Alshul_1952 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Fd := C (0.11) * Math."**" (C (68.0) / Re + Ed, C (0.25));
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Alshul_1952;

   function Wood_1966 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         A : constant Real := C (1.62) * Math."**" (Ed, C (0.134));
      begin
         Fd :=
           C (0.094)
           * Math."**" (Ed, C (0.225))
           + C (0.53) * Ed
           + C (88.0) * Math."**" (Ed, C (0.4)) * Math."**" (Re, -A);
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Wood_1966;

   function Churchill_1973 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         L : constant Real :=
           Math.Log (Ed / C (3.7) + Math."**" (C (7.0) / Re, C (0.9)), 10.0);
      begin
         Fd := C (0.25) / (L * L);
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Churchill_1973;

   function Eck_1973 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      declare
         L : constant Real := Math.Log (Ed / C (3.715) + C (15.0) / Re, 10.0);
      begin
         Fd := C (0.25) / (L * L);
      end;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Eck_1973;
end Ricemath_Fluid_Friction.Generic_Explicit_1947_1973;
