--  Measured inputs for the duct, pressure and dispatch functions: same
--  names as the plain functions, one Measured per real argument, an optional
--  correlation, and the gradient. Formulas: src/duct_laminar.rs,
--  src/pressure.rs, src/dispatch.rs. The plain calls do not change.

with Ricemath_Fluid_Friction.Generic_Uncertain;

generic
   with package Values is new Generic_Values (<>);
   with package U is new Ricemath_Fluid_Friction.Generic_Uncertain (Values);
   with
     function Evaluate
       (Choice : Method; Re, Ed : Values.Number) return Values.Result;
package Ricemath_Fluid_Friction.Generic_Uncertain_Flow with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   subtype Number is Values.Number;

   --  Correlation matrix of N inputs, row by row. A matrix with no element
   --  (the default) means independent inputs. Else it must be N by N with
   --  a diagonal of 1, symmetric, and finite values in -1 .. 1.
   type Matrix is array (Positive range <>, Positive range <>) of Number;
   Independent : constant Matrix (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];

   type Outcome_5 (Success : Boolean := True) is record
      case Success is
         when True =>
            Value   : Number;
            Std_Dev : Number;
            Grad    : U.Gradient (1 .. 5);
            Output  : U.Note;

         when False =>
            Error : Errors.Error;
      end case;
   end record;

   type Outcome_6 (Success : Boolean := True) is record
      case Success is
         when True =>
            Value   : Number;
            Std_Dev : Number;
            Grad    : U.Gradient (1 .. 6);
            Output  : U.Note;

         when False =>
            Error : Errors.Error;
      end case;
   end record;

   function Rectangular_Hydraulic_Diameter
     (Width, Height : U.Measured; Rho : Number := 0.0) return U.Outcome_2;
   --  Same value bits as the plain function. Grad: 2 h**2/(w+h)**2 and
   --  2 w**2/(w+h)**2. Near_Limit "width" when |w-h| is within 2 standard
   --  deviations of the difference (both branches have the same slope), or
   --  an input is within 2 standard deviations of 0.

   function Annular_Hydraulic_Diameter
     (Inner_Radius, Outer_Radius : U.Measured; Rho : Number := 0.0)
      return U.Outcome_2;
   --  Same value bits as the plain function. Grad: -2 and 2. Near_Limit
   --  names an input within 2 standard deviations of its range, or
   --  "inner_radius" when the gap may reach 0.

   function Rectangular_Laminar_Product
     (Aspect_Ratio : U.Measured) return U.Outcome;
   --  Same value bits as the plain function. The gradient is found by
   --  Richardson extrapolation of the plain call (one-sided near 1).
   --  Near_Limit "aspect_ratio" when the input is within 2 standard
   --  deviations of 0 or 1.

   function Annular_Laminar_Product
     (Radius_Ratio : U.Measured) return U.Outcome;
   --  Same value bits as the plain function. Gradient as above. Near_Limit
   --  "radius_ratio" within 2 standard deviations of 0 or 1, or of the
   --  seam of the two series at 1/3 (both sides have the same slope).

   function Darcy_Weisbach
     (Fd, L, D, Rho, V : U.Measured; Corr : Matrix := Independent)
      return Outcome_5;
   --  Same value bits as the plain function. Inputs in the order
   --  fd, l, d, rho, v. Variance g^T S R S g with the full gradient.

   function One_Phase_Dp
     (M, Rho, Mu, D, Roughness, L : U.Measured; Corr : Matrix := Independent)
      return Outcome_6;
   --  Same value bits as the plain function; inputs in the plain order.
   --  Near Re = 2040 (derived Reynolds number within 2 standard deviations):
   --  Near_Limit "m" when both sides agree, else Unavailable.

   function Friction_Factor_With
     (Choice : Method; Re, Ed : U.Measured; Rho : Number := 0.0)
      return U.Outcome_2;
   --  Same value bits as the plain function; 64/Re below Re = 2040.
   --  Near Re = 2040 the seam rule of the Rust core applies: Near_Limit "re"
   --  when both sides agree, else Unavailable.

   function Friction_Factor
     (Re, Ed : U.Measured; Rho : Number := 0.0) return U.Outcome_2;
   --  Friction_Factor_With (Clamond, Re, Ed, Rho).
end Ricemath_Fluid_Friction.Generic_Uncertain_Flow;
