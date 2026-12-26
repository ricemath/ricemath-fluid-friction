with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Explicit_2010_2011 is
   subtype Real is Values.Number;
   use type Values.Number;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   --  Correct the rounding of 1+X before taking its logarithm.
   function Log_One_Plus (X : Real) return Real is
      Sum : constant Real := C (1.0) + X;
   begin
      if Sum = C (1.0) then
         return X;
      end if;
      return Math.Log (Sum) * (X / (Sum - C (1.0)));
   end Log_One_Plus;

   function Brkic_Beta (Re : Real) return Real is
      Scaled_Re : constant Real := C (1.1) * Re;
   begin
      return
        Math.Log
          (Re / (C (1.816) * Math.Log (Scaled_Re / Log_One_Plus (Scaled_Re))));
   end Brkic_Beta;

   function Papaevangelo_2010 (Re, Ed : Real) return Values.Result is
      Check        : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Q, Q2, A, Fd : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Q := C (7.0) - Math.Log (Re, 10.0);
      Q2 := Q * Q;
      A :=
        Math.Log
          (Ed / C (3.615) + C (7.366) / Math."**" (Re, C (0.9142)), 10.0);
      Fd := (C (0.2479) - C (0.000_094_7) * Q2 * Q2) / (A * A);
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Papaevangelo_2010;

   function Brkic_2011_1 (Re, Ed : Real) return Values.Result is
      Check   : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Beta, A : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Beta := Brkic_Beta (Re);
      --  At a tiny Re the inner logarithm rounds to zero and Beta is lost.
      if Beta - Beta /= C (0.0) then
         return Values.No_Value (Errors.No_Factor'Access);
      end if;
      A :=
        -C (2.0)
        * Math.Log
            (Math."**" (C (10.0), -C (4343.0 / 10000.0) * Beta)
             + Ed / C (3.71),
             10.0);
      return Values.Checked_Value (C (1.0) / (A * A));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Brkic_2011_1;

   function Brkic_2011_2 (Re, Ed : Real) return Values.Result is
      Check   : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Beta, A : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Beta := Brkic_Beta (Re);
      A := -C (2.0) * Math.Log (C (2.18) * Beta / Re + Ed / C (3.71), 10.0);
      return Values.Checked_Value (C (1.0) / (A * A));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Brkic_2011_2;

   function Fang_2011 (Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      A     : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      A :=
        Math.Log
          (C (0.234)
           * Math."**" (Ed, C (1.1007))
           - C (60.525) / Math."**" (Re, C (1.1105))
           + C (56.291) / Math."**" (Re, C (1.0712)));
      return Values.Checked_Value (C (1.613) / (A * A));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Fang_2011;
end Ricemath_Fluid_Friction.Generic_Explicit_2010_2011;
