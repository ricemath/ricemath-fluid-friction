with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Explicit_1984_2002 is
   subtype Real is Values.Number;
   use type Values.Number;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   function Serghides_1 (Re, Ed : Real) return Values.Result is
      Check                                             :
        constant Values.Result := Values.Check_Inputs (Re, Ed);
      Two, Roughness, A, B, D, Difference, Inverse_Sqrt : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Two := C (2.0);
      Roughness := Ed / C (3.7);
      A := -Two * Math.Log (Roughness + C (12.0) / Re, 10.0);
      B := -Two * Math.Log (Roughness + C (2.51) * A / Re, 10.0);
      D := -Two * Math.Log (Roughness + C (2.51) * B / Re, 10.0);
      Difference := B - A;
      Inverse_Sqrt := A - Difference * Difference / (D - Two * B + A);
      return Values.Checked_Value (C (1.0) / (Inverse_Sqrt * Inverse_Sqrt));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Serghides_1;

   function Serghides_2 (Re, Ed : Real) return Values.Result is
      Check                                                   :
        constant Values.Result := Values.Check_Inputs (Re, Ed);
      Two, Roughness, A, B, Initial, Difference, Inverse_Sqrt : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Two := C (2.0);
      Roughness := Ed / C (3.7);
      A := -Two * Math.Log (Roughness + C (12.0) / Re, 10.0);
      B := -Two * Math.Log (Roughness + C (2.51) * A / Re, 10.0);
      Initial := C (4.781);
      Difference := A - Initial;
      Inverse_Sqrt :=
        Initial - Difference * Difference / (B - Two * A + Initial);
      return Values.Checked_Value (C (1.0) / (Inverse_Sqrt * Inverse_Sqrt));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Serghides_2;

   function Tsal_1989 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      A, Fd : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      A := C (0.11) * Math."**" (C (68.0) / Re + Ed, C (0.25));
      if A >= C (0.018) then
         Fd := A;
      else
         Fd := C (0.0028) + C (0.85) * A;
      end if;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Tsal_1989;

   function Manadilli_1997 (Re, Ed : Real) return Values.Result is
      Check                  : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      Argument, Inverse_Sqrt : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Argument :=
        Ed / C (3.7) + C (95.0) / Math."**" (Re, C (0.983)) - C (96.82) / Re;
      Inverse_Sqrt := -C (2.0) * Math.Log (Argument, 10.0);
      return Values.Checked_Value (C (1.0) / (Inverse_Sqrt * Inverse_Sqrt));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Manadilli_1997;

   function Romeo_2002 (Re, Ed : Real) return Values.Result is
      Check                              : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      Inner, Middle, Outer, Inverse_Sqrt : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Inner :=
        Math."**" (Ed / C (7.7918), C (0.9924))
        + Math."**" (C (5.3326) / (C (208.815) + Re), C (0.9345));
      Middle := Ed / C (3.827) - C (4.567) / Re * Math.Log (Inner, 10.0);
      Outer := Ed / C (3.7065) - C (5.0272) / Re * Math.Log (Middle, 10.0);
      Inverse_Sqrt := -C (2.0) * Math.Log (Outer, 10.0);
      return Values.Checked_Value (C (1.0) / (Inverse_Sqrt * Inverse_Sqrt));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Romeo_2002;
end Ricemath_Fluid_Friction.Generic_Explicit_1984_2002;
