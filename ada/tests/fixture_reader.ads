--  Test code: reader for the .tsv files of tests/fixtures/.
--  Rules as in the Go reader: a line that starts with '#' and a blank line
--  are skipped; the first other line names the columns; each later line is
--  one row with one field per column. An error is a value that names the line.

with Ada.Strings.Unbounded;

package Fixture_Reader is

   type Status_Kind is (Ok, Cannot_Open, No_Column_Line, Bad_Row);

   type Result is record
      Status : Status_Kind := Ok;
      Rows   : Natural := 0;
      Line   : Natural := 0;
      --  The 1-based line number of the first bad row.
      Fields : Natural := 0;
      --  The number of columns of the column line.
   end record;

   function Read_Count (Path : String) return Result;
   --  Reads Path and counts the data rows.

   function Message (R : Result) return String;
   --  The error text. It names the line of a bad row.

   function To_Real (Field : String; Present : out Boolean) return Long_Float;
   --  A field as a number. "-" is absent data (Present is False).
   --  Accepts nan, inf, -inf and +inf in any case.

   function Field
     (Line : String; Index : Positive)
      return Ada.Strings.Unbounded.Unbounded_String;
   --  The Index-th tab-separated field of Line (empty when absent).

end Fixture_Reader;
