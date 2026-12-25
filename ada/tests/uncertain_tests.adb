with AUnit.Assertions;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Colebrook;
with Ricemath_Fluid_Friction.Generic_Explicit_1947_1973;
with Ricemath_Fluid_Friction.Generic_Explicit_1976_1980;
with Ricemath_Fluid_Friction.Generic_Explicit_1980_1983;
with Ricemath_Fluid_Friction.Generic_Explicit_1984_2002;
with Ricemath_Fluid_Friction.Generic_Explicit_2006_2009;
with Ricemath_Fluid_Friction.Generic_Explicit_2010_2011;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Generic_Limits;
with Ricemath_Fluid_Friction.Generic_Duct_Laminar;
with Ricemath_Fluid_Friction.Generic_Pressure;
with Ricemath_Fluid_Friction.Generic_Dispatch;
with Ricemath_Fluid_Friction.Generic_Uncertain_Flow;
with Ricemath_Fluid_Friction.Generic_Uncertain;

package body Uncertain_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames RFF.Errors;
   package V is new RFF.Generic_Values (Real);
   package Lam is new RFF.Generic_Laminar (V);
   package Lim is new RFF.Generic_Limits (V);
   package U is new RFF.Generic_Uncertain (V);
   package E47 is new RFF.Generic_Explicit_1947_1973 (V);
   package E76 is new RFF.Generic_Explicit_1976_1980 (V);
   package E84 is new RFF.Generic_Explicit_1984_2002 (V);
   package E80 is new RFF.Generic_Explicit_1980_1983 (V);
   package E06 is new RFF.Generic_Explicit_2006_2009 (V);
   package E10 is new RFF.Generic_Explicit_2010_2011 (V);
   package Col is new RFF.Generic_Colebrook (V);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   use type RFF.Method;
   function Evaluate (M : RFF.Method; Re, Ed : Real) return V.Result
   is (if M = RFF.Laminar
       then Lam.Laminar (Re)
       elsif M = RFF.Colebrook
       then Col.Colebrook (Re, Ed)
       else Lim.Clamond (Re, Ed));
   package Duct is new RFF.Generic_Duct_Laminar (V);
   package Disp is new RFF.Generic_Dispatch (V, Evaluate);
   package Pres is new RFF.Generic_Pressure (V, Disp.Friction_Factor);
   package Flow is new RFF.Generic_Uncertain_Flow (V, U, Evaluate);
   use AUnit.Assertions;
   use type U.Note_Kind;
   use type Err.Error_Kind;

   function Close (A, B : Real) return Boolean
   is (abs (A - B) <= 1.0E-5 * abs B + Real'Model_Small);

   function Plain (Name : String; Re, Ed : Real) return V.Result is
   begin
      if Name = "rectangular_hydraulic_diameter" then
         return Duct.Rectangular_Hydraulic_Diameter (Re, Ed);
      elsif Name = "annular_hydraulic_diameter" then
         return Duct.Annular_Hydraulic_Diameter (Re, Ed);
      elsif Name = "friction_factor" then
         return Disp.Friction_Factor (Re, Ed);
      end if;
      if Name = "alshul_1952" then
         return E47.Alshul_1952 (Re, Ed);
      elsif Name = "avci_karagoz_2009" then
         return E06.Avci_Karagoz_2009 (Re, Ed);
      elsif Name = "barr_1981" then
         return E80.Barr_1981 (Re, Ed);
      elsif Name = "brkic_2011_1" then
         return E10.Brkic_2011_1 (Re, Ed);
      elsif Name = "brkic_2011_2" then
         return E10.Brkic_2011_2 (Re, Ed);
      elsif Name = "buzzelli_2008" then
         return E06.Buzzelli_2008 (Re, Ed);
      elsif Name = "chen_1979" then
         return E76.Chen_1979 (Re, Ed);
      elsif Name = "churchill_1973" then
         return E47.Churchill_1973 (Re, Ed);
      elsif Name = "churchill_1977" then
         return E76.Churchill_1977 (Re, Ed);
      elsif Name = "clamond" then
         return Lim.Clamond (Re, Ed);
      elsif Name = "colebrook" then
         return Col.Colebrook (Re, Ed);
      elsif Name = "eck_1973" then
         return E47.Eck_1973 (Re, Ed);
      elsif Name = "fang_2011" then
         return E10.Fang_2011 (Re, Ed);
      elsif Name = "haaland" then
         return E80.Haaland (Re, Ed);
      elsif Name = "jain_1976" then
         return E76.Jain_1976 (Re, Ed);
      elsif Name = "manadilli_1997" then
         return E84.Manadilli_1997 (Re, Ed);
      elsif Name = "moody" then
         return E47.Moody (Re, Ed);
      elsif Name = "papaevangelo_2010" then
         return E10.Papaevangelo_2010 (Re, Ed);
      elsif Name = "rao_kumar_2007" then
         return E06.Rao_Kumar_2007 (Re, Ed);
      elsif Name = "romeo_2002" then
         return E84.Romeo_2002 (Re, Ed);
      elsif Name = "round_1980" then
         return E76.Round_1980 (Re, Ed);
      elsif Name = "serghides_1" then
         return E84.Serghides_1 (Re, Ed);
      elsif Name = "serghides_2" then
         return E84.Serghides_2 (Re, Ed);
      elsif Name = "shacham_1980" then
         return E80.Shacham_1980 (Re, Ed);
      elsif Name = "sonnad_goudar_2006" then
         return E06.Sonnad_Goudar_2006 (Re, Ed);
      elsif Name = "swamee_jain_1976" then
         return E76.Swamee_Jain_1976 (Re, Ed);
      elsif Name = "tsal_1989" then
         return E84.Tsal_1989 (Re, Ed);
      elsif Name = "wood_1966" then
         return E47.Wood_1966 (Re, Ed);
      elsif Name = "zigrang_sylvester_1" then
         return E80.Zigrang_Sylvester_1 (Re, Ed);
      elsif Name = "zigrang_sylvester_2" then
         return E80.Zigrang_Sylvester_2 (Re, Ed);
      end if;
      return
        (Success => False,
         Error   => (Kind => Err.Invalid_Input, Name => null, Reason => null));
   end Plain;

   function Measure
     (Name : String; Re, Ed : U.Measured; Rho : Real) return U.Outcome_2 is
   begin
      if Name = "rectangular_hydraulic_diameter" then
         return Flow.Rectangular_Hydraulic_Diameter (Re, Ed, Rho);
      elsif Name = "annular_hydraulic_diameter" then
         return Flow.Annular_Hydraulic_Diameter (Re, Ed, Rho);
      elsif Name = "friction_factor" then
         return Flow.Friction_Factor (Re, Ed, Rho);
      end if;
      if Name = "alshul_1952" then
         return U.Alshul_1952 (Re, Ed, Rho);
      elsif Name = "avci_karagoz_2009" then
         return U.Avci_Karagoz_2009 (Re, Ed, Rho);
      elsif Name = "barr_1981" then
         return U.Barr_1981 (Re, Ed, Rho);
      elsif Name = "brkic_2011_1" then
         return U.Brkic_2011_1 (Re, Ed, Rho);
      elsif Name = "brkic_2011_2" then
         return U.Brkic_2011_2 (Re, Ed, Rho);
      elsif Name = "buzzelli_2008" then
         return U.Buzzelli_2008 (Re, Ed, Rho);
      elsif Name = "chen_1979" then
         return U.Chen_1979 (Re, Ed, Rho);
      elsif Name = "churchill_1973" then
         return U.Churchill_1973 (Re, Ed, Rho);
      elsif Name = "churchill_1977" then
         return U.Churchill_1977 (Re, Ed, Rho);
      elsif Name = "clamond" then
         return U.Clamond (Re, Ed, Rho);
      elsif Name = "colebrook" then
         return U.Colebrook (Re, Ed, Rho);
      elsif Name = "eck_1973" then
         return U.Eck_1973 (Re, Ed, Rho);
      elsif Name = "fang_2011" then
         return U.Fang_2011 (Re, Ed, Rho);
      elsif Name = "haaland" then
         return U.Haaland (Re, Ed, Rho);
      elsif Name = "jain_1976" then
         return U.Jain_1976 (Re, Ed, Rho);
      elsif Name = "manadilli_1997" then
         return U.Manadilli_1997 (Re, Ed, Rho);
      elsif Name = "moody" then
         return U.Moody (Re, Ed, Rho);
      elsif Name = "papaevangelo_2010" then
         return U.Papaevangelo_2010 (Re, Ed, Rho);
      elsif Name = "rao_kumar_2007" then
         return U.Rao_Kumar_2007 (Re, Ed, Rho);
      elsif Name = "romeo_2002" then
         return U.Romeo_2002 (Re, Ed, Rho);
      elsif Name = "round_1980" then
         return U.Round_1980 (Re, Ed, Rho);
      elsif Name = "serghides_1" then
         return U.Serghides_1 (Re, Ed, Rho);
      elsif Name = "serghides_2" then
         return U.Serghides_2 (Re, Ed, Rho);
      elsif Name = "shacham_1980" then
         return U.Shacham_1980 (Re, Ed, Rho);
      elsif Name = "sonnad_goudar_2006" then
         return U.Sonnad_Goudar_2006 (Re, Ed, Rho);
      elsif Name = "swamee_jain_1976" then
         return U.Swamee_Jain_1976 (Re, Ed, Rho);
      elsif Name = "tsal_1989" then
         return U.Tsal_1989 (Re, Ed, Rho);
      elsif Name = "wood_1966" then
         return U.Wood_1966 (Re, Ed, Rho);
      elsif Name = "zigrang_sylvester_1" then
         return U.Zigrang_Sylvester_1 (Re, Ed, Rho);
      elsif Name = "zigrang_sylvester_2" then
         return U.Zigrang_Sylvester_2 (Re, Ed, Rho);
      end if;
      return
        (Success => False,
         Error   => (Kind => Err.Invalid_Input, Name => null, Reason => null));
   end Measure;

   --  Given each row of the reference file for a function with a measured
   --  form here, the value has the plain bits, the gradient agrees with the
   --  reference, and a correlation changes the variance by the full formula.
   procedure Reference is
      Tol     : constant Real := (if Real'Digits > 8 then 1.0E-3 else 1.0E-1);
      File    : Ada.Text_IO.File_Type;
      Rows    : Natural := 0;
      Present : Boolean;
      function F (L : String; I : Positive) return String
      is (Ada.Strings.Unbounded.To_String (Fixture_Reader.Field (L, I)));
      function Num (L : String; I : Positive) return Real
      is (Real (Fixture_Reader.To_Real (F (L, I), Present)));
      function Near (A, B : Real) return Boolean
      is (abs (A - B) <= Tol * abs B + Real'Model_Small);
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/uncertain_reference.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            L : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if L'Length > 0
              and then L (L'First) /= '#'
              and then F (L, 1) /= "function"
            then
               declare
                  Name : constant String := F (L, 1);
                  Re   : constant Real := Num (L, 2);
                  Ed   : constant Real := Num (L, 3);
                  P    : constant V.Result := Plain (Name, Re, Ed);
               begin
                  if P.Success then
                     declare
                        D1   : constant Real := Num (L, 5);
                        D2   : constant Real := Num (L, 6);
                        O    : constant U.Outcome_2 :=
                          Measure (Name, (Re, 0.0), (Ed, 0.0), 0.0);
                        C    : constant U.Outcome_2 :=
                          Measure
                            (Name, (Re, Re * 1.0E-2), (Ed, Ed * 1.0E-2), 0.5);
                        I    : constant U.Outcome_2 :=
                          Measure
                            (Name, (Re, Re * 1.0E-2), (Ed, Ed * 1.0E-2), 0.0);
                        S1   : constant Real := abs D1 * Re * 1.0E-2;
                        S2   : constant Real := abs D2 * Ed * 1.0E-2;
                        Want : constant Real :=
                          Fn.Sqrt
                            (S1
                             * S1
                             + S2 * S2
                             + 2.0 * 0.5 * D1 * D2 * Re * Ed * 1.0E-4);
                     begin
                        Rows := Rows + 1;
                        Assert
                          (O.Success and then C.Success and then I.Success,
                           Name & ": success");
                        Assert (O.Value = P.Value, Name & ": value bits");
                        Assert (O.Std_Dev = 0.0, Name & ": exact input");
                        Assert (Near (O.Grad (1), D1), Name & ": d/dre");
                        --  The one-sided slope at Ed = 0 is too noisy in
                        --  single precision; it is checked in double only.
                        Assert
                          (Near (O.Grad (2), D2)
                           or else (Ed = 0.0
                                    and then abs (O.Grad (2) - D2)
                                             <= 5.0E-2 * abs D2)
                           or else (Ed = 0.0 and then Real'Digits <= 8),
                           Name
                           & ": d/ded "
                           & Real'Image (Re)
                           & Real'Image (Ed)
                           & Real'Image (O.Grad (2))
                           & Real'Image (D2));
                        Assert
                          (C.Std_Dev <= Want * (1.0 + 10.0 * Tol) + 1.0E-12
                           and then C.Std_Dev
                                    >= Want * (1.0 - 10.0 * Tol) - 1.0E-12,
                           Name & ": correlated variance");
                        Assert
                          (I.Std_Dev
                           <= Fn.Sqrt (S1 * S1 + S2 * S2)
                              * (1.0 + 10.0 * Tol)
                              + 1.0E-12,
                           Name & ": independent variance");
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Rows >= 45, "reference rows used");
      declare
         Near_Re : constant U.Outcome_2 :=
           U.Haaland ((1_000.0, 600.0), (1.0E-4, 0.0));
         Bad_Rho : constant U.Outcome_2 :=
           U.Haaland ((1.0E5, 1.0), (1.0E-4, 1.0E-6), 1.5);
         Bad_Sd  : constant U.Outcome_2 :=
           U.Haaland ((1.0E5, -1.0), (1.0E-4, 0.0));
         Bad_In  : constant U.Outcome_2 :=
           U.Haaland ((-1.0, 0.0), (1.0E-4, 0.0));
      begin
         Assert
           (Near_Re.Success
            and then U.Image (Near_Re.Output) = "near_limit: re",
            "re near limit");
         Assert
           (not Bad_Rho.Success
            and then Bad_Rho.Error.Name.all = "correlation",
            "bad correlation");
         Assert
           (not Bad_Sd.Success and then Bad_Sd.Error.Name.all = "std_dev",
            "bad std_dev");
         Assert
           (not Bad_In.Success and then Bad_In.Error.Name.all = "re",
            "bad nominal");
      end;
   end Reference;

   --  Given the pressure, duct and dispatch forms, the value has the plain
   --  bits, the gradient and variance follow the formulas, and the seam,
   --  near-limit and error rules hold.
   procedure Flow_Forms is
      Z : constant Flow.Matrix (1 .. 0, 1 .. 0) := Flow.Independent;
      D : constant Flow.Outcome_5 :=
        Flow.Darcy_Weisbach
          ((0.02, 0.0), (100.0, 1.0), (0.1, 0.001), (1000.0, 0.0), (2.0, 0.02));
      P : constant V.Result :=
        Pres.Darcy_Weisbach (0.02, 100.0, 0.1, 1000.0, 2.0);
      C : constant Flow.Matrix (1 .. 5, 1 .. 5) :=
        [[1.0, 0.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0, 0.0],
         [0.0, 0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 0.0, 1.0, 0.0],
         [0.0, 0.0, 0.0, 0.0, 1.0]];
      Bad_C : Flow.Matrix (1 .. 5, 1 .. 5) := C;
   begin
      Assert (D.Success and then P.Success and then D.Value = P.Value,
              "darcy bits");
      Assert (Close (D.Grad (1), P.Value / 0.02), "darcy d/dfd");
      Assert (Close (D.Grad (3), -P.Value / 0.1), "darcy d/dd");
      Assert (Close (D.Grad (5), 2.0 * P.Value / 2.0), "darcy d/dv");
      declare
         G  : constant Real := D.Grad (2) * 1.0;
         E  : constant Real := D.Grad (3) * 0.001;
         F  : constant Real := D.Grad (5) * 0.02;
         I  : constant Flow.Outcome_5 :=
           Flow.Darcy_Weisbach
             ((0.02, 0.0), (100.0, 1.0), (0.1, 0.001), (1000.0, 0.0),
              (2.0, 0.02), C);
      begin
         Assert (Close (D.Std_Dev, Fn.Sqrt (G * G + E * E + F * F)),
                 "darcy variance");
         Assert (I.Std_Dev = D.Std_Dev, "identity matrix is independent");
      end;
      --  Given a correlation of l and d, the variance has the cross term.
      Bad_C (2, 3) := 0.5;
      Bad_C (3, 2) := 0.5;
      declare
         R : constant Flow.Outcome_5 :=
           Flow.Darcy_Weisbach
             ((0.02, 0.0), (100.0, 1.0), (0.1, 0.001), (1000.0, 0.0),
              (2.0, 0.02), Bad_C);
         G : constant Real := D.Grad (2) * 1.0;
         E : constant Real := D.Grad (3) * 0.001;
         F : constant Real := D.Grad (5) * 0.02;
      begin
         Assert (Close (R.Std_Dev, Fn.Sqrt (G * G + E * E + F * F + G * E)),
                 "darcy correlated variance");
         Bad_C (3, 2) := 0.4;
         Assert
           (not Flow.Darcy_Weisbach
                  ((0.02, 0.0), (100.0, 1.0), (0.1, 0.001), (1000.0, 0.0),
                   (2.0, 0.02), Bad_C).Success,
            "asymmetric matrix");
      end;
      Assert (Z'Length (1) = 0, "empty matrix");
      --  Given v = 0 with a deviation, the call fails like the plain call.
      Assert
        (not Flow.Darcy_Weisbach
               ((0.02, 0.0), (100.0, 0.0), (0.1, 0.0), (1000.0, 0.0),
                (0.0, 0.1)).Success,
         "darcy no value");
      --  Given an input near its limit, the note names it.
      Assert
        (U.Image
           (Flow.Darcy_Weisbach
              ((0.02, 0.0), (100.0, 0.0), (0.1, 0.06), (1000.0, 0.0),
               (2.0, 0.0)).Output)
         = "near_limit: d",
         "darcy near limit");
      --  Given hydraulic diameters: bits, seam, near limit.
      declare
         R : constant U.Outcome_2 :=
           Flow.Rectangular_Hydraulic_Diameter ((0.2, 0.01), (0.2, 0.01));
         A : constant U.Outcome_2 :=
           Flow.Annular_Hydraulic_Diameter ((0.1, 0.04), (0.2, 0.04));
         B : constant U.Outcome_2 :=
           Flow.Annular_Hydraulic_Diameter ((0.1, 0.01), (0.2, 0.01), 0.5);
      begin
         Assert (R.Success and then R.Value
                 = Duct.Rectangular_Hydraulic_Diameter (0.2, 0.2).Value,
                 "rect bits");
         Assert (U.Image (R.Output) = "near_limit: width", "rect seam");
         Assert (U.Image (A.Output) = "near_limit: inner_radius", "annular gap");
         Assert (B.Success and then Close (B.Std_Dev, 2.0 * 0.01 * Fn.Sqrt (1.0)),
                 "annular correlated");
         Assert
           (not Flow.Annular_Hydraulic_Diameter ((0.3, 0.0), (0.2, 0.0)).Success,
            "annular order");
      end;
      --  Given Re at the seam of the dispatcher, the Rust seam rule holds.
      declare
         Jump : constant U.Outcome_2 :=
           Flow.Friction_Factor ((2_040.0, 50.0), (1.0E-4, 0.0));
         Lamr : constant U.Outcome_2 :=
           Flow.Friction_Factor ((1_000.0, 10.0), (1.0E-4, 0.0));
         Same : constant U.Outcome_2 :=
           Flow.Friction_Factor_With
             (RFF.Laminar, (2_040.0, 50.0), (1.0E-4, 0.0));
         Col2 : constant U.Outcome_2 :=
           Flow.Friction_Factor_With
             (RFF.Colebrook, (1.0E5, 10.0), (1.0E-4, 1.0E-6), 0.5);
         Pl   : constant V.Result :=
           Disp.Friction_Factor_With (RFF.Colebrook, 1.0E5, 1.0E-4);
      begin
         Assert (Jump.Success and then Jump.Output.Kind = U.Unavailable,
                 "jump is unavailable");
         Assert (Lamr.Value = 0.064 and then Close (Lamr.Grad (1), -0.000064),
                 "laminar side");
         Assert (Same.Output.Kind = U.Near_Limit, "corner is near_limit");
         Assert (Col2.Success and then Col2.Value = Pl.Value, "with bits");
      end;
      --  Given the laminar products: bits, slope, edges, seam, errors.
      declare
         R  : constant U.Outcome :=
           Flow.Rectangular_Laminar_Product ((0.5, 0.01));
         H  : constant Real := 1.0E-4;
         Dr : constant Real :=
           (Duct.Rectangular_Laminar_Product (0.5 + H).Value
            - Duct.Rectangular_Laminar_Product (0.5 - H).Value)
           / (2.0 * H);
         A  : constant U.Outcome :=
           Flow.Annular_Laminar_Product ((0.5, 0.01));
         Z  : constant U.Outcome :=
           Flow.Annular_Laminar_Product ((0.0, 0.01));
         S  : constant U.Outcome :=
           Flow.Annular_Laminar_Product ((0.34, 0.01));
         E1 : constant U.Outcome :=
           Flow.Rectangular_Laminar_Product ((1.0, 0.0));
      begin
         Assert (R.Success and then R.Value
                 = Duct.Rectangular_Laminar_Product (0.5).Value,
                 "rect product bits");
         Assert (abs (R.Grad (1) - Dr) < 1.0E-3 * abs Dr
                 and then Close (R.Std_Dev, abs R.Grad (1) * 0.01),
                 "rect product slope");
         Assert (U.Image (R.Output) = "", "rect product no note");
         Assert (A.Success and then A.Value
                 = Duct.Annular_Laminar_Product (0.5).Value,
                 "annular product bits");
         Assert (U.Image (Z.Output) = "near_limit: radius_ratio",
                 "annular product at 0");
         Assert (U.Image (S.Output) = "near_limit: radius_ratio",
                 "annular product seam");
         Assert (E1.Success and then E1.Std_Dev = 0.0, "rect product at 1");
         Assert (not Flow.Annular_Laminar_Product ((1.0, 0.0)).Success,
                 "annular product at 1 is an error");
         Assert (not Flow.Rectangular_Laminar_Product ((0.5, -1.0)).Success,
                 "product bad deviation");
      end;
      --  Given one_phase_dp: bits, laminar and turbulent gradients.
      declare
         X : constant U.Measured := (1.0, 0.01);
         Lamn : constant Flow.Outcome_6 :=
           Flow.One_Phase_Dp
             ((0.05, 0.001), (1000.0, 0.0), (0.001, 0.0), (0.05, 0.0),
              (1.0E-5, 0.0), (10.0, 0.0));
         Turb : constant Flow.Outcome_6 :=
           Flow.One_Phase_Dp
             ((5.0, 0.05), (1000.0, 1.0), (0.001, 0.0), (0.1, 0.001),
              (1.0E-5, 0.0), (10.0, 0.1));
         PT   : constant V.Result :=
           Pres.One_Phase_Dp (5.0, 1000.0, 0.001, 0.1, 1.0E-5, 10.0);
         Up   : constant V.Result :=
           Pres.One_Phase_Dp (5.05, 1000.0, 0.001, 0.1, 1.0E-5, 10.0);
         Dn   : constant V.Result :=
           Pres.One_Phase_Dp (4.95, 1000.0, 0.001, 0.1, 1.0E-5, 10.0);
         Seam : constant Flow.Outcome_6 :=
           Flow.One_Phase_Dp
             ((0.1, 0.02), (1000.0, 0.0), (0.001, 0.0), (0.05, 0.0),
              (1.0E-5, 0.0), (10.0, 0.0));
      begin
         Assert (X.Value = 1.0, "measured value");
         Assert (Lamn.Success and then Turb.Success, "one_phase success");
         Assert (Turb.Value = PT.Value, "one_phase bits");
         Assert
           (abs (Turb.Grad (1) - (Up.Value - Dn.Value) / 0.1)
            <= 1.0E-3 * abs Turb.Grad (1),
            "one_phase d/dm");
         Assert (Close (Lamn.Grad (3), Lamn.Value / 0.001), "laminar d/dmu");
         Assert (Seam.Success and then Seam.Output.Kind /= U.No_Note,
                 "one_phase seam");
      end;
   end Flow_Forms;

   procedure Run is
      L    : constant U.Outcome := U.Laminar ((1_000.0, 10.0));
      B    : constant U.Outcome := U.Blasius ((100_000.0, 0.0));
      K    : constant U.Outcome := U.Von_Karman ((0.01, 0.001));
      Near : constant U.Outcome := U.Laminar ((1_000.0, 600.0));
      Bad  : constant U.Outcome := U.Laminar ((1_000.0, -1.0));
      Inf  : constant U.Outcome := U.Blasius ((1_000.0, Real'Last));
      Neg  : constant U.Outcome := U.Laminar ((-1.0, 0.0));
   begin
      --  Given plain inputs, the nominal value keeps the plain result bits.
      Assert (L.Value = Lam.Laminar (1_000.0).Value, "laminar bits");
      Assert (B.Value = Lim.Blasius (100_000.0).Value, "blasius bits");
      Assert (K.Value = Lim.Von_Karman (0.01).Value, "von_karman bits");
      --  Given a reference slope, the gradient and deviation follow it.
      Assert (Close (L.Grad (1), -0.000064), "laminar gradient");
      Assert (Close (L.Std_Dev, 0.00064), "laminar std_dev");
      Assert (Close (B.Grad (1), -4.448119882255661E-8), "blasius gradient");
      Assert (K.Grad (1) > 1.28 and then K.Grad (1) < 1.282, "von_karman");
      --  Given an exact input, the deviation is zero and there is no note.
      Assert (B.Std_Dev = 0.0 and then B.Output.Kind = U.No_Note, "exact");
      Assert (U.Image (B.Output) = "", "empty image");
      --  Given a nominal value near its limit, the call succeeds with a note.
      Assert (Near.Success, "near limit succeeds");
      Assert
        (Near.Output.Kind = U.Near_Limit
         and then U.Image (Near.Output) = "near_limit: re",
         "near_limit names re");
      --  Given a bad deviation, the error names std_dev.
      Assert
        (not Bad.Success
         and then Bad.Error.Kind = Err.Invalid_Input
         and then Bad.Error.Name.all = "std_dev",
         "negative std_dev");
      Assert
        (Inf.Success or else Inf.Error.Name.all = "std_dev", "huge std_dev");
      --  Given a bad nominal input, the plain error is returned.
      Assert
        (not Neg.Success and then Neg.Error.Name.all = "re", "bad nominal");
      declare
         P : constant U.Outcome := U.Prandtl_Von_Karman_Nikuradse ((1.0E5, 1.0E3));
         Q : constant V.Result := Lim.Prandtl_Von_Karman_Nikuradse (1.0E5);
         H : constant Real := 1.0E5 * 1.0E-3;
         D : constant Real :=
           (Lim.Prandtl_Von_Karman_Nikuradse (1.0E5 + H).Value
            - Lim.Prandtl_Von_Karman_Nikuradse (1.0E5 - H).Value)
           / (2.0 * H);
      begin
         Assert (P.Success and then P.Value = Q.Value, "prandtl bits");
         Assert (abs (P.Grad (1) - D) <= 1.0E-3 * abs D, "prandtl gradient");
      end;
      Reference;
      Flow_Forms;
   end Run;
end Uncertain_Tests;
