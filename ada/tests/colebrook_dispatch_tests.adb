with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Dispatch;

package body Colebrook_Dispatch_Tests is
   pragma Linker_Options ("-lm");
   package RFF renames Ricemath_Fluid_Friction;
   use type RFF.Method;
   use AUnit.Assertions;
   use type RFF.Errors.Error_Kind;
   package Values is new RFF.Generic_Values (Real);
   --  These system math calls test the algorithm only. They do not establish
   --  parity with the pending Ada ports of the Rust libm functions.
   function Sqrt_64 (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "sqrt";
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
   Last_Method      : RFF.Method := RFF.Laminar;
   Last_Re, Last_Ed : Real := 0.0;
   function Evaluate (Choice : RFF.Method; Re, Ed : Real) return Values.Result
   is
   begin
      Last_Method := Choice;
      Last_Re := Re;
      Last_Ed := Ed;
      if Ed = 4.0 then
         return Values.Checked_Value (-1.0);
      end if;
      return (Success => True, Value => 64.0 / Re);
   end Evaluate;
   package Dispatch is new RFF.Generic_Dispatch (Values, Evaluate);

   procedure Check_Error
     (R : Values.Result; Kind : RFF.Errors.Error_Kind; Name : String := "") is
   begin
      Assert (not R.Success and then R.Error.Kind = Kind, "error kind");
      if Kind = RFF.Errors.Invalid_Input then
         Assert (R.Error.Name.all = Name, "error input name");
      end if;
   end Check_Error;

   function Special (Text : String) return Real is
      Present : Boolean;
   begin
      return Real (Fixture_Reader.To_Real (Text, Present));
   end Special;

   procedure Errors is
      type Numbers is array (Positive range <>) of Real;
      Bad_Re : constant Numbers :=
        [0.0, -1.0, Special ("nan"), Special ("inf")];
      Bad_Ed : constant Numbers := [-1.0, Special ("nan"), Special ("inf")];
      R      : Values.Result;
   begin
      for Bad of Bad_Re loop
         Check_Error
           (Solver.Colebrook (Bad, -1.0), RFF.Errors.Invalid_Input, "re");
         for Choice in RFF.Method loop
            Check_Error
              (Dispatch.Friction_Factor_With (Choice, Bad, -1.0),
               RFF.Errors.Invalid_Input,
               "re");
         end loop;
      end loop;
      for Bad of Bad_Ed loop
         Check_Error
           (Solver.Colebrook (1.0E5, Bad), RFF.Errors.Invalid_Input, "ed");
         for Choice in RFF.Method loop
            for Re of Numbers'[1000.0, 2040.0] loop
               Check_Error
                 (Dispatch.Friction_Factor_With (Choice, Re, Bad),
                  RFF.Errors.Invalid_Input,
                  "ed");
               Check_Error
                 (Dispatch.Friction_Factor (Re, Bad),
                  RFF.Errors.Invalid_Input,
                  "ed");
            end loop;
         end loop;
      end loop;
      Check_Error (Solver.Colebrook (1.0E5, 4.0), RFF.Errors.No_Value);
      R := Solver.Colebrook (Real'Last, 30.0);
      Check_Error (R, RFF.Errors.No_Value);
      Assert
        (R.Error.Reason.all = "ed * re overflows", "overflow before domain");
      R := Solver.Colebrook (0.0, 0.0);
      Assert
        (RFF.Errors.Message (R.Error)
         = "invalid input re: must be finite and greater than 0",
         "error text");
   end Errors;

   procedure Replay_Row (Line : String) is
      use Ada.Strings.Unbounded;
      function Field (Index : Positive) return String
      is (To_String (Fixture_Reader.Field (Line, Index)));
      function Number (Index : Positive) return Long_Float is
         Present : Boolean;
      begin
         return Fixture_Reader.To_Real (Field (Index), Present);
      end Number;
      Re                      : constant Real := Real (Number (2));
      Ed                      : constant Real := Real (Number (3));
      R                       : constant Values.Result :=
        Solver.Colebrook (Re, Ed);
      O, X, Y, Root, Residual : Long_Float;
      K                       : constant Long_Float := Number (8);
      Eps                     : constant Long_Float :=
        Long_Float (Real'Model_Epsilon);
   begin
      if Field (5) = "-" then
         Check_Error (R, RFF.Errors.No_Value);
         return;
      end if;
      Assert (R.Success, "fixture result " & Line);
      Y := Long_Float (R.Value);
      O := Number (5);
      Assert (Y > 0.0 and then Values.Is_Finite (R.Value), "positive finite");
      Assert (abs (Y - O) <= K * Eps * abs O, "route O " & Line);
      if Field (7) /= "-" then
         X := Number (7);
         Assert
           (abs (Y - X) <= K * Eps * abs X + abs (X - O), "route X " & Line);
      end if;
      if Real'Size = 64 then
         Root := 1.0 / Sqrt_64 (Y);
         Residual :=
           Root
           + 2.0
             * Log_64 (Long_Float (Ed) / 3.7 + 2.51 * Root / Long_Float (Re))
             / Log_64 (10.0);
         Assert
           (abs Residual <= 2.0 * K * Eps * Root, "route P residual " & Line);
      end if;
   end Replay_Row;

   procedure Replay is
      use Ada.Text_IO;
      use Ada.Strings.Unbounded;
      File      : File_Type;
      Count     : Natural := 0;
      File_Name : constant String :=
        (if Real'Size = 32 then "friction_f32.tsv" else "friction.tsv");
      Seen      : array (RFF.Method) of Boolean := [others => False];
   begin
      Open (File, In_File, "tests/fixtures/" & File_Name);
      while not End_Of_File (File) loop
         declare
            Line  : constant String := Get_Line (File);
            Label : constant String :=
              To_String (Fixture_Reader.Field (Line, 1));
         begin
            for Choice in RFF.Method loop
               if Label = Dispatch.Name (Choice) then
                  Seen (Choice) := True;
               end if;
            end loop;
            if To_String (Fixture_Reader.Field (Line, 1)) = "colebrook" then
               Replay_Row (Line);
               Count := Count + 1;
            end if;
         end;
      end loop;
      Close (File);
      for Choice in RFF.Method loop
         Assert (Seen (Choice), "fixture label " & Dispatch.Name (Choice));
      end loop;
      Assert
        (Count = (if Real'Size = 32 then 276 else 278), "Colebrook row count");
   end Replay;

   procedure Routing is
      type Numbers is array (Positive range <>) of Real;
      R : Values.Result;
   begin
      for Choice in RFF.Method loop
         for Re of Numbers'[1000.0, 2039.0] loop
            R := Dispatch.Friction_Factor_With (Choice, Re, 1.0E-4);
            Assert (R.Success and then R.Value = 64.0 / Re, "laminar result");
            Assert (Last_Method = RFF.Laminar, "laminar override");
         end loop;
         for Re of Numbers'[2040.0, 2041.0, 1.0E5] loop
            R := Dispatch.Friction_Factor_With (Choice, Re, 1.0E-4);
            Assert (R.Success, "selected success");
            Assert (Last_Method = Choice, "transition selects exact method");
            Assert (Last_Re = Re and then Last_Ed = 1.0E-4, "callback inputs");
         end loop;
         for Other in RFF.Method loop
            Assert
              (Choice = Other
               or else Dispatch.Name (Choice) /= Dispatch.Name (Other),
               "distinct method names");
         end loop;
      end loop;
      Check_Error
        (Dispatch.Friction_Factor (2040.0, 4.0), RFF.Errors.No_Value);
      R := Dispatch.Friction_Factor (2040.0, 0.0);
      Assert (R.Success, "default success");
      Assert (Last_Method = RFF.Clamond, "default selects Clamond");
   end Routing;

   procedure Run is
   begin
      Replay;
      Errors;
      Routing;
   end Run;
end Colebrook_Dispatch_Tests;
