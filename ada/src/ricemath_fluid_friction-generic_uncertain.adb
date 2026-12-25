with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Explicit_1947_1973;
with Ricemath_Fluid_Friction.Generic_Explicit_1976_1980;
with Ricemath_Fluid_Friction.Generic_Explicit_1980_1983;
with Ricemath_Fluid_Friction.Generic_Explicit_1984_2002;
with Ricemath_Fluid_Friction.Generic_Explicit_2006_2009;
with Ricemath_Fluid_Friction.Generic_Explicit_2010_2011;
with Ricemath_Fluid_Friction.Generic_Limits;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Uncertain_Texts;

package body Ricemath_Fluid_Friction.Generic_Uncertain is
   use type Number;
   package Lam is new Generic_Laminar (Values);
   package Lim is new Generic_Limits (Values);
   package E47 is new Generic_Explicit_1947_1973 (Values);
   package E06 is new Generic_Explicit_2006_2009 (Values);
   package E80 is new Generic_Explicit_1980_1983 (Values);
   package E10 is new Generic_Explicit_2010_2011 (Values);
   package E84 is new Generic_Explicit_1984_2002 (Values);
   package E76 is new Generic_Explicit_1976_1980 (Values);
   package Col is new Generic_Colebrook (Values);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Number);

   function Image (N : Note) return String is
   begin
      case N.Kind is
         when No_Note     =>
            return "";

         when Near_Limit  =>
            return "near_limit: " & N.Input.all;

         when Unavailable =>
            return "unavailable";
      end case;
   end Image;

   function Bad_Std_Dev (S : Number) return Boolean
   is (not Values.Is_Finite (S) or else S < 0.0);

   --  Shared steps: validate the deviation, run the plain call, scale the
   --  derivative by the deviation, and look for a limit within 2 deviations.
   function Finish
     (Plain      : Values.Result;
      Derivative : Number;
      X          : Measured;
      Name       : Errors.Text;
      Low_Open   : Boolean;
      Low        : Number;
      Has_High   : Boolean;
      High       : Number) return Outcome
   is
      Hit : Boolean := False;
   begin
      if Bad_Std_Dev (X.Std_Dev) then
         return
           (Success => False,
            Error   =>
              (Kind   => Errors.Invalid_Input,
               Name   => Uncertain_Texts.Std_Dev_Name'Access,
               Reason => Uncertain_Texts.Std_Dev_Text'Access));
      end if;
      if not Plain.Success then
         return (Success => False, Error => Plain.Error);
      end if;
      if X.Std_Dev > 0.0 then
         declare
            Lo : constant Number := X.Value - 2.0 * X.Std_Dev;
            Hi : constant Number := X.Value + 2.0 * X.Std_Dev;
         begin
            Hit := (if Low_Open then Lo <= Low else Lo < Low);
            if Has_High and then Hi >= High then
               Hit := True;
            end if;
         end;
      end if;
      return
        (Success => True,
         Value   => Plain.Value,
         Std_Dev => abs Derivative * X.Std_Dev,
         Grad    => [1 => Derivative],
         Output  =>
           (if Hit
            then (Kind => Near_Limit, Input => Name)
            else (Kind => No_Note, Input => null)));
   end Finish;

   type Text_Hit is (None, Re_Hit, Ed_Hit);

   --  Derivative by Richardson extrapolation of central differences, with
   --  a one-sided formula when a central step would leave the domain.
   procedure Slope
     (Plain  : not null access function (Re, Ed : Number) return Values.Result;
      Re, Ed : Number;
      Wrt_Re : Boolean;
      D      : out Number;
      Ok     : out Boolean)
   is
      X   : constant Number := (if Wrt_Re then Re else Ed);
      Bad : Boolean := False;

      function F (T : Number) return Number is
         R : constant Values.Result :=
           (if Wrt_Re then Plain (T, Ed) else Plain (Re, T));
      begin
         if R.Success then
            return R.Value;
         end if;
         Bad := True;
         return 0.0;
      end F;

      function Central (H : Number) return Number
      is ((F (X + H) - F (X - H)) / (2.0 * H));
   begin
      if X > 0.0 then
         declare
            H : constant Number := 1.0E-2 * X;
         begin
            D := (4.0 * Central (H / 2.0) - Central (H)) / 3.0;
         end;
      else
         declare
            H : constant Number :=
              (if Number'Digits > 8 then 1.0E-7 else 1.0E-4);

            function Forward (S : Number) return Number
            is ((-3.0 * F (X) + 4.0 * F (X + S) - F (X + 2.0 * S))
                / (2.0 * S));
         begin
            D := (4.0 * Forward (H / 2.0) - Forward (H)) / 3.0;
         end;
      end if;
      Ok := not Bad and then Values.Is_Finite (D);
   end Slope;

   function Re_Ed
     (Plain   :
        not null access function (Re, Ed : Number) return Values.Result;
      Re, Ed  : Measured;
      Rho     : Number;
      Ed_High : Number) return Outcome_2
   is
      Value  : Values.Result;
      G1, G2 : Number;
      Ok1    : Boolean;
      Ok2    : Boolean;
      Var    : Number;
      Std    : Number;
      Hit    : Text_Hit := None;
   begin
      if Bad_Std_Dev (Re.Std_Dev) or else Bad_Std_Dev (Ed.Std_Dev) then
         return
           (Success => False,
            Error   =>
              (Kind   => Errors.Invalid_Input,
               Name   => Uncertain_Texts.Std_Dev_Name'Access,
               Reason => Uncertain_Texts.Std_Dev_Text'Access));
      end if;
      if not Values.Is_Finite (Rho) or else abs Rho > 1.0 then
         return
           (Success => False,
            Error   =>
              (Kind   => Errors.Invalid_Input,
               Name   => Uncertain_Texts.Correlation_Name'Access,
               Reason => Uncertain_Texts.Correlation_Text'Access));
      end if;
      Value := Plain (Re.Value, Ed.Value);
      if not Value.Success then
         return (Success => False, Error => Value.Error);
      end if;
      Slope (Plain, Re.Value, Ed.Value, True, G1, Ok1);
      Slope (Plain, Re.Value, Ed.Value, False, G2, Ok2);
      if not (Ok1 and then Ok2) then
         --  The slope is not finite: the output is unavailable.
         return
           (Success => True,
            Value   => Value.Value,
            Std_Dev => 0.0,
            Grad    => [1 => 0.0, 2 => 0.0],
            Output  => (Kind => Unavailable, Input => null));
      end if;
      Var :=
        (G1 * Re.Std_Dev)
        **2
        + (G2 * Ed.Std_Dev)**2
        + 2.0 * Rho * G1 * G2 * Re.Std_Dev * Ed.Std_Dev;
      Std := (if Var > 0.0 then Fn.Sqrt (Var) else 0.0);
      if Re.Std_Dev > 0.0 and then Re.Value - 2.0 * Re.Std_Dev <= 0.0 then
         Hit := Re_Hit;
      elsif Ed.Std_Dev > 0.0
        and then (Ed.Value - 2.0 * Ed.Std_Dev < 0.0
                  or else Ed.Value + 2.0 * Ed.Std_Dev >= Ed_High)
      then
         Hit := Ed_Hit;
      end if;
      return
        (Success => True,
         Value   => Value.Value,
         Std_Dev => Std,
         Grad    => [1 => G1, 2 => G2],
         Output  =>
           (case Hit is
              when None   => (Kind => No_Note, Input => null),
              when Re_Hit =>
                (Kind => Near_Limit, Input => Uncertain_Texts.Re_Name'Access),
              when Ed_Hit =>
                (Kind  => Near_Limit,
                 Input => Uncertain_Texts.Ed_Name'Access)));
   end Re_Ed;

   function Laminar (Re : Measured) return Outcome is
      Plain : constant Values.Result := Lam.Laminar (Re.Value);
   begin
      return
        Finish
          (Plain,
           (if Plain.Success then -64.0 / (Re.Value * Re.Value) else 0.0),
           Re,
           Uncertain_Texts.Re_Name'Access,
           True,
           0.0,
           False,
           0.0);
   end Laminar;

   function Blasius (Re : Measured) return Outcome is
      Plain : constant Values.Result := Lim.Blasius (Re.Value);
   begin
      return
        Finish
          (Plain,
           (if Plain.Success then -Plain.Value / (4.0 * Re.Value) else 0.0),
           Re,
           Uncertain_Texts.Re_Name'Access,
           True,
           0.0,
           False,
           0.0);
   end Blasius;

   function Von_Karman (Ed : Measured) return Outcome is
      Plain : constant Values.Result := Lim.Von_Karman (Ed.Value);
      Ln10  : constant Number := Fn.Log (10.0);
      L     : Number;
   begin
      if not Plain.Success or else Bad_Std_Dev (Ed.Std_Dev) then
         return
           Finish
             (Plain,
              0.0,
              Ed,
              Uncertain_Texts.Ed_Name'Access,
              False,
              0.0,
              True,
              3.7);
      end if;
      L := Fn.Log (Ed.Value / 3.7);
      return
        Finish
          (Plain,
           -(Ln10 * Ln10) / (2.0 * L * L * L * Ed.Value),
           Ed,
           Uncertain_Texts.Ed_Name'Access,
           False,
           0.0,
           True,
           3.7);
   end Von_Karman;
   function Alshul_1952
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E47.Alshul_1952'Access, Re, Ed, Rho, Number'Last));

   function Avci_Karagoz_2009
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E06.Avci_Karagoz_2009'Access, Re, Ed, Rho, Number'Last));

   function Barr_1981 (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E80.Barr_1981'Access, Re, Ed, Rho, Number'Last));

   function Brkic_2011_1
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E10.Brkic_2011_1'Access, Re, Ed, Rho, Number'Last));

   function Brkic_2011_2
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E10.Brkic_2011_2'Access, Re, Ed, Rho, Number'Last));

   function Buzzelli_2008
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E06.Buzzelli_2008'Access, Re, Ed, Rho, Number'Last));

   function Chen_1979 (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E76.Chen_1979'Access, Re, Ed, Rho, Number'Last));

   function Churchill_1973
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E47.Churchill_1973'Access, Re, Ed, Rho, Number'Last));

   function Churchill_1977
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E76.Churchill_1977'Access, Re, Ed, Rho, Number'Last));

   function Clamond (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (Lim.Clamond'Access, Re, Ed, Rho, Number'Last));

   function Colebrook (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (Col.Colebrook'Access, Re, Ed, Rho, 3.7));

   function Eck_1973 (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E47.Eck_1973'Access, Re, Ed, Rho, Number'Last));

   function Fang_2011 (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E10.Fang_2011'Access, Re, Ed, Rho, Number'Last));

   function Haaland (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E80.Haaland'Access, Re, Ed, Rho, Number'Last));

   function Jain_1976 (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E76.Jain_1976'Access, Re, Ed, Rho, Number'Last));
   function Manadilli_1997
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E84.Manadilli_1997'Access, Re, Ed, Rho, Number'Last));

   function Moody
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E47.Moody'Access, Re, Ed, Rho, Number'Last));

   function Papaevangelo_2010
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E10.Papaevangelo_2010'Access, Re, Ed, Rho, Number'Last));

   function Rao_Kumar_2007
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E06.Rao_Kumar_2007'Access, Re, Ed, Rho, Number'Last));

   function Romeo_2002
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E84.Romeo_2002'Access, Re, Ed, Rho, Number'Last));

   function Round_1980
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E76.Round_1980'Access, Re, Ed, Rho, Number'Last));

   function Serghides_1
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E84.Serghides_1'Access, Re, Ed, Rho, Number'Last));

   function Serghides_2
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E84.Serghides_2'Access, Re, Ed, Rho, Number'Last));

   function Shacham_1980
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E80.Shacham_1980'Access, Re, Ed, Rho, Number'Last));

   function Sonnad_Goudar_2006
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E06.Sonnad_Goudar_2006'Access, Re, Ed, Rho, Number'Last));

   function Swamee_Jain_1976
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E76.Swamee_Jain_1976'Access, Re, Ed, Rho, Number'Last));

   function Tsal_1989
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E84.Tsal_1989'Access, Re, Ed, Rho, Number'Last));

   function Wood_1966
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E47.Wood_1966'Access, Re, Ed, Rho, Number'Last));

   function Zigrang_Sylvester_1
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E80.Zigrang_Sylvester_1'Access, Re, Ed, Rho, Number'Last));

   function Zigrang_Sylvester_2
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2
   is (Re_Ed (E80.Zigrang_Sylvester_2'Access, Re, Ed, Rho, Number'Last));

   function Prandtl_Von_Karman_Nikuradse (Re : Measured) return Outcome is
      Plain : constant Values.Result :=
        Lim.Prandtl_Von_Karman_Nikuradse (Re.Value);
      W     : Number;
   begin
      if not Plain.Success or else Bad_Std_Dev (Re.Std_Dev) then
         return
           Finish
             (Plain,
              0.0,
              Re,
              Uncertain_Texts.Re_Name'Access,
              True,
              0.0,
              False,
              0.0);
      end if;
      W := Fn.Log (10.0) / (2.0 * Fn.Sqrt (Plain.Value));
      return
        Finish
          (Plain,
           -2.0 * Plain.Value / (Re.Value * (1.0 + W)),
           Re,
           Uncertain_Texts.Re_Name'Access,
           True,
           0.0,
           False,
           0.0);
   end Prandtl_Von_Karman_Nikuradse;
end Ricemath_Fluid_Friction.Generic_Uncertain;
