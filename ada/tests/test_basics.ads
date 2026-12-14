with AUnit.Simple_Test_Cases;
package Test_Basics is
   type Basics_Test is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding function Name (T : Basics_Test) return AUnit.Message_String;
   overriding procedure Run_Test (T : in out Basics_Test);
end Test_Basics;
