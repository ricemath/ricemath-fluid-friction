--  The Rust Error enum as a value with a discriminant.
package Ricemath_Fluid_Friction.Errors
  with SPARK_Mode => Off  --  Access to static texts is outside SPARK.
is
   type Text is access constant String;

   type Error_Kind is (Invalid_Input, No_Value);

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

end Ricemath_Fluid_Friction.Errors;
