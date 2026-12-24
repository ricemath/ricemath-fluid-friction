>>SOURCE FORMAT FREE
*> Uncertainty with the -U entries: the plain call first, then the same call with standard
*> deviations. After every call check the note fields (U-NOTE-KIND, U-NOTE-INPUT, U-NOTE-TEXT).
identification division.
program-id. uncertain-example.
data division.
working-storage section.
copy RMFFCONS.
copy RMFFARGS.
01 fn-name    pic x(64).
01 found-fn   pic x.
01 shown-f    pic 9.99999999.
01 shown-n    pic 9(4).
procedure division.
main.
    move 1.0E5 to w-re
    move 1.0E-4 to w-ed
    call static "rm_friction_colebrook" using by value w-re w-ed
         by reference w-out returning st
    compute shown-f rounded = w-out
    display "plain colebrook f=" shown-f
    move "colebrook-U" to fn-name
    move w-re to u-x (1)
    move w-ed to u-x (2)
    move 1.0E3 to u-s (1)
    move 1.0E-5 to u-s (2)
    perform call-u
    perform show-result
    *> Re = 100 with a deviation of 80: the interval leaves the range, so the note is near_limit.
    move 100.0 to u-x (1)
    move 80.0 to u-s (1)
    perform call-u
    perform show-result
    stop run.

call-u.
    copy RMFFU.
    continue.

show-result.
    move st to shown-n
    if st not = 0
        display "status=" shown-n
        exit paragraph
    end-if
    compute shown-f rounded = u-value
    display "colebrook-U f=" shown-f " note=" u-note-kind " input=" u-note-input
    compute shown-f rounded = u-std
    display "  std_dev=" shown-f
    if u-note-kind not = 0
        display "  note: " function trim(u-note-text) " (input " with no advancing
        evaluate u-note-input
            when 1 display "re)"
            when 2 display "ed)"
            when other display "none)"
        end-evaluate
    end-if.
