package body Ricemath_Fluid_Friction.Generic_Dispatch
  with SPARK_Mode => Off  --  Float arithmetic is not proved.
is
   use type Values.Number;
   function Name (Choice : Method) return String is
   begin
      case Choice is
         when Laminar                      =>
            return "laminar";

         when Colebrook                    =>
            return "colebrook";

         when Clamond                      =>
            return "clamond";

         when Blasius                      =>
            return "blasius";

         when Prandtl_Von_Karman_Nikuradse =>
            return "prandtl_von_karman_nikuradse";

         when Von_Karman                   =>
            return "von_karman";

         when Moody                        =>
            return "moody";

         when Alshul_1952                  =>
            return "alshul_1952";

         when Wood_1966                    =>
            return "wood_1966";

         when Churchill_1973               =>
            return "churchill_1973";

         when Eck_1973                     =>
            return "eck_1973";

         when Jain_1976                    =>
            return "jain_1976";

         when Swamee_Jain_1976             =>
            return "swamee_jain_1976";

         when Churchill_1977               =>
            return "churchill_1977";

         when Chen_1979                    =>
            return "chen_1979";

         when Round_1980                   =>
            return "round_1980";

         when Shacham_1980                 =>
            return "shacham_1980";

         when Barr_1981                    =>
            return "barr_1981";

         when Zigrang_Sylvester_1          =>
            return "zigrang_sylvester_1";

         when Zigrang_Sylvester_2          =>
            return "zigrang_sylvester_2";

         when Haaland                      =>
            return "haaland";

         when Serghides_1                  =>
            return "serghides_1";

         when Serghides_2                  =>
            return "serghides_2";

         when Tsal_1989                    =>
            return "tsal_1989";

         when Manadilli_1997               =>
            return "manadilli_1997";

         when Romeo_2002                   =>
            return "romeo_2002";

         when Sonnad_Goudar_2006           =>
            return "sonnad_goudar_2006";

         when Rao_Kumar_2007               =>
            return "rao_kumar_2007";

         when Buzzelli_2008                =>
            return "buzzelli_2008";

         when Avci_Karagoz_2009            =>
            return "avci_karagoz_2009";

         when Papaevangelo_2010            =>
            return "papaevangelo_2010";

         when Brkic_2011_One               =>
            return "brkic_2011_1";

         when Brkic_2011_Two               =>
            return "brkic_2011_2";

         when Fang_2011                    =>
            return "fang_2011";
      end case;
   end Name;

   function Friction_Factor (Re, Ed : Values.Number) return Values.Result is
   begin
      return Friction_Factor_With (Clamond, Re, Ed);
   end Friction_Factor;

   function Friction_Factor_With
     (Choice : Method; Re, Ed : Values.Number) return Values.Result
   is
      Check : constant Values.Result := Values.Check_Inputs (Re, Ed);
   begin
      if not Check.Success then
         return Check;
      elsif Re < Values.Laminar_Transition_Pipe then
         return Evaluate (Laminar, Re, Ed);
      end if;
      return Evaluate (Choice, Re, Ed);
   end Friction_Factor_With;
end Ricemath_Fluid_Friction.Generic_Dispatch;
