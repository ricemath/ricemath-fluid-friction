with Ada.Text_IO;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Generic_Limits;
with Ricemath_Fluid_Friction.Generic_Pressure;

procedure Pipe_Example
with SPARK_Mode => Off  --  The example formats float results as text.
is
   package RFF renames Ricemath_Fluid_Friction;
   package V renames RFF.Long_Float_Values;
   package Lam is new RFF.Generic_Laminar (V);
   package C is new RFF.Generic_Colebrook (V);
   package Lim is new RFF.Generic_Limits (V);
   package Pressure is new RFF.Generic_Pressure (V, Lim.Clamond);
   procedure Show (Label : String; R : V.Result) is
   begin
      Ada.Text_IO.Put_Line
        (Label
         & (if R.Success
            then Long_Float'Image (R.Value)
            else RFF.Errors.Message (R.Error)));
   end Show;
begin
   Show ("Laminar: ", Lam.Laminar (1000.0));
   Show ("Colebrook: ", C.Colebrook (1.0E5, 1.0E-4));
   Show ("Darcy factor: ", Lim.Clamond (1.0E5, 1.0E-4));
   Show
     ("Pressure drop (Pa): ",
      Pressure.Darcy_Weisbach (0.02, 10.0, 0.05, 1000.0, 1.0));
   Show ("", C.Colebrook (-1.0, 1.0E-4));
end Pipe_Example;
