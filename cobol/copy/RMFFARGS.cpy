*> Argument areas for the calls of capi/include/ricemath_fluid_friction.h.
*> The header has no struct. These items hold the arguments of its functions.
*> double is COMP-2, float is COMP-1, int32_t is PIC S9(9) COMP-5.
01 RM-FRICTION-ARGS.
   05 W-RE            COMP-2.
   05 W-ED            COMP-2.
   05 W-OUT           COMP-2.
   05 W-METHOD        PIC S9(9) COMP-5.
   05 ST              PIC S9(9) COMP-5.
01 RM-PRESSURE-ARGS.
   05 P-M             COMP-2.
   05 P-RHO           COMP-2.
   05 P-MU            COMP-2.
   05 P-D             COMP-2.
   05 P-ROUGHNESS     COMP-2.
   05 P-L             COMP-2.
   05 P-OUT           COMP-2.
*> A text that the C library returns (static, nul-terminated, never freed).
01 RM-TEXT-PTR        USAGE POINTER.
01 RM-TEXT            PIC X(64) BASED.
*> Argument areas for the -U entries (RMFFU.cpy). Arrays go by reference to the _propagate calls.
*> The note is kind + 256 * (input position + 1); kind 1 near_limit, 2 unavailable.
01 RM-UNCERTAIN-ARGS.
   05 U-X             COMP-2 OCCURS 8 TIMES.
   05 U-S             COMP-2 OCCURS 8 TIMES.
   05 U-C             COMP-2 OCCURS 64 TIMES.
   05 U-GRAD          COMP-2 OCCURS 8 TIMES.
   05 U-VALUE         COMP-2.
   05 U-STD           COMP-2.
   05 U-NOTE          PIC S9(9) COMP-5.
   05 U-NOTE-KIND     PIC S9(9) COMP-5.
   05 U-NOTE-INPUT    PIC S9(9) COMP-5.
   05 U-CORR-FLAG     PIC X VALUE 'N'.
   05 U-NOTE-TEXT     PIC X(64).
01 U-CORR-PTR         USAGE POINTER.
01 U-DETAIL           USAGE POINTER.
