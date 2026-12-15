with Ada.Numerics.Generic_Elementary_Functions;
package body Ricemath_Fluid_Friction.Generic_Colebrook
  with SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   subtype Real is Values.Number;
   use type Real;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Ln (X : Real) return Real
   is (Math.Log (X));
   function Exp (X : Real) return Real
   is (Math.Exp (X));
   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Math.Log (U) * (X / (U - 1.0));
   end Ln_1p;
   Ln_C_Over_251   : constant Long_Float := -0.779_397_488_455_682;
   Ln10_Over_18574 : constant Long_Float := 0.123_968_186_335_417_56;
   C_Squared       : constant Long_Float := 1.325_474_527_619_599_6;
   Two_Thirds      : constant Long_Float := 2.0 / 3.0;
   Limit_64        : constant Long_Float := 3.7;
   Near_64         : constant Long_Float := 3.3;
   function W0_Exp (L : Real) return Real is
      W                  : Real;
      Ly, Ll, Z, Q, Next : Real;
      Done               : Boolean;
   begin
      if L <= 1.0 then
         Ly := Ln_1p (Exp (L));
         W := Ly * (1.0 - Ln_1p (Ly) / (2.0 + Ly));
      else
         Ll := Ln (L);
         W := L - Ll + Ll / L;
      end if;
      for I in 1 .. 8 loop
         exit when W <= 0.0 or else not Values.Is_Finite (W);
         Z := L - W - Ln (W);
         Q := 2.0 * (1.0 + W) * (1.0 + W + Real (Two_Thirds) * Z);
         Next := W * (1.0 + Z / (1.0 + W) * (Q - Z) / (Q - 2.0 * Z));
         Done := abs (Next - W) <= Real'Model_Epsilon * abs Next;
         W := Next;
         exit when Done;
      end loop;
      return W;
   end W0_Exp;
   function Near_Limit (Ln_X, Ed : Real) return Real is
      Limit         : constant Real := Real (Limit_64);
      S             : constant Real := (Ed - Limit) / Limit;
      X             : constant Real := Exp (Ln_X);
      D             : Real := X * S / (X + 1.0);
      G, Step, Next : Real;
   begin
      for I in 1 .. 12 loop
         G := X * (D - S) + Ln_1p (D);
         Step := G / (X + 1.0 / (1.0 + D));
         Next := D - Step;
         exit when Next /= Next or else Next <= -1.0;
         D := Next;
         exit when abs Step <= Real'Model_Epsilon * abs D;
      end loop;
      return Ln_1p (D);
   end Near_Limit;
   function Colebrook (Re, Ed : Real) return Values.Result is
      Check           : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Ln_X, A, W, Den : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Ln_X := Ln (Re) + Real (Ln_C_Over_251);
      A := Real (Ln10_Over_18574) * Ed * Re;
      if not Values.Is_Finite (A) then
         return Values.No_Value (Colebrook_Overflow'Access);
      end if;
      if Ed > Real (Near_64) then
         if (Ed - Real (Limit_64)) / Real (Limit_64) >= 0.0 then
            return Values.No_Value (Colebrook_No_Solution'Access);
         end if;
         Den := Near_Limit (Ln_X, Ed);
         if Den < 0.0 and then Values.Is_Finite (Den) then
            return Values.Checked_Value (Real (C_Squared) / (Den * Den));
         end if;
      end if;
      W := W0_Exp (Ln_X + A);
      --  Ada Log requires a positive argument. Rust log(0) leads to fd=0.
      if W <= 0.0 then
         return Values.No_Value (Errors.No_Factor'Access);
      end if;
      Den := (if A < 0.5 * W then A - W else Ln (W) - Ln_X);
      if Den >= 0.0 or else Den /= Den then
         return Values.No_Value (Colebrook_No_Solution'Access);
      end if;
      return Values.Checked_Value (Real (C_Squared) / (Den * Den));
   end Colebrook;
end Ricemath_Fluid_Friction.Generic_Colebrook;
