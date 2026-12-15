with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Explicit_2006_2009 is
   subtype Real is Values.Number;
   use type Values.Number;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   function Sonnad_Goudar_2006 (Re, Ed : Real) return Values.Result is
      Check                      : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      Scaled_Re, S, Inverse_Sqrt : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Scaled_Re := C (0.4587) * Re;
      S := C (0.1240) * Ed * Re + Math.Log (Scaled_Re);
      Inverse_Sqrt :=
        C (0.8686) * Math.Log (Scaled_Re / Math."**" (S, S / (S + C (1.0))));
      return Values.Checked_Value (C (1.0) / (Inverse_Sqrt * Inverse_Sqrt));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Sonnad_Goudar_2006;

   function Rao_Kumar_2007 (Re, Ed : Real) return Values.Result is
      Check                                   : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      Log_Re, Beta, Denominator, Inverse_Sqrt : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Log_Re := Math.Log (Re / C (6.5));
      Beta := C (1.0) - C (0.55) * Math.Exp (-C (0.33) * Log_Re * Log_Re);
      Denominator := (C (0.444) + C (0.135) * Re) / Re * Beta;
      Inverse_Sqrt :=
        C (2.0) * Math.Log ((C (1.0) / (C (2.0) * Ed)) / Denominator, 10.0);
      return Values.Checked_Value (C (1.0) / (Inverse_Sqrt * Inverse_Sqrt));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Rao_Kumar_2007;

   function Buzzelli_2008 (Re, Ed : Real) return Values.Result is
      Check                : constant Values.Result :=
        Values.Check_Inputs (Re, Ed);
      B1, B2, Inverse_Sqrt : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      B1 :=
        (C (0.774) * Math.Log (Re) - C (1.41))
        / (C (1.0) + C (1.32) * Math.Sqrt (Ed));
      B2 := Ed / C (3.7) * Re + C (2.51) * B1;
      Inverse_Sqrt :=
        B1
        - (B1 + C (2.0) * Math.Log (B2 / Re, 10.0))
          / (C (1.0) + C (2.18) / B2);
      return Values.Checked_Value (C (1.0) / (Inverse_Sqrt * Inverse_Sqrt));
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Buzzelli_2008;

   function Avci_Karagoz_2009 (Re, Ed : Real) return Values.Result is
      Check         : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Roughness, Fd : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Roughness :=
        C (1.0) + C (0.01) * Re * Ed * (C (1.0) + C (10.0) * Math.Sqrt (Ed));
      Fd :=
        C (6.4) / Math."**" (Math.Log (Re) - Math.Log (Roughness), C (2.4));
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Avci_Karagoz_2009;
end Ricemath_Fluid_Friction.Generic_Explicit_2006_2009;
