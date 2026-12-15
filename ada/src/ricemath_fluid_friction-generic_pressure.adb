package body Ricemath_Fluid_Friction.Generic_Pressure is
   subtype Real is Values.Number;
   use type Real;
   type Numbers is array (Positive range <>) of Real;
   type Names is array (Positive range <>) of Errors.Text;
   Fd_Name        : aliased constant String := "fd";
   L_Name         : aliased constant String := "l";
   D_Name         : aliased constant String := "d";
   Rho_Name       : aliased constant String := "rho";
   V_Name         : aliased constant String := "v";
   M_Name         : aliased constant String := "m";
   Mu_Name        : aliased constant String := "mu";
   Roughness_Name : aliased constant String := "roughness";
   Darcy_Names    : constant Names :=
     [Fd_Name'Access,
      L_Name'Access,
      D_Name'Access,
      Rho_Name'Access,
      V_Name'Access];
   Phase_Names    : constant Names :=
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
end Ricemath_Fluid_Friction.Generic_Pressure;
