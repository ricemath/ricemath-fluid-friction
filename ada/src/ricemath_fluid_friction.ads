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

      function Message (E : Error) return String;
      --  The Rust Display text: "invalid input <name>: <reason>" or
      --  "no value: <reason>".
   end Errors;

   --  Public constants for one float type. Later rows add the functions.
   generic
      type Real is digits <>;
   package Generic_Values with
       SPARK_Mode => Off  --  Float arithmetic is not proved.
   is
      Laminar_Transition_Pipe : constant Real :=
        Real (Ricemath_Fluid_Friction.Laminar_Transition_Pipe);
   end Generic_Values;

   package Float_Values is new Generic_Values (Float);
   package Long_Float_Values is new Generic_Values (Long_Float);

end Ricemath_Fluid_Friction;
