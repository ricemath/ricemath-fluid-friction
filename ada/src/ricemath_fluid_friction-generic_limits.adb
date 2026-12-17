with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Limits is
   subtype Real is Values.Number;
   use type Real;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   --  Compensate for rounding in 1+X, as the Colebrook package does.
   function Ln_1p (X : Real) return Real is
      U : constant Real := C (1.0) + X;
   begin
      if U = C (1.0) then
         return X;
      end if;
      return Math.Log (U) * (X / (U - C (1.0)));
   end Ln_1p;

   --  Internal Lambert helper from src/lambert.rs: W + ln(W) = L.
   function W0_Exp (L : Real) return Real is
      W, Ly, Ll, Z, Q, Next : Real;
      Done                  : Boolean;
   begin
      if L <= C (1.0) then
         Ly := Ln_1p (Math.Exp (L));
         W := Ly * (C (1.0) - Ln_1p (Ly) / (C (2.0) + Ly));
      else
         Ll := Math.Log (L);
         W := L - Ll + Ll / L;
      end if;
      for I in 1 .. 8 loop
         exit when W <= C (0.0) or else not Values.Is_Finite (W);
         Z := L - W - Math.Log (W);
         Q := C (2.0) * (C (1.0) + W) * (C (1.0) + W + C (2.0 / 3.0) * Z);
         Next :=
           W * (C (1.0) + Z / (C (1.0) + W) * (Q - Z) / (Q - C (2.0) * Z));
         Done := abs (Next - W) <= Real'Model_Epsilon * abs Next;
         W := Next;
         exit when Done;
      end loop;
      return W;
   end W0_Exp;

   function Clamond (Re, Ed : Real) return Values.Result is
      Check                                  : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      Third                                  : constant Real :=
        C (1.0) / C (3.0);
      X1, X2, F, Sum, Shifted, E, B, Inverse : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      X1 := Ed * Re * C (0.123_968_186_335_417_55);
      X2 := Math.Log (Re) - C (0.779_397_488_455_681_9);
      F := X2 - C (0.2);
      Sum := X1 + F;
      Shifted := C (1.0) + Sum;
      E := (Math.Log (Sum) - C (0.2)) / Shifted;
      F :=
        F
        - (Shifted + C (0.5) * E)
          * E
          * Sum
          / (Shifted + E * (C (1.0) + Third * E));
      Sum := X1 + F;
      Shifted := C (1.0) + Sum;
      E := (Math.Log (Sum) + F - X2) / Shifted;
      B := Shifted + E * (C (1.0) + Third * E);
      Inverse := B / (B * F - (Shifted + C (0.5) * E) * E * Sum);
      return
        Values.Checked_Value
          (C (1.325_474_527_619_599_6) * (Inverse * Inverse));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Clamond;

   function Blasius (Re : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, C (0.0));
   begin
      if not Check.Success then
         return Check;
      end if;
      return Values.Checked_Value (C (0.3164) / Math.Sqrt (Math.Sqrt (Re)));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Blasius;

   function Prandtl_Von_Karman_Nikuradse (Re : Real) return Values.Result is
      Check      : constant Values.Result := Values.Check_Inputs (Re, C (0.0));
      Ln_10      : constant Long_Float := 2.302_585_092_994_046;
      Half_Ln_10 : constant Real := C (Ln_10 / 2.0);
      W          : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      W := W0_Exp (Math.Log (Re) + Math.Log (Half_Ln_10 / C (2.51)));
      return Values.Checked_Value ((Half_Ln_10 * Half_Ln_10) / (W * W));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Prandtl_Von_Karman_Nikuradse;

   function Von_Karman (Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (C (1.0), Ed);
      Den   : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Den := C (-2.0) * Math.Log (Ed / C (3.7), C (10.0));
      return Values.Checked_Value (C (1.0) / (Den * Den));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Von_Karman;
end Ricemath_Fluid_Friction.Generic_Limits;
