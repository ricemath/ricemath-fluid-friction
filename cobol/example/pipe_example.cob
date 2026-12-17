>>SOURCE FORMAT FREE
identification division.
program-id. pipe-example.
data division.
working-storage section.
copy RMFFCONS.
copy RMFFARGS.
01 shown-f   pic 9.99999999.
01 shown-dp  pic 9(4).9999.
01 shown-st  pic 9(4).
01 kind-of   pic s9(9) comp-5.
01 shown-kind pic 9.
procedure division.
main.
    move 1.0E5 to w-re
    move 1.0E-4 to w-ed
    call static "rm_friction_colebrook" using by value w-re w-ed
         by reference w-out returning st
    move st to shown-st
    compute shown-f rounded = w-out
    display "colebrook status=" shown-st " f=" shown-f
    call static "rm_friction_haaland" using by value w-re w-ed
         by reference w-out returning st
    move st to shown-st
    compute shown-f rounded = w-out
    display "haaland status=" shown-st " f=" shown-f
    move 10.0 to p-m
    move 1000.0 to p-rho
    move 1.0E-5 to p-mu
    move 0.1 to p-d
    move 0.0 to p-roughness
    move 1.0 to p-l
    call static "rm_friction_one_phase_dp" using by value p-m p-rho p-mu p-d
         p-roughness p-l by reference p-out returning st
    move st to shown-st
    compute shown-dp rounded = p-out
    display "one_phase_dp status=" shown-st " dp=" shown-dp " Pa"
    move -1.0 to w-re
    call static "rm_friction_colebrook" using by value w-re w-ed
         by reference w-out returning st
    move st to shown-st
    call static "rm_friction_status_kind" using by value st returning kind-of
    move kind-of to shown-kind
    display "bad input status=" shown-st " kind=" shown-kind
    stop run.
