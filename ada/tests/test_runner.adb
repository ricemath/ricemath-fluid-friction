with Ada.Command_Line;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Ada.Directories;
with Ada.Text_IO;
with Fixture_Reader;
with Colebrook_Dispatch_Tests;
with Ricemath_Fluid_Friction;
with Ricemath_Fluid_Friction.Generic_Math;

procedure Test_Runner is
   use AUnit.Assertions;
   use type AUnit.Status;
   use type Fixture_Reader.Status_Kind;
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames Ricemath_Fluid_Friction.Errors;

   type Basics_Test is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Basics_Test) return AUnit.Message_String;
   overriding
   procedure Run_Test (T : in out Basics_Test);

   Name_Re  : aliased constant String := "re";
   Reason_A : aliased constant String := "must be finite and positive";
   Reason_B : aliased constant String := "log of zero";

   overriding
   function Name (T : Basics_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("version, error texts, constants");
   end Name;

   pragma
     Warnings
       (Off,
        "condition is always True",
        Reason => "The tests compare constants on purpose.");

   overriding
   procedure Run_Test (T : in out Basics_Test) is
      pragma Unreferenced (T);
      Invalid : constant Err.Error :=
        (Kind   => Err.Invalid_Input,
         Reason => Reason_A'Unrestricted_Access,
         Name   => Name_Re'Unrestricted_Access);
      None    : constant Err.Error :=
        (Kind => Err.No_Value, Reason => Reason_B'Unrestricted_Access);
   begin
      --  Cargo.toml version; the gate also compares it with alire.toml.
      Assert (RFF.Version = "0.1.1", "version");
      Assert
        (Err.Message (Invalid)
         = "invalid input re: must be finite and positive",
         "invalid input text");
      Assert (Err.Message (None) = "no value: log of zero", "no value text");
      Assert
        (RFF.Message ((Kind => RFF.Length_Mismatch, Expected => 3, Found => 5))
         = "length mismatch: expected 3, found 5",
         "batch text");
      Assert
        (RFF.Method_Count = RFF.Method'Pos (RFF.Method'Last) + 1,
         "method count");
      Assert
        (RFF.Float_Values.Laminar_Transition_Pipe = 2040.0, "constant Float");
      Assert
        (RFF.Long_Float_Values.Laminar_Transition_Pipe = 2040.0,
         "constant Long_Float");
   end Run_Test;

   type Fixture_Test is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Fixture_Test) return AUnit.Message_String;
   overriding
   procedure Run_Test (T : in out Fixture_Test);

   overriding
   function Name (T : Fixture_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("fixture reader");
   end Name;

   --  The row counts are those of the Go reader on the same files.
   procedure Check_Rows (File : String; Expected : Natural) is
      R : constant Fixture_Reader.Result :=
        Fixture_Reader.Read_Count ("tests/fixtures/" & File);
   begin
      Assert
        (R.Status = Fixture_Reader.Ok,
         File & ": " & Fixture_Reader.Message (R));
      Assert (R.Rows = Expected, File & ": row count");
   end Check_Rows;

   overriding
   procedure Run_Test (T : in out Fixture_Test) is
      pragma Unreferenced (T);
      Bad  : constant String := "target/ada/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
   begin
      Check_Rows ("friction.tsv", 4472);
      Check_Rows ("friction_f32.tsv", 4470);
      Check_Rows ("pressure.tsv", 129);
      Check_Rows ("pressure_f32.tsv", 129);
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Bad);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      declare
         R : constant Fixture_Reader.Result := Fixture_Reader.Read_Count (Bad);
      begin
         Ada.Directories.Delete_File (Bad);
         Assert (R.Status = Fixture_Reader.Bad_Row, "bad row status");
         Assert (R.Line = 4, "bad row line");
         Assert
           (Fixture_Reader.Message (R)
            = "line 4: row has a wrong number of fields, want 2",
            "bad row text");
      end;
      declare
         Seen : array (1 .. 4) of Boolean;
         V    : array (1 .. 4) of Long_Float;
      begin
         V (1) := Fixture_Reader.To_Real ("-", Seen (1));
         V (2) := Fixture_Reader.To_Real ("-inf", Seen (2));
         V (3) := Fixture_Reader.To_Real ("NaN", Seen (3));
         V (4) := Fixture_Reader.To_Real ("1.5e3", Seen (4));
         Assert (not Seen (1), "absent field");
         Assert
           (Seen (2) and then V (2) < 0.0 and then V (2) * 0.5 = V (2),
            "-inf");
         Assert (Seen (3) and then V (3) /= V (3), "nan");
         Assert (V (4) = 1500.0, "number");
      end;
   end Run_Test;

   package Math_32 is new RFF.Generic_Math (Float);
   package Math_64 is new RFF.Generic_Math (Long_Float);
   package Tests_32 is new
     Colebrook_Dispatch_Tests (Float, Math_32.Ln, Math_32.Exp, Math_32.Ln_1p);
   package Tests_64 is new
     Colebrook_Dispatch_Tests
       (Long_Float,
        Math_64.Ln,
        Math_64.Exp,
        Math_64.Ln_1p);

   type Port_Test is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Port_Test) return AUnit.Message_String;
   overriding
   procedure Run_Test (T : in out Port_Test);
   overriding
   function Name (T : Port_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Colebrook and dispatch, Float and Long_Float");
   end Name;
   overriding
   procedure Run_Test (T : in out Port_Test) is
      pragma Unreferenced (T);
   begin
      Tests_32.Run;
      Tests_64.Run;
   end Run_Test;
   Port : aliased Port_Test;

   Basics  : aliased Basics_Test;
   Fixture : aliased Fixture_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      AUnit.Test_Suites.Add_Test (Result, Basics'Access);
      AUnit.Test_Suites.Add_Test (Result, Fixture'Access);
      AUnit.Test_Suites.Add_Test (Result, Port'Access);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
