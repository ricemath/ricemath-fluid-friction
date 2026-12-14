with AUnit.Assertions;
with Ricemath_Fluid_Friction;
with Ricemath_Fluid_Friction.Errors;
with Ricemath_Fluid_Friction.Float_Values;
with Ricemath_Fluid_Friction.Long_Float_Values;

package body Test_Basics is
   use AUnit.Assertions;
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames Ricemath_Fluid_Friction.Errors;

   Name_Re   : aliased constant String := "re";
   Reason_A  : aliased constant String := "must be finite and positive";
   Reason_B  : aliased constant String := "log of zero";

   overriding function Name (T : Basics_Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("version, error texts, constants");
   end Name;

   pragma Warnings (Off, "condition is always True",
                    Reason => "The tests compare constants on purpose.");

   overriding procedure Run_Test (T : in out Basics_Test) is
      pragma Unreferenced (T);
      Invalid : constant Err.Error :=
        (Kind => Err.Invalid_Input, Reason => Reason_A'Access,
         Name => Name_Re'Access);
      None    : constant Err.Error :=
        (Kind => Err.No_Value, Reason => Reason_B'Access);
   begin
      --  Cargo.toml version; the gate also compares it with alire.toml.
      Assert (RFF.Version = "0.1.1", "version");
      Assert (Err.Message (Invalid)
              = "invalid input re: must be finite and positive",
              "invalid input text");
      Assert (Err.Message (None) = "no value: log of zero", "no value text");
      Assert (RFF.Message ((Kind => RFF.Length_Mismatch,
                            Expected => 3, Found => 5))
              = "length mismatch: expected 3, found 5", "batch text");
      Assert (RFF.Method_Count = RFF.Method'Pos (RFF.Method'Last) + 1,
              "method count");
      Assert (RFF.Float_Values.Laminar_Transition_Pipe = 2040.0,
              "constant Float");
      Assert (RFF.Long_Float_Values.Laminar_Transition_Pipe = 2040.0,
              "constant Long_Float");
   end Run_Test;
end Test_Basics;
