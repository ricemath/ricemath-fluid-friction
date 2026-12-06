/* The 34 friction-factor methods of the XLL: one X(...) row per method, in the order of the
ids RM_FRICTION_METHOD_*. X(c name after rm_friction_, argument shape RE|ED|BOTH, Excel id,
help text, help of re, help of ed). A method is named only here. */
#ifndef UDF_METHODS_H
#define UDF_METHODS_H

#define UDF_METHOD_COUNT 34

#define UDF_METHODS(X) \
  X(laminar, RE, "LAMINAR", "Darcy friction factor of laminar flow, 64 / Re", "Re (-), finite and positive", "-") \
  X(colebrook, BOTH, "COLEBROOK", "Darcy friction factor with the Colebrook equation, solved exactly", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative below 3.7") \
  X(clamond, BOTH, "CLAMOND", "Darcy friction factor with the Clamond two-step solution of Colebrook", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(blasius, RE, "BLASIUS", "Darcy friction factor with the Blasius smooth-pipe correlation", "Re (-), finite and positive; no stated range", "-") \
  X(prandtl_von_karman_nikuradse, RE, "PRANDTL_VON_KARMAN_NIKURADSE", "Darcy friction factor with the Prandtl-von Karman-Nikuradse smooth-pipe correlation", "Re (-), finite and positive; no stated range", "-") \
  X(von_karman, ED, "VON_KARMAN", "Darcy friction factor with the von Karman rough-pipe correlation", "-", "e/D (-), finite and nonnegative; no stated range") \
  X(moody, BOTH, "MOODY", "Darcy friction factor with the Moody correlation", "Re (-), stated range 4000 to 1e8", "e/D (-), stated range 0 to below 0.01") \
  X(alshul_1952, BOTH, "ALSHUL_1952", "Darcy friction factor with the Alshul (1952) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(wood_1966, BOTH, "WOOD_1966", "Darcy friction factor with the Wood (1966) correlation", "Re (-), stated range 4000 to 5e7", "e/D (-), stated range 1e-5 to 0.04") \
  X(churchill_1973, BOTH, "CHURCHILL_1973", "Darcy friction factor with the Churchill (1973) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(eck_1973, BOTH, "ECK_1973", "Darcy friction factor with the Eck (1973) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(jain_1976, BOTH, "JAIN_1976", "Darcy friction factor with the Jain (1976) correlation", "Re (-), stated range 5e3 to 1e7", "e/D (-), stated range 4e-5 to 5e-2") \
  X(swamee_jain_1976, BOTH, "SWAMEE_JAIN_1976", "Darcy friction factor with the Swamee-Jain (1976) correlation", "Re (-), stated range 5e3 to 1e8", "e/D (-), stated range 1e-6 to 5e-2") \
  X(churchill_1977, BOTH, "CHURCHILL_1977", "Darcy friction factor with the Churchill (1977) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(chen_1979, BOTH, "CHEN_1979", "Darcy friction factor with the Chen (1979) correlation", "Re (-), stated range 4e3 to 4e8", "e/D (-), stated range 1e-7 to 5e-2") \
  X(round_1980, BOTH, "ROUND_1980", "Darcy friction factor with the Round (1980) correlation", "Re (-), stated range 4e3 to 4e8", "e/D (-), stated range 0 to 5e-2") \
  X(shacham_1980, BOTH, "SHACHAM_1980", "Darcy friction factor with the Shacham (1980) correlation", "Re (-), stated range 4e3 to 4e8", "e/D (-), finite and nonnegative; no stated range") \
  X(barr_1981, BOTH, "BARR_1981", "Darcy friction factor with the Barr (1981) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(zigrang_sylvester_1, BOTH, "ZIGRANG_SYLVESTER_1", "Darcy friction factor with the first Zigrang-Sylvester (1982) approximation", "Re (-), stated range 4e3 to 1e8", "e/D (-), stated range 4e-5 to 5e-2") \
  X(zigrang_sylvester_2, BOTH, "ZIGRANG_SYLVESTER_2", "Darcy friction factor with the second Zigrang-Sylvester (1982) approximation", "Re (-), stated range 4e3 to 1e8", "e/D (-), stated range 4e-5 to 5e-2") \
  X(haaland, BOTH, "HAALAND", "Darcy friction factor with the Haaland (1983) correlation", "Re (-), stated range 4e3 to 1e8", "e/D (-), stated range 1e-6 to 5e-2") \
  X(serghides_1, BOTH, "SERGHIDES_1", "Darcy friction factor with the first Serghides correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(serghides_2, BOTH, "SERGHIDES_2", "Darcy friction factor with the second Serghides correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(tsal_1989, BOTH, "TSAL_1989", "Darcy friction factor with the Tsal (1989) correlation", "Re (-), stated range 4e3 to 1e8", "e/D (-), stated range 0 to 5e-2") \
  X(manadilli_1997, BOTH, "MANADILLI_1997", "Darcy friction factor with the Manadilli (1997) correlation", "Re (-), stated range 5.245e3 to 1e8", "e/D (-), stated range 0 to 5e-2") \
  X(romeo_2002, BOTH, "ROMEO_2002", "Darcy friction factor with the Romeo (2002) correlation", "Re (-), stated range 3e3 to 1.5e8", "e/D (-), stated range 0 to 5e-2") \
  X(sonnad_goudar_2006, BOTH, "SONNAD_GOUDAR_2006", "Darcy friction factor with the Sonnad-Goudar (2006) correlation", "Re (-), stated range 4e3 to 1e8", "e/D (-), stated range 1e-6 to 5e-2") \
  X(rao_kumar_2007, BOTH, "RAO_KUMAR_2007", "Darcy friction factor with the Rao-Kumar (2007) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(buzzelli_2008, BOTH, "BUZZELLI_2008", "Darcy friction factor with the Buzzelli (2008) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(avci_karagoz_2009, BOTH, "AVCI_KARAGOZ_2009", "Darcy friction factor with the Avci-Karagoz (2009) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(papaevangelo_2010, BOTH, "PAPAEVANGELO_2010", "Darcy friction factor with the Papaevangelo (2010) correlation", "Re (-), stated range 1e4 to 1e7", "e/D (-), stated range 1e-5 to 1e-3") \
  X(brkic_2011_1, BOTH, "BRKIC_2011_1", "Darcy friction factor with the first Brkic (2011) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(brkic_2011_2, BOTH, "BRKIC_2011_2", "Darcy friction factor with the second Brkic (2011) correlation", "Re (-), finite and positive; no stated range", "e/D (-), finite and nonnegative; no stated range") \
  X(fang_2011, BOTH, "FANG_2011", "Darcy friction factor with the Fang (2011) correlation", "Re (-), stated range 3e3 to 1e8", "e/D (-), stated range 0 to 5e-2")

#endif
