--  Darcy friction factor correlations: Ada port of the Rust crate.
--  An error is a value, not an exception.

package Ricemath_Fluid_Friction
  with SPARK_Mode => On
is
   Version : constant String := "0.1.1";

   --  The Rust constant is an f64; the generic package builds Real from it.
   Laminar_Transition_Pipe : constant Long_Float := 2040.0;

   type Method is
     (Laminar,
      Colebrook,
      Clamond,
      Blasius,
      Prandtl_Von_Karman_Nikuradse,
      Von_Karman,
      Moody,
      Alshul_1952,
      Wood_1966,
      Churchill_1973,
      Eck_1973,
      Jain_1976,
      Swamee_Jain_1976,
      Churchill_1977,
      Chen_1979,
      Round_1980,
      Shacham_1980,
      Barr_1981,
      Zigrang_Sylvester_1,
      Zigrang_Sylvester_2,
      Haaland,
      Serghides_1,
      Serghides_2,
      Tsal_1989,
      Manadilli_1997,
      Romeo_2002,
      Sonnad_Goudar_2006,
      Rao_Kumar_2007,
      Buzzelli_2008,
      Avci_Karagoz_2009,
      Papaevangelo_2010,
      Brkic_2011_One,
      Brkic_2011_Two,
      Fang_2011);

   Method_Count : constant := 34;

   type Batch_Error_Kind is (Length_Mismatch);

   --  Rust BatchError::LengthMismatch { expected, found }.
   type Batch_Error (Kind : Batch_Error_Kind := Length_Mismatch) is record
      case Kind is
         when Length_Mismatch =>
            Expected : Natural;
            Found    : Natural;
      end case;
   end record;

   function Message (E : Batch_Error) return String;
   --  The Rust Display text: "length mismatch: expected N, found M".

   package Errors
     with SPARK_Mode => Off  --  Access to static texts is outside SPARK.
   is
      type Text is access constant String;

      type Error_Kind is (Invalid_Input, No_Value);

      --  The Rust Error enum as a value with a discriminant.
      type Error (Kind : Error_Kind := Invalid_Input) is record
         Reason : Text;
         case Kind is
            when Invalid_Input =>
               Name : Text;

            when No_Value =>
               null;
         end case;
      end record;

      Re_Name      : aliased constant String := "re";
      Ed_Name      : aliased constant String := "ed";
      Positive     : aliased constant String :=
        "must be finite and greater than 0";
      Non_Negative : aliased constant String :=
        "must be finite and at least 0";
      No_Factor    : aliased constant String :=
        "the formula gives no positive finite value for these inputs";
      function Message (E : Error) return String;
      --  The Rust Display text: "invalid input <name>: <reason>" or
      --  "no value: <reason>".
   end Errors;

   --  Shared values and error results for one float type.
   generic
      type Real is digits <>;
   package Generic_Values with
       SPARK_Mode => Off  --  Float arithmetic is not proved.
   is
      subtype Number is Real;
      type Result (Success : Boolean := True) is record
         case Success is
            when True =>
               Value : Real;

            when False =>
               Error : Errors.Error;
         end case;
      end record;

      function Is_Finite (V : Real) return Boolean
      is (V >= Real'First and then V <= Real'Last);
      --  True for finite dimensionless V. No errors.
      function No_Value (Reason : Errors.Text) return Result
      is ((Success => False,
           Error   => (Kind => Errors.No_Value, Reason => Reason)));
      --  Builds a No_Value error. No arithmetic, units, or input errors.
      function Invalid (Name, Reason : Errors.Text) return Result
      is ((Success => False,
           Error   =>
             (Kind => Errors.Invalid_Input, Name => Name, Reason => Reason)));
      --  Builds an Invalid_Input error. No arithmetic or units.
      function Check_Inputs (Re, Ed : Real) return Result
      is (if not Is_Finite (Re) or else Re <= 0.0
          then Invalid (Errors.Re_Name'Access, Errors.Positive'Access)
          elsif not Is_Finite (Ed) or else Ed < 0.0
          then Invalid (Errors.Ed_Name'Access, Errors.Non_Negative'Access)
          else (Success => True, Value => 0.0));
      --  Dimensionless inputs: finite Re > 0, then finite Ed >= 0.
      --  Returns Invalid_Input with the first bad input name, or success.
      function Checked_Value (V : Real) return Result
      is (if Is_Finite (V) and then V > 0.0
          then (Success => True, Value => V)
          else No_Value (Errors.No_Factor'Access));
      --  A dimensionless factor must be positive and finite, else No_Value.

      Laminar_Transition_Pipe : constant Real :=
        Real (Ricemath_Fluid_Friction.Laminar_Transition_Pipe);
   end Generic_Values;

   package Float_Values is new Generic_Values (Float);
   package Long_Float_Values is new Generic_Values (Long_Float);

   generic
      type Real is digits <>;
   package Generic_Math with
       SPARK_Mode => Off  --  Elementary float functions are not proved.
   is
      function Ln (X : Real) return Real;
      --  Natural logarithm of X > 0; no result error value is needed here.
      function Exp (X : Real) return Real;
      --  Exponential of X; no units or input errors.
      function Ln_1p (X : Real) return Real;
      --  ln(1+X), X > -1. Compensates for rounding in 1+X. No units.
   end Generic_Math;

private
   Colebrook_Overflow    : aliased constant String := "ed * re overflows";
   Colebrook_No_Solution : aliased constant String :=
     "the Colebrook equation has no solution (ed >= 3.7)";
end Ricemath_Fluid_Friction;
