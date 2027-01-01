with Ricemath_Fluid_Friction.Pressure_Inputs;

package body Ricemath_Fluid_Friction.Generic_Pressure is
   subtype Real is Values.Number;
   use type Real;
   type Numbers is array (Positive range <>) of Real;
   type Names is array (Positive range <>) of Errors.Text;
   use Pressure_Inputs;
   Darcy_Names : constant Names :=
     [Fd_Name'Access,
      L_Name'Access,
      D_Name'Access,
      Rho_Name'Access,
      V_Name'Access];
   Phase_Names : constant Names :=
     [M_Name'Access,
      Rho_Name'Access,
      Mu_Name'Access,
      D_Name'Access,
      Roughness_Name'Access,
      L_Name'Access];
   function Check (A : Numbers; Labels : Names) return Values.Result is
   begin
      for I in A'Range loop
         if not Values.Is_Finite (A (I))
           or else (if I = 5 then A (I) < 0.0 else A (I) <= 0.0)
         then
            return
              Values.Invalid
                (Labels (I),
                 (if I = 5
                  then Errors.Non_Negative'Access
                  else Errors.Positive'Access));
         end if;
      end loop;
      return (Success => True, Value => 0.0);
   end Check;

   function Darcy_Weisbach (Fd, L, D, Rho, V : Real) return Values.Result is
      Valid  : constant Values.Result :=
        Check ([Fd, L, D, Rho, V], Darcy_Names);
      Two_64 : constant Long_Float := 2.0;
   begin
      if not Valid.Success then
         return Valid;
      end if;
      return Values.Checked_Value (Fd * L / D * Rho * V * V / Real (Two_64));
   exception
      when Constraint_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Darcy_Weisbach;

   function One_Phase_Dp
     (M, Rho, Mu, D, Roughness, L : Real) return Values.Result
   is
      Valid   : constant Values.Result :=
        Check ([M, Rho, Mu, D, Roughness, L], Phase_Names);
      Pi_64   : constant Long_Float := 3.141_592_653_589_793;
      Four_64 : constant Long_Float := 4.0;
      V, Re   : Real;
      Fd      : Values.Result;
   begin
      if not Valid.Success then
         return Valid;
      end if;
      V := M / (Real (Pi_64) / Real (Four_64) * D * D * Rho);
      Re := Rho * V * D / Mu;
      Fd := Friction_Factor (Re, Roughness / D);
      if not Fd.Success then
         return Fd;
      end if;
      return Darcy_Weisbach (Fd.Value, L, D, Rho, V);
   exception
      when Constraint_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end One_Phase_Dp;
   function Pipe_Pressure_Drop
     (Volume_Flow, Density, Viscosity, Diameter, Roughness, Length, Gravity :
        Real) return Pipe_Result
   is
      Valid  : constant Values.Result :=
        Check
          ([Volume_Flow,
            Density,
            Viscosity,
            Diameter,
            Roughness,
            Length,
            Gravity],
           [Volume_Flow_Name'Access,
            Density_Name'Access,
            Viscosity_Name'Access,
            Diameter_Name'Access,
            Roughness_Name'Access,
            Length_Name'Access,
            Gravity_Name'Access]);
      Pi_64  : constant Long_Float := 3.141_592_653_589_793;
      R      : Pipe_Output;
      Fd, Dp : Values.Result;
   begin
      if not Valid.Success then
         return (Success => False, Error => Valid.Error);
      end if;
      R.Velocity := Volume_Flow / (Real (Pi_64) / 4.0 * Diameter * Diameter);
      R.Reynolds := Density * R.Velocity * Diameter / Viscosity;
      R.Relative_Roughness := Roughness / Diameter;
      Fd := Friction_Factor (R.Reynolds, R.Relative_Roughness);
      if not Fd.Success then
         return (Success => False, Error => Fd.Error);
      end if;
      R.Friction_Factor := Fd.Value;
      Dp := Darcy_Weisbach (Fd.Value, Length, Diameter, Density, R.Velocity);
      if not Dp.Success then
         return (Success => False, Error => Dp.Error);
      end if;
      R.Pressure_Drop := Dp.Value;
      R.Head_Loss := Dp.Value / (Density * Gravity);
      R.Pressure_Gradient := Dp.Value / Length;
      R.Pumping_Power := Dp.Value * Volume_Flow;
      R.Regime :=
        (if R.Reynolds < Values.Laminar_Transition_Pipe
         then Laminar
         else Turbulent);
      if not Values.Checked_Value (R.Head_Loss).Success
        or else not Values.Checked_Value (R.Pressure_Gradient).Success
        or else not Values.Checked_Value (R.Pumping_Power).Success
      then
         return
           (Success => False,
            Error   => Values.No_Value (Errors.No_Factor'Access).Error);
      end if;
      return (Success => True, Value => R);
   exception
      when Constraint_Error =>
         return
           (Success => False,
            Error   => Values.No_Value (Errors.No_Factor'Access).Error);
   end Pipe_Pressure_Drop;
end Ricemath_Fluid_Friction.Generic_Pressure;
