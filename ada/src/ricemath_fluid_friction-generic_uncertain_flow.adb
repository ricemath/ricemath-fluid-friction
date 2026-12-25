with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Fluid_Friction.Generic_Dispatch;
with Ricemath_Fluid_Friction.Generic_Duct_Laminar;
with Ricemath_Fluid_Friction.Generic_Pressure;
with Ricemath_Fluid_Friction.Uncertain_Texts;

package body Ricemath_Fluid_Friction.Generic_Uncertain_Flow is
   use type Number;
   use type Errors.Text;
   use type U.Note_Kind;
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Number);
   package Dispatch is new Generic_Dispatch (Values, Evaluate);
   package Duct is new Generic_Duct_Laminar (Values);
   package Pressure is new Generic_Pressure (Values, Dispatch.Friction_Factor);

   type Bool_List is array (Positive range <>) of Boolean;
   type Name_List is array (Positive range <>) of Errors.Text;

   Seam_Re : constant Number := Values.Laminar_Transition_Pipe;
   --  Where the dispatcher changes from 64/Re to the turbulent method.

   function Sd_Error return Errors.Error
   is (Kind   => Errors.Invalid_Input,
       Name   => Uncertain_Texts.Std_Dev_Name'Access,
       Reason => Uncertain_Texts.Std_Dev_Text'Access);

   function Corr_Error return Errors.Error
   is (Kind   => Errors.Invalid_Input,
       Name   => Uncertain_Texts.Correlation_Name'Access,
       Reason => Uncertain_Texts.Correlation_Text'Access);

   function Bad_Sd (S : Number) return Boolean
   is (not Values.Is_Finite (S) or else S < 0.0);

   function Rho_Ok (R : Number) return Boolean
   is (Values.Is_Finite (R) and then abs R <= 1.0);

   function Corr_Ok (C : Matrix; N : Positive) return Boolean is
   begin
      if C'Length (1) = 0 and then C'Length (2) = 0 then
         return True;
      elsif C'Length (1) /= N or else C'Length (2) /= N then
         return False;
      end if;
      for I in 1 .. N loop
         for J in 1 .. N loop
            declare
               A : constant Number :=
                 C (C'First (1) + I - 1, C'First (2) + J - 1);
               B : constant Number :=
                 C (C'First (1) + J - 1, C'First (2) + I - 1);
            begin
               if not Values.Is_Finite (A)
                 or else abs A > 1.0
                 or else A /= B
                 or else (I = J and then A /= 1.0)
               then
                  return False;
               end if;
            end;
         end loop;
      end loop;
      return True;
   end Corr_Ok;

   function Rij (C : Matrix; I, J : Positive) return Number
   is (if C'Length (1) = 0
       then (if I = J then 1.0 else 0.0)
       else C (C'First (1) + I - 1, C'First (2) + J - 1));

   --  Standard deviation sqrt (g S R S g) with the full gradient.
   function Std_Of (G, S : U.Gradient; C : Matrix) return Number is
      Var : Number := 0.0;
   begin
      for I in G'Range loop
         for J in G'Range loop
            Var := Var + G (I) * S (I) * Rij (C, I, J) * G (J) * S (J);
         end loop;
      end loop;
      return (if Var > 0.0 then Fn.Sqrt (Var) else 0.0);
   end Std_Of;

   --  First input within 2 deviations of its lower limit 0.
   function Range_Hit
     (X, S : U.Gradient; Open : Bool_List; Names : Name_List)
      return Errors.Text is
   begin
      for I in X'Range loop
         if S (I) > 0.0
           and then (if Open (I)
                     then X (I) - 2.0 * S (I) <= 0.0
                     else X (I) - 2.0 * S (I) < 0.0)
         then
            return Names (I);
         end if;
      end loop;
      return null;
   end Range_Hit;

   function Note_Of (Hit : Errors.Text) return U.Note
   is (if Hit = null
       then (Kind => U.No_Note, Input => null)
       else (Kind => U.Near_Limit, Input => Hit));

   Unavailable_Note : constant U.Note :=
     (Kind => U.Unavailable, Input => null);

   --  Derivative by Richardson extrapolation of central differences. Lo is
   --  the lowest value the step may reach; a one-sided formula is used at it.
   procedure Slope
     (F  : not null access function (T : Number) return Values.Result;
      X  : Number;
      Lo : Number;
      D  : out Number;
      Ok : out Boolean)
   is
      Bad : Boolean := False;

      function G (T : Number) return Number is
         R : constant Values.Result := F (T);
      begin
         if R.Success then
            return R.Value;
         end if;
         Bad := True;
         return 0.0;
      end G;

      function Central (H : Number) return Number
      is ((G (X + H) - G (X - H)) / (2.0 * H));
   begin
      if X - Lo > 1.0E-6 * abs X and then X > 0.0 then
         declare
            H : constant Number := Number'Min (1.0E-2 * X, 0.5 * (X - Lo));
         begin
            D := (4.0 * Central (H / 2.0) - Central (H)) / 3.0;
         end;
      else
         declare
            H : constant Number :=
              (if Number'Digits > 8 then 1.0E-7 else 1.0E-4);

            function Forward (S : Number) return Number
            is ((-3.0 * G (X) + 4.0 * G (X + S) - G (X + 2.0 * S))
                / (2.0 * S));
         begin
            D := (4.0 * Forward (H / 2.0) - Forward (H)) / 3.0;
         end;
      end if;
      Ok := not Bad and then Values.Is_Finite (D);
   end Slope;

   --  Two inputs with closed-form slopes and a scalar correlation.
   function Two
     (Plain      : Values.Result;
      A, B       : U.Measured;
      Rho        : Number;
      Ga, Gb     : Number;
      Names      : Name_List;
      Open       : Bool_List;
      Seam_Close : Boolean;
      Seam_Name  : Errors.Text;
      Seam_Sd    : Number) return U.Outcome_2
   is
      S   : constant U.Gradient := [A.Std_Dev, B.Std_Dev];
      Var : constant Number :=
        (Ga * A.Std_Dev)
        **2
        + (Gb * B.Std_Dev)**2
        + 2.0 * Rho * Ga * Gb * A.Std_Dev * B.Std_Dev;
      Hit : Errors.Text := Range_Hit ([A.Value, B.Value], S, Open, Names);
   begin
      if Seam_Close and then Seam_Sd > 0.0 then
         Hit := Seam_Name;
      end if;
      return
        (Success => True,
         Value   => Plain.Value,
         Std_Dev => (if Var > 0.0 then Fn.Sqrt (Var) else 0.0),
         Grad    => [Ga, Gb],
         Output  => Note_Of (Hit));
   end Two;

   function Early_2
     (A, B      : U.Measured;
      Rho       : Number;
      Plain     : Values.Result;
      Out_Error : out Boolean) return U.Outcome_2 is
   begin
      Out_Error := True;
      if Bad_Sd (A.Std_Dev) or else Bad_Sd (B.Std_Dev) then
         return (Success => False, Error => Sd_Error);
      elsif not Rho_Ok (Rho) then
         return (Success => False, Error => Corr_Error);
      elsif not Plain.Success then
         return (Success => False, Error => Plain.Error);
      end if;
      Out_Error := False;
      return (Success => False, Error => Sd_Error);  --  unused
   end Early_2;

   function Rectangular_Hydraulic_Diameter
     (Width, Height : U.Measured; Rho : Number := 0.0) return U.Outcome_2
   is
      Plain  : constant Values.Result :=
        Duct.Rectangular_Hydraulic_Diameter (Width.Value, Height.Value);
      Failed : Boolean;
      Early  : constant U.Outcome_2 :=
        Early_2 (Width, Height, Rho, Plain, Failed);
      W      : constant Number := Width.Value;
      H      : constant Number := Height.Value;
      Sum    : Number;
      Diff   : Number;
   begin
      if Failed then
         return Early;
      end if;
      Sum := W + H;
      Diff :=
        Width.Std_Dev
        **2
        + Height.Std_Dev**2
        - 2.0 * Rho * Width.Std_Dev * Height.Std_Dev;
      return
        Two
          (Plain,
           Width,
           Height,
           Rho,
           2.0 * H * H / (Sum * Sum),
           2.0 * W * W / (Sum * Sum),
           [Uncertain_Texts.Width_Name'Access,
            Uncertain_Texts.Height_Name'Access],
           [True, True],
           abs (W - H) <= 2.0 * (if Diff > 0.0 then Fn.Sqrt (Diff) else 0.0),
           Uncertain_Texts.Width_Name'Access,
           (if Diff > 0.0 then Fn.Sqrt (Diff) else 0.0));
   exception
      when Constraint_Error =>
         return
           (Success => False,
            Error   => Values.No_Value (Errors.No_Factor'Access).Error);
   end Rectangular_Hydraulic_Diameter;

   function Annular_Hydraulic_Diameter
     (Inner_Radius, Outer_Radius : U.Measured; Rho : Number := 0.0)
      return U.Outcome_2
   is
      Plain  : constant Values.Result :=
        Duct.Annular_Hydraulic_Diameter
          (Inner_Radius.Value, Outer_Radius.Value);
      Failed : Boolean;
      Early  : constant U.Outcome_2 :=
        Early_2 (Inner_Radius, Outer_Radius, Rho, Plain, Failed);
      Diff   : Number;
      Sd     : Number;
      Result : U.Outcome_2 (True);
   begin
      if Failed then
         return Early;
      end if;
      Diff :=
        Inner_Radius.Std_Dev
        **2
        + Outer_Radius.Std_Dev**2
        - 2.0 * Rho * Inner_Radius.Std_Dev * Outer_Radius.Std_Dev;
      Sd := (if Diff > 0.0 then Fn.Sqrt (Diff) else 0.0);
      Result :=
        Two
          (Plain,
           Inner_Radius,
           Outer_Radius,
           Rho,
           -2.0,
           2.0,
           [Uncertain_Texts.Inner_Name'Access,
            Uncertain_Texts.Outer_Name'Access],
           [False, True],
           False,
           null,
           0.0);
      if Result.Output.Kind = U.No_Note
        and then Sd > 0.0
        and then Outer_Radius.Value - Inner_Radius.Value - 2.0 * Sd <= 0.0
      then
         Result.Output :=
           (Kind => U.Near_Limit, Input => Uncertain_Texts.Inner_Name'Access);
      end if;
      return Result;
   end Annular_Hydraulic_Diameter;

   --  One input in [0, 1] or [0, 1). Slope is by Richardson extrapolation;
   --  a backward formula is used when a central step would pass 1.
   function Ratio_Product
     (Plain     : not null access function (T : Number) return Values.Result;
      X         : U.Measured;
      Name      : Errors.Text;
      High_Open : Boolean;
      Seam      : Boolean) return U.Outcome
   is
      P   : constant Values.Result := Plain (X.Value);
      D   : Number := 0.0;
      Ok  : Boolean := True;
      Hit : Boolean := False;
      Sd2 : constant Number := 2.0 * X.Std_Dev;
   begin
      if Bad_Sd (X.Std_Dev) then
         return (Success => False, Error => Sd_Error);
      elsif not P.Success then
         return (Success => False, Error => P.Error);
      end if;
      if X.Value * 1.01 >= 1.0 then
         declare
            Bad : Boolean := False;
            function G (T : Number) return Number is
               R : constant Values.Result := Plain (T);
            begin
               if R.Success then
                  return R.Value;
               end if;
               Bad := True;
               return 0.0;
            end G;
            function Back (H : Number) return Number
            is ((3.0
                 * G (X.Value)
                 - 4.0 * G (X.Value - H)
                 + G (X.Value - 2.0 * H))
                / (2.0 * H));
            H   : constant Number := 1.0E-2 * X.Value;
         begin
            D := (4.0 * Back (H / 2.0) - Back (H)) / 3.0;
            Ok := not Bad and then Values.Is_Finite (D);
         end;
      else
         Slope (Plain, X.Value, 0.0, D, Ok);
      end if;
      if not Ok then
         return
           (Success => False,
            Error   => Values.No_Value (Errors.No_Factor'Access).Error);
      end if;
      if X.Std_Dev > 0.0 then
         Hit :=
           X.Value - Sd2 <= 0.0
           or else (if High_Open
                    then X.Value + Sd2 >= 1.0
                    else X.Value + Sd2 > 1.0)
           or else (Seam
                    and then abs (X.Value - 1.0 / 3.0)
                             * (2.0 / ((1.0 + X.Value) * (1.0 + X.Value)))
                             <= Sd2);
      end if;
      return
        (Success => True,
         Value   => P.Value,
         Std_Dev => abs D * X.Std_Dev,
         Grad    => [1 => D],
         Output  => Note_Of (if Hit then Name else null));
   end Ratio_Product;

   function Rectangular_Laminar_Product
     (Aspect_Ratio : U.Measured) return U.Outcome is
   begin
      return
        Ratio_Product
          (Duct.Rectangular_Laminar_Product'Access,
           Aspect_Ratio,
           Uncertain_Texts.Aspect_Ratio_Name'Access,
           False,
           False);
   end Rectangular_Laminar_Product;

   function Annular_Laminar_Product
     (Radius_Ratio : U.Measured) return U.Outcome is
   begin
      return
        Ratio_Product
          (Duct.Annular_Laminar_Product'Access,
           Radius_Ratio,
           Uncertain_Texts.Radius_Ratio_Name'Access,
           True,
           True);
   end Annular_Laminar_Product;

   function Darcy_Weisbach
     (Fd, L, D, Rho, V : U.Measured; Corr : Matrix := Independent)
      return Outcome_5
   is
      Plain : constant Values.Result :=
        Pressure.Darcy_Weisbach
          (Fd.Value, L.Value, D.Value, Rho.Value, V.Value);
      X     : constant U.Gradient :=
        [Fd.Value, L.Value, D.Value, Rho.Value, V.Value];
      S     : constant U.Gradient :=
        [Fd.Std_Dev, L.Std_Dev, D.Std_Dev, Rho.Std_Dev, V.Std_Dev];
      G     : U.Gradient (1 .. 5);
   begin
      for T of S loop
         if Bad_Sd (T) then
            return (Success => False, Error => Sd_Error);
         end if;
      end loop;
      if not Corr_Ok (Corr, 5) then
         return (Success => False, Error => Corr_Error);
      elsif not Plain.Success then
         return (Success => False, Error => Plain.Error);
      end if;
      G :=
        [Plain.Value / Fd.Value,
         Plain.Value / L.Value,
         -Plain.Value / D.Value,
         Plain.Value / Rho.Value,
         2.0 * Plain.Value / V.Value];
      return
        (Success => True,
         Value   => Plain.Value,
         Std_Dev => Std_Of (G, S, Corr),
         Grad    => G,
         Output  =>
           Note_Of
             (Range_Hit
                (X,
                 S,
                 [True, True, True, True, False],
                 [Uncertain_Texts.Fd_Name'Access,
                  Uncertain_Texts.L_Name'Access,
                  Uncertain_Texts.D_Name'Access,
                  Uncertain_Texts.Rho_Name'Access,
                  Uncertain_Texts.V_Name'Access])));
   end Darcy_Weisbach;

   function Unavailable_6 (Value : Number) return Outcome_6
   is (Success => True,
       Value   => Value,
       Std_Dev => 0.0,
       Grad    => [others => 0.0],
       Output  => Unavailable_Note);

   function One_Phase_Dp
     (M, Rho, Mu, D, Roughness, L : U.Measured; Corr : Matrix := Independent)
      return Outcome_6
   is
      Plain : constant Values.Result :=
        Pressure.One_Phase_Dp
          (M.Value, Rho.Value, Mu.Value, D.Value, Roughness.Value, L.Value);
      X     : constant U.Gradient :=
        [M.Value, Rho.Value, Mu.Value, D.Value, Roughness.Value, L.Value];
      S     : constant U.Gradient :=
        [M.Std_Dev,
         Rho.Std_Dev,
         Mu.Std_Dev,
         D.Std_Dev,
         Roughness.Std_Dev,
         L.Std_Dev];
      Names : constant Name_List :=
        [Uncertain_Texts.M_Name'Access,
         Uncertain_Texts.Rho_Name'Access,
         Uncertain_Texts.Mu_Name'Access,
         Uncertain_Texts.D_Name'Access,
         Uncertain_Texts.Roughness_Name'Access,
         Uncertain_Texts.L_Name'Access];
      Open  : constant Bool_List := [True, True, True, True, False, True];
      Re    : Number;
      Ed    : Number;
      Dp    : Number;
      Fv    : Number := 0.0;
      Dre   : Number := 0.0;
      Ded   : Number := 0.0;
      Ok1   : Boolean := True;
      Ok2   : Boolean := True;
      G     : U.Gradient (1 .. 6);
      Gre   : U.Gradient (1 .. 6);
      Near  : Boolean := False;
      Lam   : Boolean;

      function F_Re (T : Number) return Values.Result
      is (Evaluate (Clamond, T, Ed));

      function F_Ed (T : Number) return Values.Result
      is (Evaluate (Clamond, Re, T));
   begin
      for T of S loop
         if Bad_Sd (T) then
            return (Success => False, Error => Sd_Error);
         end if;
      end loop;
      if not Corr_Ok (Corr, 6) then
         return (Success => False, Error => Corr_Error);
      elsif not Plain.Success then
         return (Success => False, Error => Plain.Error);
      end if;
      Dp := Plain.Value;
      Re := 4.0 * M.Value / (Number (Ada.Numerics.Pi) * D.Value * Mu.Value);
      Ed := Roughness.Value / D.Value;
      Gre := [Re / M.Value, 0.0, -Re / Mu.Value, -Re / D.Value, 0.0, 0.0];
      Lam := Re < Seam_Re;
      Near :=
        Std_Of (Gre, S, Corr) > 0.0
        and then abs (Re - Seam_Re) <= 2.0 * Std_Of (Gre, S, Corr);
      if not Lam or else Near then
         declare
            T : constant Values.Result := Evaluate (Clamond, Re, Ed);
         begin
            if not T.Success then
               return Unavailable_6 (Dp);
            end if;
            Fv := T.Value;
         end;
         Slope (F_Re'Access, Re, Seam_Re, Dre, Ok1);
         Slope (F_Ed'Access, Ed, 0.0, Ded, Ok2);
         if not (Ok1 and then Ok2) or else Fv <= 0.0 then
            return Unavailable_6 (Dp);
         end if;
      end if;
      if Lam then
         G :=
           [Dp / M.Value,
            -Dp / Rho.Value,
            Dp / Mu.Value,
            -4.0 * Dp / D.Value,
            0.0,
            Dp / L.Value];
      else
         declare
            K : constant Number := Dp / Fv;
         begin
            G :=
              [2.0 * Dp / M.Value + K * Dre * Re / M.Value,
               -Dp / Rho.Value,
               -K * Dre * Re / Mu.Value,
               -5.0 * Dp / D.Value
               + K * (-Dre * Re / D.Value - Ded * Ed / D.Value),
               K * Ded / D.Value,
               Dp / L.Value];
         end;
      end if;
      if Near then
         declare
            Lv : constant Number := 64.0 / Re;
         begin
            if abs (Lv - Fv) > 1.0E-9 * abs Lv then
               return Unavailable_6 (Dp);
            end if;
         end;
         return
           (Success => True,
            Value   => Dp,
            Std_Dev => Std_Of (G, S, Corr),
            Grad    => G,
            Output  =>
              (Kind => U.Near_Limit, Input => Uncertain_Texts.M_Name'Access));
      end if;
      return
        (Success => True,
         Value   => Dp,
         Std_Dev => Std_Of (G, S, Corr),
         Grad    => G,
         Output  => Note_Of (Range_Hit (X, S, Open, Names)));
   end One_Phase_Dp;

   function Friction_Factor_With
     (Choice : Method; Re, Ed : U.Measured; Rho : Number := 0.0)
      return U.Outcome_2
   is
      Plain  : constant Values.Result :=
        Dispatch.Friction_Factor_With (Choice, Re.Value, Ed.Value);
      Failed : Boolean;
      Early  : constant U.Outcome_2 := Early_2 (Re, Ed, Rho, Plain, Failed);
      S      : constant U.Gradient := [Re.Std_Dev, Ed.Std_Dev];
      Lam_G  : U.Gradient (1 .. 2);
      Turb_G : U.Gradient (1 .. 2) := [0.0, 0.0];
      Ok1    : Boolean := True;
      Ok2    : Boolean := True;
      Cm     : constant Matrix (1 .. 2, 1 .. 2) := [[1.0, Rho], [Rho, 1.0]];
      Lam    : constant Boolean := Re.Value < Seam_Re;
      Near   : constant Boolean :=
        Re.Std_Dev > 0.0 and then abs (Re.Value - Seam_Re) <= 2.0 * Re.Std_Dev;

      function F_Re (T : Number) return Values.Result
      is (Evaluate (Choice, T, Ed.Value));

      function F_Ed (T : Number) return Values.Result
      is (Evaluate (Choice, Re.Value, T));

      function Unavail return U.Outcome_2
      is (Success => True,
          Value   => Plain.Value,
          Std_Dev => 0.0,
          Grad    => [0.0, 0.0],
          Output  => Unavailable_Note);
   begin
      if Failed then
         return Early;
      end if;
      Lam_G := [-64.0 / (Re.Value * Re.Value), 0.0];
      if not Lam or else Near then
         Slope
           (F_Re'Access,
            Re.Value,
            (if Lam then 0.0 else Seam_Re),
            Turb_G (1),
            Ok1);
         Slope (F_Ed'Access, Ed.Value, 0.0, Turb_G (2), Ok2);
         if not (Ok1 and then Ok2) then
            return Unavail;
         end if;
      end if;
      declare
         G   : constant U.Gradient := (if Lam then Lam_G else Turb_G);
         Sd  : Number := Std_Of (G, S, Cm);
         Hit : Errors.Text :=
           Range_Hit
             ([Re.Value, Ed.Value],
              S,
              [True, False],
              [Uncertain_Texts.Re_Name'Access,
               Uncertain_Texts.Ed_Name'Access]);
      begin
         if Near then
            declare
               T  : constant Values.Result :=
                 Evaluate (Choice, Re.Value, Ed.Value);
               Lv : constant Number := 64.0 / Re.Value;
            begin
               if not T.Success or else abs (Lv - T.Value) > 1.0E-9 * abs Lv
               then
                  return Unavail;
               end if;
            end;
            Sd := Number'Max (Std_Of (Lam_G, S, Cm), Std_Of (Turb_G, S, Cm));
            Hit := Uncertain_Texts.Re_Name'Access;
         end if;
         return
           (Success => True,
            Value   => Plain.Value,
            Std_Dev => Sd,
            Grad    => G,
            Output  => Note_Of (Hit));
      end;
   end Friction_Factor_With;

   function Friction_Factor
     (Re, Ed : U.Measured; Rho : Number := 0.0) return U.Outcome_2
   is (Friction_Factor_With (Clamond, Re, Ed, Rho));
end Ricemath_Fluid_Friction.Generic_Uncertain_Flow;
