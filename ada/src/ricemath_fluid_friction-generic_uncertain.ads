--  Measured inputs for the plain functions: same names, one Measured per
--  real argument. The plain calls do not change. Derivatives are written
--  in Ada; formulas: src/uncertain.rs. These functions have one input and
--  no seam, so the gradient has one element.

generic
   with package Values is new Generic_Values (<>);
package Ricemath_Fluid_Friction.Generic_Uncertain with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   subtype Number is Values.Number;

   --  A value with its standard deviation. Std_Dev = 0 is an exact input.
   type Measured is record
      Value   : Number;
      Std_Dev : Number := 0.0;
   end record;

   type Note_Kind is (No_Note, Near_Limit, Unavailable);

   --  The note of one output. Input names the input of a Near_Limit note.
   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Errors.Text := null;
   end record;

   function Image (N : Note) return String;
   --  "" for no note, "near_limit: <input>", or "unavailable".

   type Gradient is array (Positive range <>) of Number;

   --  Success: the plain value, its standard deviation, the partial
   --  derivatives in argument order, and the note. Failure: the error of
   --  the plain call, or Invalid_Input named std_dev for a bad deviation.
   type Outcome (Success : Boolean := True) is record
      case Success is
         when True =>
            Value   : Number;
            Std_Dev : Number;
            Grad    : Gradient (1 .. 1);
            Output  : Note;

         when False =>
            Error : Errors.Error;
      end case;
   end record;

   function Laminar (Re : Measured) return Outcome;
   --  Same value bits as the plain Laminar; d fd/d Re = -64/Re**2.

   function Blasius (Re : Measured) return Outcome;
   --  Same value bits as the plain Blasius; d fd/d Re = -fd/(4 Re).

   function Von_Karman (Ed : Measured) return Outcome;
   --  Same value bits as the plain Von_Karman;
   --  d fd/d Ed = -ln(10)**2/(2 ln(Ed/3.7)**3 Ed).
end Ricemath_Fluid_Friction.Generic_Uncertain;
