with AUnit.Assertions;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Dispatch;

package body Colebrook_Dispatch_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   use type RFF.Method;
   use AUnit.Assertions;
   package Err renames RFF.Errors;
   use Fixture_Reader;
   use Ada.Strings.Unbounded;
   use type Err.Error_Kind;
   use type Err.Text;
   package V is new RFF.Generic_Values (Real);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   package CB is new RFF.Generic_Colebrook (V, Ln, Exp, Ln_1p);
   Sentinel         : V.Result := (Success => True, Value => 1.0);
   Routing_Only     : Boolean := False;
   function Clamond (Re, Ed : Real) return V.Result is
      K1                          : constant Long_Float :=
        0.123_968_186_335_417_55;
      K2                          : constant Long_Float :=
        0.779_397_488_455_681_9;
      K3                          : constant Long_Float :=
        1.325_474_527_619_599_6;
      Fifth                       : constant Long_Float := 0.2;
      X1                          : constant Real := Ed * Re * Real (K1);
      X2                          : constant Real := Ln (Re) - Real (K2);
      Third                       : constant Real := 1.0 / 3.0;
      F                           : Real := X2 - Real (Fifth);
      Sum, Shifted, E, B, Inverse : Real;
   begin
      Sum := X1 + F;
      Shifted := 1.0 + Sum;
      E := (Ln (Sum) - Real (Fifth)) / Shifted;
      F :=
        F - (Shifted + 0.5 * E) * E * Sum / (Shifted + E * (1.0 + Third * E));
      Sum := X1 + F;
      Shifted := 1.0 + Sum;
      E := (Ln (Sum) + F - X2) / Shifted;
      B := Shifted + E * (1.0 + Third * E);
      Inverse := B / (B * F - (Shifted + 0.5 * E) * E * Sum);
      return V.Checked_Value (Real (K3) * (Inverse * Inverse));
   end Clamond;
   Last_Method      : RFF.Method := RFF.Laminar;
   Last_Re, Last_Ed : Real := 0.0;
   function Evaluate (Choice : RFF.Method; Re, Ed : Real) return V.Result is
   begin
      Last_Method := Choice;
      Last_Re := Re;
      Last_Ed := Ed;
      if Routing_Only then
         return Sentinel;
      elsif Choice = RFF.Colebrook then
         return CB.Colebrook (Re, Ed);
      elsif Choice = RFF.Clamond and then Ed /= 4.0 then
         return Clamond (Re, Ed);
      elsif Ed = 4.0 then
         return V.Checked_Value (-1.0);
      end if;
      return (Success => True, Value => 64.0 / Re);
   end Evaluate;
   package D is new RFF.Generic_Dispatch (V, Evaluate);
   procedure Check_Error (R : V.Result; Name : String := "") is
      Kind : constant Err.Error_Kind :=
        (if Name = "" then Err.No_Value else Err.Invalid_Input);
   begin
      Assert (not R.Success and then R.Error.Kind = Kind, "error kind");
      Assert (Name = "" or else R.Error.Name.all = Name, "error input name");
   end Check_Error;
   function Special (Text : String) return Real is
      Present : Boolean;
   begin
      return Real (To_Real (Text, Present));
   end Special;
   type Numbers is array (Positive range <>) of Real;
   procedure Check_Inputs is
      R : V.Result;
   begin
      for Choice in RFF.Method loop
         for Bad of Numbers'[0.0, -1.0, Special ("nan"), Special ("inf")] loop
            Check_Error (CB.Colebrook (Bad, -1.0), "re");
            Check_Error (D.Friction_Factor_With (Choice, Bad, -1.0), "re");
         end loop;
         for Bad of Numbers'[-1.0, Special ("nan"), Special ("inf")] loop
            Check_Error (CB.Colebrook (1.0E5, Bad), "ed");
            for Re of Numbers'[1000.0, 2040.0] loop
               Check_Error (D.Friction_Factor_With (Choice, Re, Bad), "ed");
               Check_Error (D.Friction_Factor (Re, Bad), "ed");
            end loop;
         end loop;
      end loop;
      Check_Error (CB.Colebrook (1.0E5, 4.0));
      Check_Error (CB.Colebrook (Real'Succ (0.0), 0.0));
      Check_Error (CB.Colebrook (Real'Succ (0.0), 3.6));
      for Ed of Numbers'[3.3, 3.6, Real'Pred (Real (Long_Float'(3.7)))] loop
         R := CB.Colebrook (1.0E5, Ed);
         Assert (R.Success, "near-limit solution");
      end loop;
      Check_Error (CB.Colebrook (Real'Last, 1.0));
      R := CB.Colebrook (Real'Last, 30.0);
      Check_Error (R);
      Assert
        (R.Error.Reason.all = "ed * re overflows", "overflow before domain");
   end Check_Inputs;
   procedure Check_Transition is
      R : V.Result;
   begin
      for Choice in RFF.Method loop
         for Re of Numbers'[1000.0, 2039.0] loop
            R := D.Friction_Factor_With (Choice, Re, 1.0E-4);
            Assert (R.Success and then R.Value = 64.0 / Re, "laminar result");
            Assert (Last_Method = RFF.Laminar, "laminar override");
         end loop;
         for Re of Numbers'[2040.0, 2041.0, 1.0E5] loop
            R := D.Friction_Factor_With (Choice, Re, 1.0E-4);
            Assert (R.Success, "selected success");
            Assert (Last_Method = Choice, "selected method");
            Assert (Last_Re = Re and then Last_Ed = 1.0E-4, "callback inputs");
         end loop;
         for Other in RFF.Method loop
            Assert
              (Choice = Other or else D.Name (Choice) /= D.Name (Other),
               "distinct method names");
         end loop;
      end loop;
      Check_Error (D.Friction_Factor (2040.0, 4.0));
      R := D.Friction_Factor (2040.0, 0.0);
      Assert (R.Success, "default success");
      Assert (Last_Method = RFF.Clamond, "default selects Clamond");
   end Check_Transition;
   procedure Replay_Row (Line : String) is
      function Field (Index : Positive) return String
      is (To_String (Fixture_Reader.Field (Line, Index)));
      function Number (Index : Positive) return Long_Float is
         Present : Boolean;
      begin
         return To_Real (Field (Index), Present);
      end Number;
      Re                      : constant Real := Real (Number (2));
      Ed                      : constant Real := Real (Number (3));
      R                       : constant V.Result := CB.Colebrook (Re, Ed);
      O, X, Y, Root, Residual : Long_Float;
      K                       : constant Long_Float := Number (8);
      Eps                     : constant Long_Float :=
        Long_Float (Real'Model_Epsilon);
   begin
      if Field (5) = "-" then
         Check_Error (R);
         return;
      end if;
      Assert (R.Success, "fixture result " & Line);
      Y := Long_Float (R.Value);
      O := Number (5);
      Assert (abs (Y - O) <= K * Eps * abs O, "route O " & Line);
      if Field (7) /= "-" then
         X := Number (7);
         Assert
           (abs (Y - X) <= K * Eps * abs X + abs (X - O), "route X " & Line);
      end if;
      if Real'Size = 64 then
         Root := 1.0 / Math.Sqrt (Y);
         Residual :=
           Root
           + 2.0
             * Math.Log
                 (Long_Float (Ed) / 3.7 + 2.51 * Root / Long_Float (Re), 10.0);
         Assert
           (abs Residual <= 2.0 * K * Eps * Root, "route P residual " & Line);
      end if;
   end Replay_Row;
   procedure Replay is
      use Ada.Text_IO;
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
               if Label = D.Name (Choice) then
                  Seen (Choice) := True;
               end if;
            end loop;
            if Label = "colebrook" then
               Replay_Row (Line);
               Count := Count + 1;
            end if;
         end;
      end loop;
      Close (File);
      for Choice in RFF.Method loop
         Assert (Seen (Choice), "fixture label " & D.Name (Choice));
      end loop;
      Assert
        (Count = (if Real'Size = 32 then 276 else 278), "Colebrook row count");
   end Replay;
   procedure Check_Routing (Line : String; Choice : RFF.Method) is
      function F (I : Positive) return String
      is (To_String (Fixture_Reader.Field (Line, I)));
      Present : Boolean;
      Re      : Real := Real (To_Real (F (2), Present));
      Ed      : Real;
      R       : V.Result;
   begin
      if not Present then
         Re := 1.0E5;
      end if;
      Ed := Real (To_Real (F (3), Present));
      if not Present then
         Ed := 0.0;
      end if;
      --  A sentinel checks forwarding, independently of formula arithmetic.
      Sentinel :=
        (Success => True, Value => Real (RFF.Method'Pos (Choice) + 1) / 64.0);
      Routing_Only := True;
      R := D.Friction_Factor_With (Choice, Re, Ed);
      Assert (R.Success and then R.Value = Sentinel.Value, "forward value");
      Assert
        (Last_Method = (if Re < 2040.0 then RFF.Laminar else Choice),
         "fixture method routing " & Line);
      Assert (Last_Re = Re and then Last_Ed = Ed, "fixture arguments");
      Sentinel := V.Checked_Value (-1.0);
      R := D.Friction_Factor_With (Choice, Re, Ed);
      Check_Error (R);
      Assert (R.Error.Reason = Sentinel.Error.Reason, "forward error reason");
      Routing_Only := False;
   end Check_Routing;
   procedure Replay_Dispatch is
      use Ada.Text_IO;
      File          : File_Type;
      File_Name     : constant String :=
        (if Real'Size = 32 then "friction_f32.tsv" else "friction.tsv");
      Count, Routed : Natural := 0;
      Present       : Boolean;
   begin
      Open (File, In_File, "tests/fixtures/" & File_Name);
      while not End_Of_File (File) loop
         declare
            Line       : constant String := Get_Line (File);
            function F (I : Positive) return String
            is (To_String (Fixture_Reader.Field (Line, I)));
            Label      : constant String := F (1);
            Re, Ed     : Real;
            R          : V.Result;
            O, K, Y, X : Long_Float;
         begin
            for Choice in RFF.Method loop
               if Label = D.Name (Choice) then
                  Check_Routing (Line, Choice);
                  Routed := Routed + 1;
               end if;
            end loop;
            if Label = "friction_factor" then
               Re := Real (To_Real (F (2), Present));
               Ed := Real (To_Real (F (3), Present));
               R := D.Friction_Factor (Re, Ed);
               O := To_Real (F (5), Present);
               Assert (Present and then R.Success, "default fixture " & Line);
               K := To_Real (F (8), Present);
               Y := Long_Float (R.Value);
               Assert
                 (abs (Y - O) <= K * Long_Float (Real'Model_Epsilon) * abs O,
                  "default route O " & Line);
               X := To_Real (F (7), Present);
               if Present then
                  Assert
                    (abs (Y - X)
                     <= K
                        * Long_Float (Real'Model_Epsilon)
                        * abs X
                        + abs (X - O),
                     "default route X " & Line);
               end if;
               Count := Count + 1;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Count = 27, "default dispatcher row count");
      Assert
        (Routed = (if Real'Size = 32 then 4443 else 4445),
         "method fixture routing count");
   end Replay_Dispatch;
   procedure Run is
   begin
      Replay;
      Check_Inputs;
      Check_Transition;
      Replay_Dispatch;
   end Run;
end Colebrook_Dispatch_Tests;
