package body Ricemath_Fluid_Friction
  with SPARK_Mode => On
is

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

   package body Generic_Values
     with SPARK_Mode => Off  --  Float arithmetic is not proved.
   is
      Re_Name : aliased constant String := "re";
      Ed_Name : aliased constant String := "ed";
      Positive : aliased constant String := "must be finite and greater than 0";
      Non_Negative : aliased constant String := "must be finite and at least 0";
      No_Factor : aliased constant String :=
        "the formula gives no positive finite value for these inputs";

      function Is_Finite (V : Real) return Boolean is
        (V >= Real'First and then V <= Real'Last);

      function No_Value (Reason : Errors.Text) return Result is
        ((Success => False, Error => (Kind => Errors.No_Value, Reason => Reason)));

      function Check_Inputs (Re, Ed : Real) return Result is
      begin
         if not Is_Finite (Re) or else Re <= 0.0 then
            return (Success => False,
                    Error => (Kind => Errors.Invalid_Input,
                              Name => Re_Name'Access, Reason => Positive'Access));
         elsif not Is_Finite (Ed) or else Ed < 0.0 then
            return (Success => False,
                    Error => (Kind => Errors.Invalid_Input,
                              Name => Ed_Name'Access, Reason => Non_Negative'Access));
         end if;
         return (Success => True, Value => 0.0);
      end Check_Inputs;

      function Checked_Value (V : Real) return Result is
      begin
         if Is_Finite (V) and then V > 0.0 then
            return (Success => True, Value => V);
         end if;
         return No_Value (No_Factor'Access);
      end Checked_Value;
   end Generic_Values;

end Ricemath_Fluid_Friction;
