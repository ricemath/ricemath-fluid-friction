with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Generic_Limits;
with Ricemath_Fluid_Friction.Uncertain_Texts;

package body Ricemath_Fluid_Friction.Generic_Uncertain is
   use type Number;
   package Lam is new Generic_Laminar (Values);
   package Lim is new Generic_Limits (Values);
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
end Ricemath_Fluid_Friction.Generic_Uncertain;
