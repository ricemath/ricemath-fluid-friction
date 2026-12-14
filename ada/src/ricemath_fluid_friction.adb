package body Ricemath_Fluid_Friction
  with SPARK_Mode => Off  --  Image attributes of integers are not proved.
is

   function Img (N : Natural) return String is
      S : constant String := Natural'Image (N);
   begin
      return S (S'First + 1 .. S'Last);
   end Img;

   function Message (E : Batch_Error) return String is
   begin
      return "length mismatch: expected " & Img (E.Expected)
        & ", found " & Img (E.Found);
   end Message;

end Ricemath_Fluid_Friction;
