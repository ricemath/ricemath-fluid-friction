package body Ricemath_Fluid_Friction
  with SPARK_Mode => On
is

   function Img (N : Natural) return String
   with Post => Img'Result'Length <= Natural'Width;

   function Img (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      goto Done;
      <<Done>>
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
