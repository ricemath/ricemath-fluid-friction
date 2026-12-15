with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Explicit_1947_1973 is
   subtype Real is Values.Number;
   use type Values.Number;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function C (C64 : Long_Float) return Real
   is (Real (C64));

   subtype Choice is Method range Moody .. Eck_1973;
   function Evaluate (Kind : Choice; Re, Ed : Real) return Values.Result is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
      Fd    : Real;
      A, L  : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      case Kind is
         when Moody          =>
            --  The cube-root argument is positive; use the native real power.
            Fd :=
              C (0.0055)
              * (1.0
                 + Math."**"
                     (C (20000.0) * Ed + C (1.0E6) / Re, C (1.0 / 3.0)));

         when Alshul_1952    =>
            Fd := C (0.11) * Math."**" (C (68.0) / Re + Ed, C (0.25));

         when Wood_1966      =>
            A := C (1.62) * Math."**" (Ed, C (0.134));
            Fd :=
              C (0.094)
              * Math."**" (Ed, C (0.225))
              + C (0.53) * Ed
              + C (88.0) * Math."**" (Ed, C (0.4)) * Math."**" (Re, -A);

         when Churchill_1973 =>
            L :=
              Math.Log
                (Ed / C (3.7) + Math."**" (C (7.0) / Re, C (0.9)), 10.0);
            Fd := C (0.25) / (L * L);

         when Eck_1973       =>
            L := Math.Log (Ed / C (3.715) + C (15.0) / Re, 10.0);
            Fd := C (0.25) / (L * L);
      end case;
      return Values.Checked_Value (Fd);
   exception
      when Constraint_Error | Ada.Numerics.Argument_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Evaluate;

   function Moody (Re, Ed : Real) return Values.Result
   is (Evaluate (Ricemath_Fluid_Friction.Moody, Re, Ed));

   function Alshul_1952 (Re, Ed : Real) return Values.Result
   is (Evaluate (Ricemath_Fluid_Friction.Alshul_1952, Re, Ed));

   function Wood_1966 (Re, Ed : Real) return Values.Result
   is (Evaluate (Ricemath_Fluid_Friction.Wood_1966, Re, Ed));

   function Churchill_1973 (Re, Ed : Real) return Values.Result
   is (Evaluate (Ricemath_Fluid_Friction.Churchill_1973, Re, Ed));

   function Eck_1973 (Re, Ed : Real) return Values.Result
   is (Evaluate (Ricemath_Fluid_Friction.Eck_1973, Re, Ed));
end Ricemath_Fluid_Friction.Generic_Explicit_1947_1973;
