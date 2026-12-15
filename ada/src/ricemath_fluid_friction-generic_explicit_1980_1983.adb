with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Explicit_1980_1983 is
   subtype Real is Values.Number;
   use type Values.Number;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   function Shacham_1980 (Re, Ed : Real) return Values.Result is
      Check          : constant Values.Result := Values.Check_Inputs (Re, Ed);
      A, Inner, Term : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      A := Ed / C (3.7);
      Inner := A + C (14.5) / Re;
      Term :=
        -C (4.0) * Math.Log (A - C (5.02) / Re * Math.Log (Inner, 10.0), 10.0);
      return Values.Checked_Value (C (4.0) / (Term * Term));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Shacham_1980;

   function Barr_1981 (Re, Ed : Real) return Values.Result is
      Check               : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      Correction, A, Term : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Correction :=
        C (1.0)
        + Math."**" (Re, C (0.52)) / C (29.0) * Math."**" (Ed, C (0.7));
      A :=
        Ed
        / C (3.7)
        + C (4.518) * Math.Log (Re / C (7.0), 10.0) / (Re * Correction);
      Term := -C (2.0) * Math.Log (A, 10.0);
      return Values.Checked_Value (C (1.0) / (Term * Term));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Barr_1981;

   function Zigrang_Sylvester_1 (Re, Ed : Real) return Values.Result is
      Check       : constant Values.Result := Values.Check_Inputs (Re, Ed);
      A, A5, Term : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      A := Ed / C (3.7);
      A5 := A + C (13.0) / Re;
      Term :=
        -C (4.0) * Math.Log (A - C (5.02) / Re * Math.Log (A5, 10.0), 10.0);
      return Values.Checked_Value (C (4.0) / (Term * Term));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Zigrang_Sylvester_1;

   function Zigrang_Sylvester_2 (Re, Ed : Real) return Values.Result is
      Check              : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      A, B, A5, A6, Term : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      A := Ed / C (3.7);
      B := C (5.02) / Re;
      A5 := A + C (13.0) / Re;
      A6 := A - B * Math.Log (A5, 10.0);
      Term := -C (4.0) * Math.Log (A - B * Math.Log (A6, 10.0), 10.0);
      return Values.Checked_Value (C (4.0) / (Term * Term));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Zigrang_Sylvester_2;

   function Haaland (Re, Ed : Real) return Values.Result is
      Check   : constant Values.Result := Values.Check_Inputs (Re, Ed);
      A, Term : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      A := Math."**" (Ed / C (3.7), C (1.11)) + C (6.9) / Re;
      Term := -C (3.6) * Math.Log (A, 10.0);
      return Values.Checked_Value (C (4.0) / (Term * Term));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Haaland;
end Ricemath_Fluid_Friction.Generic_Explicit_1980_1983;
