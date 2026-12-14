with Test_Basics;
package body Fluid_Friction_Suite is
   Basics : aliased Test_Basics.Basics_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (Basics);
      return Result;
   end Suite;
end Fluid_Friction_Suite;
