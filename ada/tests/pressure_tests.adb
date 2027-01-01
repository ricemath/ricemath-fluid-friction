with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Fluid_Friction.Generic_Dispatch;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Generic_Limits;
with Ricemath_Fluid_Friction.Generic_Pressure;

package body Pressure_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames RFF.Errors;
   package V is new RFF.Generic_Values (Real);
   package Lam is new RFF.Generic_Laminar (V);
   package Lim is new RFF.Generic_Limits (V);
   use AUnit.Assertions;
   use Ada.Strings.Unbounded;
   use type RFF.Method;
   use type Err.Error_Kind;
   function Evaluate (M : RFF.Method; Re, Ed : Real) return V.Result
   is (if M = RFF.Laminar then Lam.Laminar (Re) else Lim.Clamond (Re, Ed));
   package Dispatch is new RFF.Generic_Dispatch (V, Evaluate);
   package Pressure is new RFF.Generic_Pressure (V, Dispatch.Friction_Factor);
   type Numbers is array (Positive range <>) of Real;
   function F (Line : String; I : Positive) return String
   is (To_String (Fixture_Reader.Field (Line, I)));
   function Number (Text : String) return Long_Float is
      Present : Boolean;
   begin
      return Fixture_Reader.To_Real (Text, Present);
   end Number;
   function N (Line : String; I : Positive) return Long_Float
   is (Number (F (Line, I)));
   procedure Check_Value (R : V.Result; Line : String) is
      O    : constant Long_Float := N (Line, 10);
      K    : constant Long_Float := N (Line, 13);
      Eps  : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Y, X : Long_Float;
   begin
      Assert (R.Success, "pressure fixture result " & Line);
      Y := Long_Float (R.Value);
      Assert (abs (Y - O) <= K * Eps * abs O, "route O " & Line);
      if F (Line, 12) /= "-" then
         X := N (Line, 12);
         Assert
           (abs (Y - X) <= K * Eps * abs X + abs (X - O), "route X " & Line);
      end if;
   end Check_Value;
   procedure Replay is
      use Ada.Text_IO;
      File : File_Type;
      Rows : Natural := 0;
   begin
      Open
        (File,
         In_File,
         "tests/fixtures/"
         & (if Real'Size = 32 then "pressure_f32.tsv" else "pressure.tsv"));
      while not End_Of_File (File) loop
         declare
            Line : constant String := Get_Line (File);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then F (Line, 1) /= "m"
            then
               Check_Value
                 (Pressure.One_Phase_Dp
                    (Real (N (Line, 1)),
                     Real (N (Line, 2)),
                     Real (N (Line, 3)),
                     Real (N (Line, 4)),
                     Real (N (Line, 5)),
                     Real (N (Line, 6))),
                  Line);
               Check_Value
                 (Pressure.Darcy_Weisbach
                    (Real (N (Line, 9)),
                     Real (N (Line, 6)),
                     Real (N (Line, 4)),
                     Real (N (Line, 2)),
                     Real (N (Line, 7))),
                  Line);
               declare
                  R   : constant Pressure.Pipe_Result :=
                    Pressure.Pipe_Pressure_Drop
                      (Real (N (Line, 1) / N (Line, 2)),
                       Real (N (Line, 2)),
                       Real (N (Line, 3)),
                       Real (N (Line, 4)),
                       Real (N (Line, 5)),
                       Real (N (Line, 6)),
                       1.0);
                  Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
               begin
                  Assert (R.Success, "whole pipe fixture success");
                  Assert
                    (R.Value.Head_Loss
                     = R.Value.Pressure_Drop / Real (N (Line, 2))
                     and then R.Value.Pressure_Gradient
                              = R.Value.Pressure_Drop / Real (N (Line, 6))
                     and then R.Value.Pumping_Power
                              = R.Value.Pressure_Drop
                                * Real (N (Line, 1) / N (Line, 2)),
                     "whole pipe derived fields");
                  Assert
                    (abs (Long_Float (R.Value.Pressure_Drop) - N (Line, 10))
                     <= 256.0 * Eps * abs N (Line, 10),
                     "whole pipe pressure replay");
                  Assert
                    (abs (Long_Float (R.Value.Velocity) - N (Line, 7))
                     <= 256.0 * Eps * abs N (Line, 7),
                     "whole pipe velocity replay");
               end;
               Rows := Rows + 1;
            end if;
         end;
      end loop;
      Close (File);
      Assert (Rows = 129, "pressure fixture count");
   end Replay;
   procedure Check_Error
     (R : V.Result; Name : String := ""; Nonnegative : Boolean := False) is
   begin
      Assert (not R.Success, "expected pressure error");
      Assert
        (R.Error.Kind = (if Name = "" then Err.No_Value else Err.Invalid_Input)
         and then (Name = "" or else R.Error.Name.all = Name)
         and then R.Error.Reason.all
                  = (if Name = ""
                     then Err.No_Factor
                     elsif Nonnegative
                     then Err.Non_Negative
                     else Err.Positive),
         "pressure error kind, input name and reason: " & Name);
   end Check_Error;
   function Call (A : Numbers; Darcy : Boolean) return V.Result
   is (if Darcy
       then Pressure.Darcy_Weisbach (A (1), A (2), A (3), A (4), A (5))
       else Pressure.One_Phase_Dp (A (1), A (2), A (3), A (4), A (5), A (6)));
   function Input_Name (I : Positive; Darcy : Boolean) return String
   is (if Darcy
       then
         (case I is
            when 1      => "fd",
            when 2      => "l",
            when 3      => "d",
            when 4      => "rho",
            when others => "v")
       else
         (case I is
            when 1      => "m",
            when 2      => "rho",
            when 3      => "mu",
            when 4      => "d",
            when 5      => "roughness",
            when others => "l"));
   procedure Bad_Inputs (Darcy : Boolean) is
      A   : Numbers (1 .. (if Darcy then 5 else 6));
      Bad : constant Numbers :=
        [0.0,
         -1.0,
         Real (Number ("nan")),
         Real (Number ("inf")),
         Real (Number ("-inf"))];
   begin
      for I in A'Range loop
         for B of Bad loop
            if not (I = 5 and then B = 0.0) then
               A := [others => 1.0];
               A (I) := B;
               Check_Error (Call (A, Darcy), Input_Name (I, Darcy), I = 5);
            end if;
         end loop;
         --  Given several invalid inputs, the first check must win.
         A := [others => -1.0];
         for J in 1 .. I - 1 loop
            A (J) := 1.0;
         end loop;
         Check_Error (Call (A, Darcy), Input_Name (I, Darcy), I = 5);
      end loop;
   end Bad_Inputs;
   procedure Run is
   begin
      --  Given each fixture, both functions meet its O and X bounds.
      Replay;
      declare
         R : constant Pressure.Pipe_Result :=
           Pressure.Pipe_Pressure_Drop (1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0);
      begin
         Assert
           (not R.Success and then R.Error.Name.all = "gravity",
            "whole pipe rejects zero gravity");
      end;
      --  Given invalid inputs, both precisions preserve Rust errors.
      Bad_Inputs (True);
      Bad_Inputs (False);
      Check_Error (Pressure.Darcy_Weisbach (1.0, 1.0, 1.0, 1.0, 0.0));
      Check_Error (Pressure.Darcy_Weisbach (Real'Last, 2.0, 1.0, 1.0, 1.0));
      Check_Error
        (Pressure.Darcy_Weisbach (Real'Succ (0.0), 0.5, 1.0, 1.0, 1.0));
      Check_Error
        (Pressure.One_Phase_Dp (Real'Last, 1.0, 1.0, 0.5, 0.0, 1.0), "re");
      Check_Error
        (Pressure.One_Phase_Dp (1.0, 1.0, 1.0, 0.5, Real'Last, 1.0),
         "ed",
         True);
   end Run;
end Pressure_Tests;
