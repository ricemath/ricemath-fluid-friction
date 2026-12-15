with Ada.Command_Line;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Fluid_Friction;

procedure Test_Runner is
   use AUnit.Assertions;
   use type AUnit.Status;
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

   Basics : aliased Basics_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      AUnit.Test_Suites.Add_Test (Result, Basics'Access);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
