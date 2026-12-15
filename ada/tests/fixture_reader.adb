with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Interfaces;
with Ada.Unchecked_Conversion;

package body Fixture_Reader is

   use Ada.Strings.Unbounded;

   function To_Float is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   Tab : constant Character := Character'Val (9);

   function Count_Fields (Line : String) return Natural is
      N : Natural := 1;
   begin
      for C of Line loop
         if C = Tab then
            N := N + 1;
         end if;
      end loop;
      return N;
   end Count_Fields;

   function Field (Line : String; Index : Positive) return Unbounded_String is
      Start : Positive := Line'First;
      N     : Positive := 1;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            if N = Index then
               return To_Unbounded_String (Line (Start .. I - 1));
            end if;
            N := N + 1;
            Start := I + 1;
         end if;
      end loop;
      if N = Index then
         return To_Unbounded_String (Line (Start .. Line'Last));
      end if;
      return Null_Unbounded_String;
   end Field;

   function To_Real (Field : String; Present : out Boolean) return Long_Float
   is
      Low : constant String := Ada.Characters.Handling.To_Lower (Field);
   begin
      Present := Field /= "-";
      if not Present then
         return 0.0;
      elsif Low = "nan" then
         return To_Float (16#7FF8_0000_0000_0000#);
      elsif Low = "inf" or else Low = "+inf" or else Low = "infinity" then
         return To_Float (16#7FF0_0000_0000_0000#);
      elsif Low = "-inf" or else Low = "-infinity" then
         return To_Float (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   end To_Real;

   function Read_Count (Path : String) return Result is
      File   : Ada.Text_IO.File_Type;
      R      : Result;
      Number : Natural := 0;
      Header : Boolean := False;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            R.Status := Cannot_Open;
            return R;
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Raw  : constant String := Ada.Text_IO.Get_Line (File);
            Last : constant Natural :=
              (if Raw'Length > 0 and then Raw (Raw'Last) = ASCII.CR
               then Raw'Last - 1
               else Raw'Last);
            Line : constant String := Raw (Raw'First .. Last);
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) = '#' then
               null;
            elsif not Header then
               Header := True;
               R.Fields := Count_Fields (Line);
            elsif Count_Fields (Line) /= R.Fields then
               R.Status := Bad_Row;
               R.Line := Number;
               Ada.Text_IO.Close (File);
               return R;
            else
               R.Rows := R.Rows + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Header then
         R.Status := No_Column_Line;
      end if;
      return R;
   end Read_Count;

   function Message (R : Result) return String is
      function Img (N : Natural) return String
      is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));
   begin
      case R.Status is
         when Ok             =>
            return "ok";

         when Cannot_Open    =>
            return "cannot open fixture";

         when No_Column_Line =>
            return "no column line";

         when Bad_Row        =>
            return
              "line "
              & Img (R.Line)
              & ": row has a wrong number of fields,"
              & " want "
              & Img (R.Fields);
      end case;
   end Message;

end Fixture_Reader;
