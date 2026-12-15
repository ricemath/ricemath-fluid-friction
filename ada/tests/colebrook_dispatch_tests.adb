with AUnit.Assertions;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Dispatch;

package body Colebrook_Dispatch_Tests is
   pragma Linker_Options ("-lm");
   package RFF renames Ricemath_Fluid_Friction;
   use type RFF.Method;
   package Values is new RFF.Generic_Values (Real);
   --  These system math calls test the algorithm only. They do not establish
   --  parity with the pending Ada ports of the Rust libm functions.
   function Log_64 (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "log";
   function Exp_64 (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "exp";
   function Log1p_64 (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "log1p";
   function Log_32 (X : Float) return Float
   with Import, Convention => C, External_Name => "logf";
   function Exp_32 (X : Float) return Float
   with Import, Convention => C, External_Name => "expf";
   function Log1p_32 (X : Float) return Float
   with Import, Convention => C, External_Name => "log1pf";
   function Ln (X : Real) return Real
   is (if Real'Size = 32
       then Real (Log_32 (Float (X)))
       else Real (Log_64 (Long_Float (X))));
   function Exp (X : Real) return Real
   is (if Real'Size = 32
       then Real (Exp_32 (Float (X)))
       else Real (Exp_64 (Long_Float (X))));
   function Ln_1p (X : Real) return Real
   is (if Real'Size = 32
       then Real (Log1p_32 (Float (X)))
       else Real (Log1p_64 (Long_Float (X))));
   package Solver is new RFF.Generic_Colebrook (Values, Ln, Exp, Ln_1p);
   Last_Method : RFF.Method := RFF.Laminar;
   function Evaluate (Choice : RFF.Method; Re, Ed : Real) return Values.Result
   is
      pragma Unreferenced (Ed);
   begin
      Last_Method := Choice;
      return (Success => True, Value => 64.0 / Re);
   end Evaluate;
   package Dispatch is new RFF.Generic_Dispatch (Values, Evaluate);

   procedure Run is
      use AUnit.Assertions;
      R : Values.Result;
   begin
      R := Solver.Colebrook (1.0E5, 1.0E-4);
      Assert (R.Success and then R.Value > 0.0, "Colebrook example");
      for Choice in RFF.Method loop
         R := Dispatch.Friction_Factor_With (Choice, 1000.0, 1.0E-4);
         Assert (R.Success and then R.Value = 0.064, "laminar result");
         Assert (Last_Method = RFF.Laminar, "laminar override");
         R := Dispatch.Friction_Factor_With (Choice, 2040.0, 1.0E-4);
         Assert (Last_Method = Choice, "transition selects exact method");
      end loop;
      R := Dispatch.Friction_Factor (2040.0, 0.0);
      Assert (R.Success, "default success");
      Assert (Last_Method = RFF.Clamond, "default selects Clamond");
   end Run;
end Colebrook_Dispatch_Tests;
