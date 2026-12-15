with AUnit.Assertions;
with Ada.Characters.Handling;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Explicit_1947_1973;
with Ricemath_Fluid_Friction.Generic_Explicit_1976_1980;
with Ricemath_Fluid_Friction.Generic_Explicit_1980_1983;
with Ricemath_Fluid_Friction.Generic_Explicit_1984_2002;
with Ricemath_Fluid_Friction.Generic_Explicit_2006_2009;
with Ricemath_Fluid_Friction.Generic_Explicit_2010_2011;

package body Explicit_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames RFF.Errors;
   package V is new RFF.Generic_Values (Real);
   package Early is new RFF.Generic_Explicit_1947_1973 (V);
   package Later is new RFF.Generic_Explicit_1976_1980 (V);
   package Eighties is new RFF.Generic_Explicit_1980_1983 (V);
   package Recent is new RFF.Generic_Explicit_1984_2002 (V);
   package Modern is new RFF.Generic_Explicit_2006_2009 (V);
   package Latest is new RFF.Generic_Explicit_2010_2011 (V);
   package CB is new RFF.Generic_Colebrook (V);
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   subtype Choice is RFF.Method range RFF.Moody .. RFF.Fang_2011;
   use type RFF.Method;
   use type Err.Error_Kind;
   type Numbers is array (Positive range <>) of Real;
   type Correlation is access function (Re, Ed : Real) return V.Result;
   Functions : constant array (Choice) of Correlation :=
     [Early.Moody'Access,
      Early.Alshul_1952'Access,
      Early.Wood_1966'Access,
      Early.Churchill_1973'Access,
      Early.Eck_1973'Access,
      Later.Jain_1976'Access,
      Later.Swamee_Jain_1976'Access,
      Later.Churchill_1977'Access,
      Later.Chen_1979'Access,
      Later.Round_1980'Access,
      Eighties.Shacham_1980'Access,
      Eighties.Barr_1981'Access,
      Eighties.Zigrang_Sylvester_1'Access,
      Eighties.Zigrang_Sylvester_2'Access,
      Eighties.Haaland'Access,
      Recent.Serghides_1'Access,
      Recent.Serghides_2'Access,
      Recent.Tsal_1989'Access,
      Recent.Manadilli_1997'Access,
      Recent.Romeo_2002'Access,
      Modern.Sonnad_Goudar_2006'Access,
      Modern.Rao_Kumar_2007'Access,
      Modern.Buzzelli_2008'Access,
      Modern.Avci_Karagoz_2009'Access,
      Latest.Papaevangelo_2010'Access,
      Latest.Brkic_2011_1'Access,
      Latest.Brkic_2011_2'Access,
      Latest.Fang_2011'Access];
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
                  R  : constant V.Result := Functions (M) (Re, Ed);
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
        (Missing = (if M in RFF.Wood_1966 | RFF.Rao_Kumar_2007 then 14 else 0),
         Label & " No_Value count");
   end Replay;
   procedure Check_Limits is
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
   end Check_Limits;

   procedure Replay_All is
   begin
      --  Given each module's fixtures, when replayed in both precisions,
      --  then all rows pass routes O, X and P.
      for M in Choice loop
         Replay
           (M,
            (case M is
               when RFF.Brkic_2011_One => "brkic_2011_1",
               when RFF.Brkic_2011_Two => "brkic_2011_2",
               when others             =>
                 Ada.Characters.Handling.To_Lower (RFF.Method'Image (M))));
         --  Given invalid inputs, when evaluated, then Re fails first
         --  and the result preserves the Rust error kind, name and text.
         for Bad of
           Numbers'
             [0.0,
              -1.0,
              Real (Number ("nan")),
              Real (Number ("inf")),
              Real (Number ("-inf"))]
         loop
            Check_Error (Functions (M) (Bad, -1.0), "re");
         end loop;
         for Bad of
           Numbers'
             [-1.0,
              Real (Number ("nan")),
              Real (Number ("inf")),
              Real (Number ("-inf"))]
         loop
            Check_Error (Functions (M) (1.0E5, Bad), "ed");
         end loop;
      end loop;
   end Replay_All;

   procedure Check_Domains is
   begin
      --  Given tiny positive Re, overflow must be returned as No_Value.
      for M in RFF.Shacham_1980 .. RFF.Romeo_2002 loop
         Check_Error (Functions (M) (Real'Succ (0.0), 0.0));
      end loop;
      --  Given valid inputs outside a logarithm's domain, return No_Value.
      Check_Error (Eighties.Shacham_1980 (1.0, 0.0));
      Check_Error (Eighties.Barr_1981 (1.0, 0.0));
      Check_Error (Eighties.Zigrang_Sylvester_1 (1.0, 0.0));
      Check_Error (Eighties.Zigrang_Sylvester_2 (1.0, 0.0));
      Check_Error (Recent.Serghides_1 (1.0, 0.0));
      Check_Error (Recent.Serghides_2 (1.0, 0.0));
      Check_Error (Recent.Manadilli_1997 (1.0, 0.0));
      Check_Error (Recent.Romeo_2002 (1.0, 0.0));
      --  Given a zero logarithm or correction denominator, when evaluated,
      --  then division by zero gives No_Value instead of an exception.
      Check_Error (Eighties.Barr_1981 (7.0, 3.7));
      Check_Error (Eighties.Haaland (6.9, 0.0));
      Check_Error (Recent.Serghides_1 (Real'Last, 3.7));
      Check_Error (Early.Wood_1966 (1.0E5, 0.0));
      Check_Error (Early.Eck_1973 (15.0, 0.0));
      Check_Error (Later.Round_1980 (6.5, 0.0));
      Check_Error (Later.Chen_1979 (1.0, 0.0));
   end Check_Domains;

   procedure Check_Tsal_Branches is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function C (C64 : Long_Float) return Real
      is (Real (C64));
      A, Expected : Real;
      R           : V.Result;
   begin
      --  Given smooth flow on either side of the Tsal threshold, when
      --  evaluated, then the selected branch gives the expected factor.
      for Re of Numbers'[4.0E3, 1.0E8] loop
         A := C (0.11) * Math."**" (C (68.0) / Re, C (0.25));
         Assert ((A >= C (0.018)) = (Re = 4.0E3), "Tsal branch setup");
         Expected := (if Re = 4.0E3 then A else C (0.0028) + C (0.85) * A);
         R := Recent.Tsal_1989 (Re, 0.0);
         Assert (R.Success, "Tsal branch result");
         Assert
           (abs (R.Value - Expected) <= 4.0 * Real'Model_Epsilon * Expected,
            "Tsal branch value");
      end loop;
   end Check_Tsal_Branches;

   procedure Check_Modern_Domains is
   begin
      --  Given smooth pipe or invalid formula domains, when evaluated,
      --  then valid inputs with no positive finite factor give No_Value.
      Check_Error (Modern.Rao_Kumar_2007 (1.0E5, 0.0));
      Check_Error (Modern.Sonnad_Goudar_2006 (1.0, 0.0));
      Check_Error (Modern.Buzzelli_2008 (1.0, 0.0));
      Check_Error (Modern.Avci_Karagoz_2009 (0.5, 0.0));
      Check_Error (Modern.Avci_Karagoz_2009 (1.0, 0.0));
      Check_Error (Latest.Papaevangelo_2010 (0.5, 1.0E-4));
      Check_Error (Latest.Fang_2011 (1.0, 0.0));
      --  Given the smallest positive Re, when evaluated, then arithmetic
      --  domain failures return errors without exposing Ada exceptions.
      for M in RFF.Sonnad_Goudar_2006 .. RFF.Fang_2011 loop
         Check_Error (Functions (M) (Real'Succ (0.0), 0.0));
      end loop;
   end Check_Modern_Domains;

   procedure Run is
   begin
      Check_Modern_Domains;
      Check_Tsal_Branches;
      Check_Limits;
      Replay_All;
      Check_Domains;
   end Run;
end Explicit_Tests;
