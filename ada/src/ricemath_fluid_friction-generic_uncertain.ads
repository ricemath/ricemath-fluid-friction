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

   --  Two inputs (Re, Ed) with a correlation coefficient Rho between them
   --  (0 = independent, -1 .. 1). Grad holds d/dRe and d/dEd.
   --  The gradient is found by Richardson extrapolation of central
   --  differences of the plain call, not by exact derivatives.
   type Outcome_2 (Success : Boolean := True) is record
      case Success is
         when True =>
            Value   : Number;
            Std_Dev : Number;
            Grad    : Gradient (1 .. 2);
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
   function Alshul_1952
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Alshul_1952.

   function Avci_Karagoz_2009
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Avci_Karagoz_2009.

   function Barr_1981
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Barr_1981.

   function Brkic_2011_1
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Brkic_2011_1.

   function Brkic_2011_2
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Brkic_2011_2.

   function Buzzelli_2008
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Buzzelli_2008.

   function Chen_1979
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Chen_1979.

   function Churchill_1973
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Churchill_1973.

   function Churchill_1977
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Churchill_1977.

   function Clamond (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Clamond.

   function Colebrook
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Colebrook.

   function Eck_1973 (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Eck_1973.

   function Fang_2011
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Fang_2011.

   function Haaland (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Haaland.

   function Jain_1976
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Jain_1976.
   function Manadilli_1997
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Manadilli_1997.

   function Moody
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Moody.

   function Papaevangelo_2010
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Papaevangelo_2010.

   function Rao_Kumar_2007
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Rao_Kumar_2007.

   function Romeo_2002
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Romeo_2002.

   function Round_1980
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Round_1980.

   function Serghides_1
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Serghides_1.

   function Serghides_2
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Serghides_2.

   function Shacham_1980
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Shacham_1980.

   function Sonnad_Goudar_2006
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Sonnad_Goudar_2006.

   function Swamee_Jain_1976
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Swamee_Jain_1976.

   function Tsal_1989
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Tsal_1989.

   function Wood_1966
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Wood_1966.

   function Zigrang_Sylvester_1
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Zigrang_Sylvester_1.

   function Zigrang_Sylvester_2
     (Re, Ed : Measured; Rho : Number := 0.0) return Outcome_2;
   --  Same value bits as the plain Zigrang_Sylvester_2.

   function Prandtl_Von_Karman_Nikuradse (Re : Measured) return Outcome;
   --  Same value bits as the plain function;
   --  d fd/d Re = -2 fd/(Re (1 + W)), W = ln(10)/(2 sqrt(fd)).
end Ricemath_Fluid_Friction.Generic_Uncertain;
