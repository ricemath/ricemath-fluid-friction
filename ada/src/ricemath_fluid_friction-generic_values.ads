--  Public constants for one float type. Later rows add the functions here.
generic
   type Real is digits <>;
package Ricemath_Fluid_Friction.Generic_Values
  with SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   Laminar_Transition_Pipe : constant Real :=
     Real (Ricemath_Fluid_Friction.Laminar_Transition_Pipe);
end Ricemath_Fluid_Friction.Generic_Values;
