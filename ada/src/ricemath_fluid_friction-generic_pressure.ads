--  Single-phase pressure drop; formulas: src/pressure.rs.

generic
   with package Values is new Generic_Values (<>);
   with function Friction_Factor (Re, Ed : Values.Number) return Values.Result;
   --  Supply Generic_Dispatch.Friction_Factor for the default pipe law.
package Ricemath_Fluid_Friction.Generic_Pressure with
    SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   function Darcy_Weisbach
     (Fd, L, D, Rho, V : Values.Number) return Values.Result;
   --  dp = fd*l/d*rho*v*v/2 in Pa. fd is the dimensionless Darcy factor.
   --  L and D use m, Rho uses kg/m3, and V uses m/s.
   --  Invalid_Input: check finite positive Fd, L, D, Rho, then finite V >= 0.
   --  No_Value: the result is not positive and finite, including V = 0.

   function One_Phase_Dp
     (M, Rho, Mu, D, Roughness, L : Values.Number) return Values.Result;
   --  v=m/(pi/4*d*d*rho), Re=rho*v*d/mu, fd=Friction_Factor(Re,roughness/d).
   --  Returns Darcy_Weisbach(fd,l,d,rho,v) in Pa. M uses kg/s, Mu uses Pa s;
   --  Rho uses kg/m3; D, Roughness and L use m.
   --  Invalid_Input: finite positive M, Rho, Mu, D, then finite Roughness >= 0,
   --  then finite positive L. Propagates derived-input and No_Value errors.
end Ricemath_Fluid_Friction.Generic_Pressure;
