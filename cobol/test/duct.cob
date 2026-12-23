>>SOURCE FORMAT FREE
*> Replays tests/data/duct_laminar.tsv through the four duct functions of the C library,
*> and checks that bad input gives a status and leaves the result as it was.
*> Tolerance is the 64 eps relative rule of the table header. The folder of the fixtures
*> comes from RICEMATH_FIXTURES; the table is in the folder data/ next to it.
identification division.
program-id. duct.
environment division.
input-output section.
file-control.
    select table-in assign to dynamic path organization line sequential.
data division.
file section.
fd table-in.
01 table-rec pic x(2048).
working-storage section.
copy RMFFARGS.
01 fixture-dir      pic x(1000).
01 path             pic x(1100).
01 line-buf         pic x(2048).
01 fld-table.
   05 fld           pic x(80) occurs 6 times.
01 fn-name          pic x(64).
01 found-fn         pic x.
01 failures         pic 9(9) value 0.
01 rows             pic 9(9) value 0.
01 ws-i             pic 9(4).
01 end-flag         pic x value 'N'.
01 num-buf          pic x(90).
01 fmt-lf           pic x(4) value "%lf" & x"00".
01 num-val          comp-2.
01 w-o              comp-2.
01 w-eps            comp-2 value 2.220446049250313E-16.
01 sentinel         comp-2 value -7.0.
01 diff             comp-2.
01 tol              comp-2.
01 kind-of          pic s9(9) comp-5.

procedure division.
main.
    accept fixture-dir from environment "RICEMATH_FIXTURES"
    if fixture-dir = spaces
        move "tests/fixtures" to fixture-dir
    end-if
    move spaces to path
    string function trim(fixture-dir) "/../data/duct_laminar.tsv" delimited by size into path
    open input table-in
    perform until end-flag = 'Y'
        read table-in into line-buf
            at end move 'Y' to end-flag
            not at end perform duct-row
        end-read
    end-perform
    close table-in
    if rows < 50
        move "too few rows" to fn-name
        perform fail-check
    end-if
    perform check-rejections
    if failures > 0
        display "FAILED: " failures " checks"
        move 1 to return-code
        stop run
    end-if
    display "duct: " rows " rows replayed, all checks passed"
    move 0 to return-code
    stop run.

fail-check.
    add 1 to failures
    if failures <= 30
        display "FAIL: " function trim(fn-name) " " function trim(line-buf(1:100))
    end-if.

*> Convert fld(ws-i) to num-val.
parse-num.
    move 0 to num-val
    move spaces to num-buf
    string function trim(fld (ws-i)) x"00" delimited by size into num-buf
    call static "sscanf" using by reference num-buf by reference fmt-lf
         by reference num-val.

duct-row.
    if line-buf (1:1) = "#" or line-buf (1:8) = "function"
        exit paragraph
    end-if
    move spaces to fld-table
    unstring line-buf delimited by x"09" into fld (1) fld (2) fld (3) fld (4) fld (5)
    move fld (1) to fn-name
    add 1 to rows
    move 2 to ws-i perform parse-num move num-val to w-re
    move 3 to ws-i perform parse-num move num-val to w-ed
    move 4 to ws-i perform parse-num move num-val to w-o
    move sentinel to w-out
    copy RMFFDIR.
    if found-fn = 'N' or st not = 0
        perform fail-check
        exit paragraph
    end-if
    compute diff = function abs(w-out - w-o)
    compute tol = 64 * w-eps * function abs(w-o)
    if diff > tol perform fail-check end-if.

check-rejections.
    move "rejections" to fn-name
    move 2.0 to w-re move 1.0 to w-ed move sentinel to w-out
    call static "rm_friction_rectangular_laminar_product" using by value w-re
         by reference w-out returning st
    perform expect-rejected
    move -0.5 to w-re move sentinel to w-out
    call static "rm_friction_annular_laminar_product" using by value w-re
         by reference w-out returning st
    perform expect-rejected
    move -1.0 to w-re move 1.0 to w-ed move sentinel to w-out
    call static "rm_friction_rectangular_hydraulic_diameter" using by value w-re w-ed
         by reference w-out returning st
    perform expect-rejected
    move 2.0 to w-re move 1.0 to w-ed move sentinel to w-out
    call static "rm_friction_annular_hydraulic_diameter" using by value w-re w-ed
         by reference w-out returning st
    perform expect-rejected.

expect-rejected.
    call static "rm_friction_status_kind" using by value st returning kind-of
    if st = 0 or kind-of not = 1 or w-out not = sentinel perform fail-check end-if.
