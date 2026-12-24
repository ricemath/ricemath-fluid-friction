with AUnit.Assertions;
with Ricemath_Fluid_Friction.Generic_Laminar;
with Ricemath_Fluid_Friction.Generic_Limits;
with Ricemath_Fluid_Friction.Generic_Uncertain;

package body Uncertain_Tests is
   package RFF renames Ricemath_Fluid_Friction;
   package Err renames RFF.Errors;
   package V is new RFF.Generic_Values (Real);
   package Lam is new RFF.Generic_Laminar (V);
   package Lim is new RFF.Generic_Limits (V);
   package U is new RFF.Generic_Uncertain (V);
   use AUnit.Assertions;
   use type Real;
   use type U.Note_Kind;
   use type Err.Error_Kind;

   function Close (A, B : Real) return Boolean
   is (abs (A - B) <= 1.0E-5 * abs B + Real'Model_Small);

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
        (Inf.Success or else Inf.Error.Name.all = "std_dev",
         "huge std_dev");
      --  Given a bad nominal input, the plain error is returned.
      Assert
        (not Neg.Success and then Neg.Error.Name.all = "re", "bad nominal");
   end Run;
end Uncertain_Tests;
