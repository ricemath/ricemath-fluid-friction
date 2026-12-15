generic
   type Real is digits <>;
   with function Ln (X : Real) return Real;
   with function Exp (X : Real) return Real;
   with function Ln_1p (X : Real) return Real;
package Colebrook_Dispatch_Tests is
   procedure Run;
end Colebrook_Dispatch_Tests;
