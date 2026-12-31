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
*> Result record of rm_friction_pipe_pressure_drop (rm_pipe_pressure_drop): eight doubles, then the regime (int32_t) and 4 bytes of padding.
01 RM-PIPE-PRESSURE-DROP.
   05 PD-VELOCITY            COMP-2.
   05 PD-REYNOLDS            COMP-2.
   05 PD-RELATIVE-ROUGHNESS  COMP-2.
   05 PD-FRICTION-FACTOR     COMP-2.
   05 PD-PRESSURE-DROP       COMP-2.
   05 PD-HEAD-LOSS           COMP-2.
   05 PD-PRESSURE-GRADIENT   COMP-2.
   05 PD-PUMPING-POWER       COMP-2.
   05 PD-REGIME              PIC S9(9) COMP-5.
   05 FILLER                 PIC X(4).
01 PD-VOLUME-FLOW            COMP-2.
01 PD-GRAVITY                COMP-2.
