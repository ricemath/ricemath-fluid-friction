generic
   type Real is digits <>;
package Explicit_Tests with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   procedure Run;
end Explicit_Tests;
