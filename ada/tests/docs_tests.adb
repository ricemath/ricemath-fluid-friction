with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Pipe_Example;

package body Docs_Tests is
   use Ada.Strings.Fixed;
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

   function Block (Doc, Marker, Language : String) return String is
      Start       : constant Natural :=
        Index (Doc, "<!-- ada-example-" & Marker & " -->");
      Fence       : constant String := "```" & Language & ASCII.LF;
      First, Last : Natural;
   begin
      Assert (Start > 0, "missing example " & Marker);
      First := Index (Doc, Fence, Start);
      Assert (First > 0, "missing example fence " & Marker);
      First := First + Fence'Length;
      Last := Index (Doc, "```", First);
      Assert (Last > 0, "unclosed example " & Marker);
      return Doc (First .. Last - 1);
   end Block;

   function Difference (Got, Want, Label : String) return String is
      G      : Positive := Got'First;
      W      : Positive := Want'First;
      Line   : Positive := 1;
      GE, WE : Natural;
   begin
      while G <= Got'Last or else W <= Want'Last loop
         GE := Index (Got, "" & ASCII.LF, G);
         WE := Index (Want, "" & ASCII.LF, W);
         if GE = 0 then
            GE := Got'Last + 1;
         end if;
         if WE = 0 then
            WE := Want'Last + 1;
         end if;
         if Got (G .. GE - 1) /= Want (W .. WE - 1) then
            return
              Label
              & " line"
              & Positive'Image (Line)
              & ": document has ["
              & Got (G .. GE - 1)
              & "], example has ["
              & Want (W .. WE - 1)
              & "]";
         end if;
         G := GE + 1;
         W := WE + 1;
         Line := Line + 1;
      end loop;
      return "";
   end Difference;

   procedure Check_Output (Doc : String) is
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/example-output.txt";
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Set_Output (File);
      Pipe_Example;
      Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
      Ada.Text_IO.Close (File);
      declare
         Want    : constant String := Read (Path);
         Got     : constant String := Block (Doc, "output", "text");
         Changed : String := Got;
         Line    : Positive := 1;
      begin
         Assert
           (Difference (Got, Want, "output") = "",
            Difference (Got, Want, "output"));
         --  Given a change to any output line, name that line in the failure.
         for I in Got'Range loop
            if I = Got'First or else Got (I - 1) = ASCII.LF then
               Changed := Got;
               Changed (I) := '#';
               Assert
                 (Index
                    (Difference (Changed, Want, "output"),
                     "output line" & Positive'Image (Line) & ":")
                  = 1,
                  "changed output line must fail and name its line");
               Line := Line + 1;
            end if;
         end loop;
      end;
   exception
      when others =>
         Ada.Text_IO.Set_Output (Ada.Text_IO.Standard_Output);
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Check_Output;

   procedure Check_Spec (Path, Doc : String) is
      Spec        : constant String := Read (Path);
      Cursor      : Natural := Index (Spec, "package Ricemath_Fluid_Friction");
      First, Last : Natural;
   begin
      loop
         First := Index (Spec, "function ", Cursor);
         exit when First = 0;
         First := First + 9;
         Last := First;
         while Spec (Last) not in ' ' | '(' | ASCII.LF loop
            Last := Last + 1;
         end loop;
         declare
            Name    : constant String := Spec (First .. Last - 1);
            Heading : constant String := "### " & Name & ASCII.LF;
            Start   : constant Natural := Index (Doc, Heading);
            Stop    : constant Natural :=
              Index (Doc, ASCII.LF & "### ", Start + 1);
            Section : constant String :=
              Doc
                (Natural'Max (1, Start)
                 .. (if Stop = 0 then Doc'Last else Stop));
         begin
            Assert
              (Index (Doc, Heading) > 0,
               Path & ": undocumented function " & Name);
            if Index (Path, "-generic_") > 0 and then Name /= "Name" then
               Assert
                 (Index (Section, "**Call:**") > 0
                  and then Index (Section, "**Inputs and units:**") > 0
                  and then Index (Section, "**Result:**") > 0
                  and then Index (Section, "**Errors:**") > 0
                  and then Index (Section, "**Example:**") > 0,
                  Name
                  & ": section needs call, units, result, errors and example");
            end if;
         end;
         Cursor := Last;
      end loop;
   end Check_Spec;

   procedure Check_Coverage (Doc : String) is
      use Ada.Directories;
      Search     : Search_Type;
      Entry_Info : Directory_Entry_Type;
   begin
      Start_Search
        (Search, "ada/src", "*.ads", [Ordinary_File => True, others => False]);
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Entry_Info);
         Check_Spec (Full_Name (Entry_Info), Doc);
      end loop;
      End_Search (Search);
   end Check_Coverage;

   procedure Check_Metadata is
      Toml  : constant String := Read ("ada/alire.toml");
      procedure Has (Line : String) is
      begin
         Assert
           (Index (ASCII.LF & Toml, ASCII.LF & Line & ASCII.LF) > 0,
            "Alire metadata: " & Line);
      end Has;
      Key   : constant String := "description = " & '"';
      First : constant Natural := Index (Toml, Key) + Key'Length;
      Last  : constant Natural := Index (Toml, "" & '"', First);
   begin
      Assert
        (Index (Toml, Key) > 0 and then Last > First,
         "Alire description is a nonempty quoted line");
      Assert
        (Last - First <= 72
         and then Index (Toml (First .. Last), "" & ASCII.LF) = 0,
         "Alire description must fit on one line of at most 72 characters");
      Has ("website = ""https://ricemath.com/fluidfriction""");
      Has ("authors = [""Kevin J. Rice""]");
      Has ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]");
      Has ("maintainers-logins = [""justanyone""]");
      Has ("licenses = ""MIT OR Apache-2.0""");
      Has ("long-description = " & '"' & '"' & '"');
      Assert (Index (Toml, "tags = [" & '"') > 0, "Alire tags");
      Assert
        (Index (Toml, "Colebrook") > 0
         and then Index (Toml, "Clamond") > 0
         and then Index (Toml, "pressure drop") > 0,
         "Alire long description explains the main functions");
   end Check_Metadata;

   procedure Run is
      Doc    : constant String := Read ("docs/ada.md");
      Source : constant String := Read ("ada/examples/pipe_example.adb");
      Code   : constant String := Block (Doc, "source", "ada");
   begin
      Assert (Index (Doc, "<!-- user-page -->") > 0, "user page");
      Assert
        (Difference (Code, Source, "source") = "",
         Difference (Code, Source, "source"));
      Assert
        (Difference (Code & "changed", Source, "source") /= "",
         "changed source fails");
      Check_Output (Doc);
      Check_Coverage (Doc);
      Check_Metadata;
   end Run;
end Docs_Tests;
