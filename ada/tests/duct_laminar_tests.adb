with AUnit.Assertions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Duct_Laminar;

package body Duct_Laminar_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames RFF.Errors;
   package V is new RFF.Generic_Values (Real);
   package Duct is new RFF.Generic_Duct_Laminar (V);
   use AUnit.Assertions;
   use type Err.Error_Kind;

   Path : constant String := "tests/data/duct_laminar.tsv";

   function F (Line : String; I : Positive) return String
   is (Ada.Strings.Unbounded.To_String (Fixture_Reader.Field (Line, I)));

   function Number (Text : String) return Long_Float is
      Present : Boolean;
   begin
      return Fixture_Reader.To_Real (Text, Present);
   end Number;

   function Coefficient (Rule : String) return Long_Float
   is (Number (Rule (Rule'First .. Ada.Strings.Fixed.Index (Rule, " ") - 1)));

   function Evaluate (Name : String; A, B : Real) return V.Result
   is (if Name = "rectangular_laminar_product"
       then Duct.Rectangular_Laminar_Product (A)
       elsif Name = "annular_laminar_product"
       then Duct.Annular_Laminar_Product (A)
       elsif Name = "rectangular_hydraulic_diameter"
       then Duct.Rectangular_Hydraulic_Diameter (A, B)
       else Duct.Annular_Hydraulic_Diameter (A, B));

   procedure Replay is
      use Ada.Text_IO;
      File   : File_Type;
      Rows   : Natural := 0;
      Tol    : Long_Float := 0.0;
      Header : constant String := "# O: ";
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
         begin
            if Line'Length > Header'Length
              and then Line (Line'First .. Line'First + Header'Length - 1)
                       = Header
            then
               declare
                  Rule : constant String :=
                    Line (Line'First + Header'Length .. Line'Last);
                  Cut  : constant Natural := Ada.Strings.Fixed.Index (Rule, "; ");
               begin
                  Tol :=
                    Coefficient
                      (if Real'Size = 32
                       then Rule (Cut + 2 .. Rule'Last)
                       else Rule (Rule'First .. Cut - 1))
                    * Long_Float (Real'Model_Epsilon);
               end;
            elsif Line'Length > 0
              and then Line (Line'First) /= '#'
              and then F (Line, 1) /= "function"
            then
               declare
                  A : constant Real := Real (Number (F (Line, 2)));
                  B : constant Real := Real (Number (F (Line, 3)));
                  O : constant Long_Float := Number (F (Line, 4));
                  R : constant V.Result := Evaluate (F (Line, 1), A, B);
               begin
                  Rows := Rows + 1;
                  if Long_Float (A) = Number (F (Line, 2))
                    and then Long_Float (B) = Number (F (Line, 3))
                  then
                     Assert (R.Success, "duct result " & Line);
                     Assert
                       (abs (Long_Float (R.Value) - O) <= Tol * abs O,
                        "duct reference " & Line);
                  end if;
               end;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Rows > 50, "duct fixture count");
   end Replay;

   procedure Check_Invalid (R : V.Result; Name : String; Reason : String) is
   begin
      Assert (not R.Success, "expected duct error " & Name);
      Assert
        (R.Error.Kind = Err.Invalid_Input and then R.Error.Name.all = Name,
         "duct error name " & Name);
      Assert
        (R.Error.Reason.all = Reason, "duct error reason " & Name & ": "
         & R.Error.Reason.all);
   end Check_Invalid;

   procedure Invalid is
      NaN     : constant Real := Real (Number ("nan"));
      Ratio   : constant String :=
        "must be at most 1 for a rectangle, and less than 1 for an annulus";
   begin
      Check_Invalid
        (Duct.Rectangular_Laminar_Product (1.5), "aspect_ratio", Ratio);
      Check_Invalid
        (Duct.Rectangular_Laminar_Product (NaN),
         "aspect_ratio", Err.Non_Negative);
      Check_Invalid
        (Duct.Annular_Laminar_Product (1.0), "radius_ratio", Ratio);
      Check_Invalid
        (Duct.Annular_Laminar_Product (-0.5),
         "radius_ratio", Err.Non_Negative);
      Check_Invalid
        (Duct.Rectangular_Hydraulic_Diameter (0.0, 1.0),
         "width", Err.Positive);
      Check_Invalid
        (Duct.Rectangular_Hydraulic_Diameter (1.0, NaN),
         "height", Err.Positive);
      Check_Invalid
        (Duct.Annular_Hydraulic_Diameter (2.0, 1.0),
         "inner_radius", "must be less than outer_radius");
      Check_Invalid
        (Duct.Annular_Hydraulic_Diameter (-1.0, 1.0),
         "inner_radius", Err.Non_Negative);
      Check_Invalid
        (Duct.Annular_Hydraulic_Diameter (0.0, 0.0),
         "outer_radius", Err.Positive);
   end Invalid;

   procedure Run is
   begin
      Replay;
      Invalid;
   end Run;
end Duct_Laminar_Tests;
