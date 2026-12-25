>>SOURCE FORMAT FREE
identification division.
program-id. groups-example.
data division.
working-storage section.
copy RMFFCONS.
copy RMFFARGS.
01 shown-f   pic 9.99999999.
01 shown-n   pic 9(5).9999.
01 shown-st  pic 9(4).
01 w-a       comp-2.
01 w-b       comp-2.
01 w-c       comp-2.
01 w-d       comp-2.
01 w-e       comp-2.
procedure division.
main.
    *> Group: re and ed
    move 1.0E5 to w-re
    move 1.0E-4 to w-ed
    call static "rm_friction_clamond" using by value w-re w-ed
         by reference w-out returning st
    move st to shown-st
    compute shown-f rounded = w-out
    display "clamond status=" shown-st " f=" shown-f
    *> Group: re only
    move 1.0E3 to w-re
    call static "rm_friction_laminar" using by value w-re
         by reference w-out returning st
    move st to shown-st
    compute shown-f rounded = w-out
    display "laminar status=" shown-st " f=" shown-f
    *> Group: ed only
    call static "rm_friction_von_karman" using by value w-ed
         by reference w-out returning st
    move st to shown-st
    compute shown-f rounded = w-out
    display "von_karman status=" shown-st " f=" shown-f
    *> Group: dispatcher with a method number
    move 1.0E5 to w-re
    move RM-FRICTION-METHOD-HAALAND to w-method
    call static "rm_friction_friction_factor_with" using by value w-method
         w-re w-ed by reference w-out returning st
    move st to shown-st
    compute shown-f rounded = w-out
    display "friction_factor_with status=" shown-st " f=" shown-f
    *> Group: pressure drop
    move 0.02 to w-a
    move 100.0 to w-b
    move 0.1 to w-c
    move 1000.0 to w-d
    move 2.0 to w-e
    call static "rm_friction_darcy_weisbach" using by value w-a w-b w-c
         w-d w-e by reference w-out returning st
    move st to shown-st
    compute shown-n rounded = w-out
    display "darcy_weisbach status=" shown-st " dp=" shown-n " Pa"
    *> Group: laminar ducts
    move 0.5 to w-a
    call static "rm_friction_rectangular_laminar_product" using by value
         w-a by reference w-out returning st
    move st to shown-st
    compute shown-n rounded = w-out
    display "rectangular_laminar_product status=" shown-st " fRe=" shown-n
    move 2.0 to w-a
    move 1.0 to w-b
    call static "rm_friction_rectangular_hydraulic_diameter" using by value
         w-a w-b by reference w-out returning st
    move st to shown-st
    compute shown-n rounded = w-out
    display "rectangular_hydraulic_diameter status=" shown-st " dh=" shown-n
    stop run.
