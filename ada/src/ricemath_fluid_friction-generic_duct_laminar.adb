with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Fluid_Friction.Generic_Duct_Laminar is
   use type Values.Number;
   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   Aspect_Name : aliased constant String := "aspect_ratio";
   Radius_Name : aliased constant String := "radius_ratio";
   Width_Name  : aliased constant String := "width";
   Height_Name : aliased constant String := "height";
   Inner_Name  : aliased constant String := "inner_radius";
   Outer_Name  : aliased constant String := "outer_radius";
   Ratio_Text  : aliased constant String :=
     "must be at most 1 for a rectangle, and less than 1 for an annulus";
   Less_Text   : aliased constant String := "must be less than outer_radius";

   function Bad (Name, Reason : Errors.Text) return Values.Result
   is (Values.Invalid (Name, Reason));

   function Ratio_Error
     (R : Values.Number; Name : Errors.Text; Closed : Boolean)
      return Values.Result
   is (if not Values.Is_Finite (R) or else R < 0.0
       then Bad (Name, Errors.Non_Negative'Access)
       elsif R > 1.0 or else (not Closed and then R = 1.0)
       then Bad (Name, Ratio_Text'Access)
       else (Success => True, Value => 0.0));

   function Positive_Error
     (V : Values.Number; Name : Errors.Text) return Values.Result
   is (if not Values.Is_Finite (V) or else V <= 0.0
       then Bad (Name, Errors.Positive'Access)
       else (Success => True, Value => 0.0));

   function Rectangular_Laminar_Product
     (Aspect_Ratio : Values.Number) return Values.Result
   is
      Check      : constant Values.Result :=
        Ratio_Error (Aspect_Ratio, Aspect_Name'Access, True);
      A          : constant Long_Float := Long_Float (Aspect_Ratio);
      Pi         : constant Long_Float := Ada.Numerics.Pi;
      Sum        : Long_Float := 0.0;
      Correction : Long_Float := 0.0;
      N          : Long_Float;
      E, Term    : Long_Float;
      Adjusted   : Long_Float;
      Next       : Long_Float;
      X          : constant Long_Float := 256.0;
      Tail       : Long_Float;
      Bracket    : Long_Float;
   begin
      if not Check.Success then
         return Check;
      end if;
      if A = 0.0 then
         return (Success => True, Value => 96.0);
      end if;
      for J in 0 .. 127 loop
         N := Long_Float (2 * J + 1);
         E := Fn.Exp (-N * Pi / A);
         Term := (1.0 - E) / ((1.0 + E) * N * N * N * N * N);
         Adjusted := Term - Correction;
         Next := Sum + Adjusted;
         Correction := (Next - Sum) - Adjusted;
         Sum := Next;
      end loop;
      Tail := (1.0 / 8.0 - 5.0 / (12.0 * X * X)) / (X * X * X * X);
      Bracket := 1.0 - 192.0 * A * (Sum + Tail) / (Pi ** 5);
      return
        Values.Checked_Value
          (Values.Number (96.0 / ((1.0 + A) * (1.0 + A) * Bracket)));
   exception
      when Constraint_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Rectangular_Laminar_Product;

   function Annular_Laminar_Product
     (Radius_Ratio : Values.Number) return Values.Result
   is
      Check   : constant Values.Result :=
        Ratio_Error (Radius_Ratio, Radius_Name'Access, False);
      K       : constant Long_Float := Long_Float (Radius_Ratio);
      Q       : Long_Float;
      A, B    : Long_Float := 0.0;
      Power   : Long_Float := 1.0;
      N       : Long_Float;
      Product : Long_Float;
   begin
      if not Check.Success then
         return Check;
      end if;
      if K = 0.0 then
         return (Success => True, Value => 64.0);
      end if;
      Q := (1.0 - K) / (1.0 + K);
      if Q <= 0.5 then
         for J in 0 .. 39 loop
            N := Long_Float (2 * J + 1);
            A := A + Power / N;
            B := B + Power * (1.0 / N + 1.0 / (N + 2.0));
            Power := Power * Q * Q;
         end loop;
         Product := 128.0 * A / B;
      else
         Product :=
           64.0 * (1.0 - K) * (1.0 - K)
           / (1.0 + K * K + (1.0 - K * K) / Fn.Log (K));
      end if;
      return Values.Checked_Value (Values.Number (Product));
   exception
      when Constraint_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Annular_Laminar_Product;

   function Rectangular_Hydraulic_Diameter
     (Width, Height : Values.Number) return Values.Result
   is
      First  : constant Values.Result :=
        Positive_Error (Width, Width_Name'Access);
      Second : constant Values.Result :=
        Positive_Error (Height, Height_Name'Access);
      Small  : constant Values.Number := Values.Number'Min (Width, Height);
      Large  : constant Values.Number := Values.Number'Max (Width, Height);
   begin
      if not First.Success then
         return First;
      elsif not Second.Success then
         return Second;
      end if;
      return Values.Checked_Value (Small * (2.0 / (1.0 + Small / Large)));
   exception
      when Constraint_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Rectangular_Hydraulic_Diameter;

   function Annular_Hydraulic_Diameter
     (Inner_Radius, Outer_Radius : Values.Number) return Values.Result is
   begin
      if not Values.Is_Finite (Inner_Radius) or else Inner_Radius < 0.0 then
         return Bad (Inner_Name'Access, Errors.Non_Negative'Access);
      elsif not Values.Is_Finite (Outer_Radius) or else Outer_Radius <= 0.0
      then
         return Bad (Outer_Name'Access, Errors.Positive'Access);
      elsif Inner_Radius >= Outer_Radius then
         return Bad (Inner_Name'Access, Less_Text'Access);
      end if;
      return Values.Checked_Value (2.0 * (Outer_Radius - Inner_Radius));
   exception
      when Constraint_Error =>
         return Values.No_Value (Errors.No_Factor'Access);
   end Annular_Hydraulic_Diameter;
end Ricemath_Fluid_Friction.Generic_Duct_Laminar;
