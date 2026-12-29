with Ada.Command_Line;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with AUnit.Test_Results;
with Ada.Directories;
with Ada.Text_IO;
with Fixture_Reader;
with Colebrook_Dispatch_Tests;
with Explicit_Tests;
with Docs_Tests;
with Laminar_Limits_Tests;
with Pressure_Tests;
with Duct_Laminar_Tests;
with Uncertain_Tests;
with Ricemath_Fluid_Friction;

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
      Assert (RFF.Version = "0.1.2", "version");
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
      return AUnit.Format ("fixture reader and checked Ada user page");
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

   package Tests_32 is new Colebrook_Dispatch_Tests (Float);
   package Tests_64 is new Colebrook_Dispatch_Tests (Long_Float);
   package Explicit_32 is new Explicit_Tests (Float);
   package Explicit_64 is new Explicit_Tests (Long_Float);

   package Limits_32 is new Laminar_Limits_Tests (Float);
   package Limits_64 is new Laminar_Limits_Tests (Long_Float);

   package Pressure_32 is new Pressure_Tests (Float);
   package Pressure_64 is new Pressure_Tests (Long_Float);

   package Duct_32 is new Duct_Laminar_Tests (Float);
   package Duct_64 is new Duct_Laminar_Tests (Long_Float);

   package Unc_32 is new Uncertain_Tests (Float);
   package Unc_64 is new Uncertain_Tests (Long_Float);

   overriding
   procedure Run_Test (T : in out Fixture_Test) is
      pragma Unreferenced (T);
      Bad  : constant String := "target/ada/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
   begin
      Docs_Tests.Run;
      Tests_32.Run;
      Tests_64.Run;
      Explicit_32.Run;
      Explicit_64.Run;
      Limits_32.Run;
      Limits_64.Run;
      Pressure_32.Run;
      Pressure_64.Run;
      Duct_32.Run;
      Duct_64.Run;
      Unc_32.Run;
      Unc_64.Run;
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

   Basics  : aliased Basics_Test;
   Fixture : aliased Fixture_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      AUnit.Test_Suites.Add_Test (Result, Basics'Access);
      AUnit.Test_Suites.Add_Test (Result, Fixture'Access);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner_With_Results (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Results  : AUnit.Test_Results.Result;
begin
   Run (Reporter, Results);
   Ada.Text_IO.Put_Line
     ("Ada tests run: "
      & Natural'Image (Natural (AUnit.Test_Results.Test_Count (Results))));
   if not AUnit.Test_Results.Successful (Results) then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
