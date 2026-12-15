with AUnit.Assertions;
with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Explicit_1947_1973;
with Ricemath_Fluid_Friction.Generic_Explicit_1976_1980;

package body Explicit_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames RFF.Errors;
   package V is new RFF.Generic_Values (Real);
   package Early is new RFF.Generic_Explicit_1947_1973 (V);
   package Later is new RFF.Generic_Explicit_1976_1980 (V);
   package CB is new RFF.Generic_Colebrook (V);
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use type Err.Error_Kind;
   subtype Choice is RFF.Method range RFF.Moody .. RFF.Round_1980;
   use type RFF.Method;
   type Numbers is array (Positive range <>) of Real;
   function Evaluate (M : Choice; Re, Ed : Real) return V.Result is
   begin
      case M is
         when RFF.Moody            =>
            return Early.Moody (Re, Ed);

         when RFF.Alshul_1952      =>
            return Early.Alshul_1952 (Re, Ed);

         when RFF.Wood_1966        =>
            return Early.Wood_1966 (Re, Ed);

         when RFF.Churchill_1973   =>
            return Early.Churchill_1973 (Re, Ed);

         when RFF.Eck_1973         =>
            return Early.Eck_1973 (Re, Ed);

         when RFF.Jain_1976        =>
            return Later.Jain_1976 (Re, Ed);

         when RFF.Swamee_Jain_1976 =>
            return Later.Swamee_Jain_1976 (Re, Ed);

         when RFF.Churchill_1977   =>
            return Later.Churchill_1977 (Re, Ed);

         when RFF.Chen_1979        =>
            return Later.Chen_1979 (Re, Ed);

         when RFF.Round_1980       =>
            return Later.Round_1980 (Re, Ed);
      end case;
   end Evaluate;
   function F (Line : String; I : Positive) return String
   is (To_String (Fixture_Reader.Field (Line, I)));
   function Number (Text : String) return Long_Float is
      Present : Boolean;
   begin
      return Fixture_Reader.To_Real (Text, Present);
   end Number;
   function N (Line : String; I : Positive) return Long_Float
   is (Number (F (Line, I)));
   procedure Check_Error (R : V.Result; Name : String := "") is
   begin
      Assert (not R.Success, "expected error");
      if Name = "" then
         Assert (R.Error.Kind = Err.No_Value, "No_Value kind");
         Assert (R.Error.Reason.all = Err.No_Factor, "No_Value reason");
      else
         Assert (R.Error.Kind = Err.Invalid_Input, "Invalid_Input kind");
         Assert (R.Error.Name.all = Name, "first invalid input");
         Assert
           (R.Error.Reason.all
            = (if Name = "re" then Err.Positive else Err.Non_Negative),
            "reason");
      end if;
   end Check_Error;
   type Previous_Row is record
      Re, Ed, Y : Long_Float := 0.0;
   end record;
   procedure Check_Value
     (Line     : String;
      Re, Ed   : Real;
      R        : V.Result;
      Previous : in out Previous_Row)
   is
      O    : constant Long_Float := N (Line, 5);
      K    : constant Long_Float := N (Line, 8);
      Eps  : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Y, X : Long_Float;
   begin
      Assert (R.Success, "fixture result " & Line);
      Y := Long_Float (R.Value);
      Assert (abs (Y - O) <= K * Eps * abs O, "route O " & Line);
      if F (Line, 7) /= "-" then
         X := N (Line, 7);
         Assert
           (abs (Y - X) <= K * Eps * abs X + abs (X - O), "route X " & Line);
      end if;
      if F (Line, 4) = "1" and then F (Line, 9) /= "-" then
         declare
            C : constant V.Result := CB.Colebrook (Re, Ed);
         begin
            Assert (C.Success, "Colebrook reference");
            X := Long_Float (C.Value);
            Assert
              (abs (Y - X) <= N (Line, 9) * X + 2.0 * K * Eps * X,
               "route P band " & Line);
         end;
      end if;
      if F (Line, 10) = "yes"
        and then Long_Float (Ed) = Previous.Ed
        and then Long_Float (Re) > Previous.Re
        and then Previous.Y > 0.0
      then
         Assert
           (Y - Previous.Y <= 2.0 * K * Eps * Y,
            "route P monotonicity " & Line);
      end if;
      Previous := (Long_Float (Re), Long_Float (Ed), Y);
   end Check_Value;
   procedure Replay (M : Choice; Label : String) is
      use Ada.Text_IO;
      File          : File_Type;
      Rows, Missing : Natural := 0;
      Previous      : Previous_Row;
   begin
      Open
        (File,
         In_File,
         "tests/fixtures/"
         & (if Real'Size = 32 then "friction_f32.tsv" else "friction.tsv"));
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
         begin
            if F (Line, 1) = Label then
               declare
                  Re : constant Real := Real (N (Line, 2));
                  Ed : constant Real := Real (N (Line, 3));
                  R  : constant V.Result := Evaluate (M, Re, Ed);
               begin
                  Rows := Rows + 1;
                  if F (Line, 5) = "-" then
                     Check_Error (R);
                     Missing := Missing + 1;
                  else
                     Check_Value (Line, Re, Ed, R, Previous);
                  end if;
               end;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Rows = 140, Label & " fixture count");
      Assert
        (Missing = (if M = RFF.Wood_1966 then 14 else 0),
         Label & " No_Value count");
   end Replay;
   procedure Check_Extremes is
      R : V.Result;
   begin
      --  Given overflow in A3, the negative power still permits laminar flow.
      R := Later.Churchill_1977 (1.0, 0.0);
      Assert (R.Success, "Churchill laminar with large A3");
      Assert
        (abs (R.Value - 64.0) <= 128.0 * Real'Model_Epsilon * 64.0,
         "Churchill laminar limit");
      --  Given a negative log, the even A2 power must remain valid.
      Assert (Later.Churchill_1977 (1.0E5, 0.0).Success, "negative log power");
      --  Given finite inputs that overflow the formula, return an error value.
      Check_Error (Early.Moody (1.0, Real'Last));
      Check_Error (Early.Wood_1966 (0.5, Real'Last));
      Check_Error (Later.Churchill_1977 (Real'Succ (0.0), 0.0));
   end Check_Extremes;
   procedure Run is
   begin
      Check_Extremes;
      --  Given each module's fixtures, replay both precisions with routes O, X and P.
      for M in Choice loop
         Replay (M, Ada.Characters.Handling.To_Lower (RFF.Method'Image (M)));
         --  Given invalid inputs, return Re first and preserve the Rust error text.
         for Bad of
           Numbers'
             [0.0,
              -1.0,
              Real (Number ("nan")),
              Real (Number ("inf")),
              Real (Number ("-inf"))]
         loop
            Check_Error (Evaluate (M, Bad, -1.0), "re");
         end loop;
         for Bad of
           Numbers'
             [-1.0,
              Real (Number ("nan")),
              Real (Number ("inf")),
              Real (Number ("-inf"))]
         loop
            Check_Error (Evaluate (M, 1.0E5, Bad), "ed");
         end loop;
      end loop;
      Check_Error (Early.Wood_1966 (1.0E5, 0.0));
      Check_Error (Early.Eck_1973 (15.0, 0.0));
      Check_Error (Later.Round_1980 (6.5, 0.0));
      Check_Error (Later.Chen_1979 (1.0, 0.0));
   end Run;
end Explicit_Tests;
