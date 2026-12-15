with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Friction
  with SPARK_Mode => On
is

   package body Generic_Math
     with SPARK_Mode => Off  --  Elementary float functions are not proved.
   is
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      function Ln (X : Real) return Real
      is (Math.Log (X));
      function Exp (X : Real) return Real
      is (Math.Exp (X));
      function Ln_1p (X : Real) return Real is
         U : constant Real := 1.0 + X;
      begin
         if U = 1.0 then
            return X;
         end if;
         return Math.Log (U) * (X / (U - 1.0));
      end Ln_1p;
   end Generic_Math;

   function Img (N : Natural) return String
   with Post => Img'Result'Length <= Natural'Width;

   function Img (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Img;

   package body Errors
     with SPARK_Mode => Off  --  Same reason as the spec.
   is
      function Message (E : Error) return String is
      begin
         case E.Kind is
            when Invalid_Input =>
               return "invalid input " & E.Name.all & ": " & E.Reason.all;

            when No_Value      =>
               return "no value: " & E.Reason.all;
         end case;
      end Message;
   end Errors;

   function Message (E : Batch_Error) return String is
   begin
      return
        "length mismatch: expected "
        & Img (E.Expected)
        & ", found "
        & Img (E.Found);
   end Message;

end Ricemath_Fluid_Friction;
