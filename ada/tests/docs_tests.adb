with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;

package body Docs_Tests is
   use Ada.Strings.Unbounded;
   use AUnit.Assertions;

   function Read (Path : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Text, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Text);
   end Read;

   procedure Run is
      Doc : constant String := Read ("docs/ada.md");
   begin
      Assert (Ada.Strings.Fixed.Index (Doc, "<!-- user-page -->") > 0, "user page");
   end Run;
end Docs_Tests;
