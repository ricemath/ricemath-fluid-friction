with AUnit.Assertions;
with Ada.Characters.Handling;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Generic_Limits;

package body Laminar_Limits_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames RFF.Errors;
   package V is new RFF.Generic_Values (Real);
   package Lam is new RFF.Generic_Laminar (V);
   package Lim is new RFF.Generic_Limits (V);
   package CB is new RFF.Generic_Colebrook (V);
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use type RFF.Method;
   use type Err.Error_Kind;
   subtype Choice is RFF.Method range RFF.Laminar .. RFF.Von_Karman;
   subtype Tested_Choice is Choice
   with Static_Predicate => Tested_Choice /= RFF.Colebrook;
   type Numbers is array (Positive range <>) of Real;
   function Evaluate (M : Choice; Re, Ed : Real) return V.Result is
   begin
      return
        (case M is
           when RFF.Laminar                      => Lam.Laminar (Re),
           when RFF.Clamond                      => Lim.Clamond (Re, Ed),
           when RFF.Blasius                      => Lim.Blasius (Re),
           when RFF.Prandtl_Von_Karman_Nikuradse =>
             Lim.Prandtl_Von_Karman_Nikuradse (Re),
           when RFF.Von_Karman                   => Lim.Von_Karman (Ed),
           when RFF.Colebrook                    => CB.Colebrook (Re, Ed));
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
      Assert
        (R.Error.Kind
         = (if Name = "" then Err.No_Value else Err.Invalid_Input),
         "error discriminant");
      if Name /= "" then
         Assert (R.Error.Name.all = Name, "error input name");
      end if;
      Assert
        (Err.Message (R.Error)
         = (if Name = ""
            then "no value: " & Err.No_Factor
            else
              "invalid input "
              & Name
              & ": "
              & (if Name = "re" then Err.Positive else Err.Non_Negative)),
         "error kind, input name and reason");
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
   procedure Replay (M : Tested_Choice; Label : String) is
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
                  Re : constant Real :=
                    (if F (Line, 2) = "-" then 1.0 else Real (N (Line, 2)));
                  Ed : constant Real :=
                    (if F (Line, 3) = "-" then 0.0 else Real (N (Line, 3)));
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
      Assert
        (Rows
         = (case M is
              when RFF.Laminar                      => 12,
              when RFF.Clamond                      => 190,
              when RFF.Blasius                      => 9,
              when RFF.Prandtl_Von_Karman_Nikuradse => 25,
              when RFF.Von_Karman                   => 11),
         Label & " fixture count");
      Assert
        (Missing = (if M = RFF.Von_Karman then 1 else 0),
         Label & " No_Value count");
   end Replay;
   procedure Edge_Cases is
      Re       : Real := 1.0E-3;
      R        : V.Result;
      Bad      : constant Numbers :=
        [0.0,
         -1.0,
         Real (Number ("nan")),
         Real (Number ("inf")),
         Real (Number ("-inf"))];
      Smallest : constant Real := Real'Succ (0.0);
      Limit_64 : constant Long_Float := 3.7;
   begin
      --  Given valid laminar inputs, the product with Re stays 64.
      while Re < 1.0E8 loop
         R := Lam.Laminar (Re);
         Assert
           (R.Success
            and then abs (R.Value * Re - 64.0)
                     <= 2.0 * Real'Model_Epsilon * 64.0,
            "laminar product identity");
         Re := Re * 1.37;
      end loop;
      Assert (Lam.Laminar (64.0).Value = 1.0, "laminar exact value");
      Assert (Lam.Laminar (128.0).Value = 0.5, "laminar half");
      --  Given invalid inputs, return the first input name and Rust text.
      for M in Tested_Choice loop
         for B of Bad loop
            if M = RFF.Von_Karman then
               if B /= 0.0 then
                  Check_Error (Evaluate (M, 1.0, B), "ed");
               end if;
            else
               Check_Error (Evaluate (M, B, -1.0), "re");
            end if;
         end loop;
      end loop;
      Check_Error (Lim.Clamond (1.0E5, -1.0), "ed");
      Check_Error (Lim.Clamond (1.0E5, Real (Number ("nan"))), "ed");
      Check_Error (Lim.Clamond (1.0E5, Real (Number ("inf"))), "ed");
      --  Given singular or overflowing formulas, return No_Value.
      Check_Error (Lam.Laminar (Smallest));
      Check_Error (Lim.Clamond (1.0, 0.0));
      Check_Error (Lim.Clamond (Real'Last, Real'Last));
      Check_Error (Lim.Prandtl_Von_Karman_Nikuradse (Smallest));
      Check_Error (Lim.Von_Karman (0.0));
      Check_Error (Lim.Von_Karman (Real (Limit_64)));
   end Edge_Cases;

   procedure Run is
   begin
      --  Given the fixture rows, replay both precisions with routes O, X, P.
      for M in Tested_Choice loop
         Replay (M, Ada.Characters.Handling.To_Lower (RFF.Method'Image (M)));
      end loop;
      Edge_Cases;
   end Run;
end Laminar_Limits_Tests;
