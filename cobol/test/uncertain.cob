>>SOURCE FORMAT FREE
*> Replays tests/data/uncertain_reference.tsv through the -U entries of RMFFU.cpy (the C _propagate
*> calls) and checks exact inputs, correlation, bad deviations, core errors and the note fields.
*> The folder of the fixtures comes from RICEMATH_FIXTURES; the table is in the folder data/ next to it.
identification division.
program-id. uncertain.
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
01 n-in             pic 9(4).
01 end-flag         pic x value 'N'.
01 num-buf          pic x(90).
01 fmt-lf           pic x(4) value "%lf" & x"00".
01 num-val          comp-2.
01 ref-v            comp-2.
01 ref-g1           comp-2.
01 ref-g2           comp-2.
01 plain-v          comp-2.
01 want-sd          comp-2.
01 diff             comp-2.
01 tol              comp-2.
01 w-eps            comp-2 value 2.220446049250313E-16.
01 sd-1             comp-2 value 0.001.
01 sd-2             comp-2 value 0.00001.

procedure division.
main.
    accept fixture-dir from environment "RICEMATH_FIXTURES"
    if fixture-dir = spaces
        move "tests/fixtures" to fixture-dir
    end-if
    move spaces to path
    string function trim(fixture-dir) "/../data/uncertain_reference.tsv" delimited by size into path
    open input table-in
    perform until end-flag = 'Y'
        read table-in into line-buf
            at end move 'Y' to end-flag
            not at end perform ref-row
        end-read
    end-perform
    close table-in
    if rows < 50
        move "too few rows" to fn-name
        perform fail-check
    end-if
    perform check-extra
    if failures > 0
        display "FAILED: " failures " checks"
        move 1 to return-code
        stop run
    end-if
    display "uncertain: " rows " rows replayed, all checks passed"
    move 0 to return-code
    stop run.

fail-check.
    add 1 to failures
    if failures <= 30
        display "FAIL: " function trim(fn-name) " " function trim(line-buf(1:100))
    end-if.

parse-num.
    move 0 to num-val
    move spaces to num-buf
    string function trim(fld (ws-i)) x"00" delimited by size into num-buf
    call static "sscanf" using by reference num-buf by reference fmt-lf
         by reference num-val.

*> Calls the -U entry named in fn-name (FN-NAME ends in -U).
call-u.
    copy RMFFU.
    continue.

ref-row.
    if line-buf (1:1) = "#" or line-buf (1:8) = "function"
        exit paragraph
    end-if
    move spaces to fld-table
    unstring line-buf delimited by x"09" into fld (1) fld (2) fld (3) fld (4) fld (5) fld (6)
    move spaces to fn-name
    string function trim(fld (1)) "-U" delimited by size into fn-name
    add 1 to rows
    *> A "-" field is an input the function does not have; the others go in plain order.
    move 1 to n-in
    move 0 to ref-g2
    if fld (2) not = "-"
        move 2 to ws-i perform parse-num move num-val to u-x (n-in)
        move 5 to ws-i perform parse-num move num-val to ref-g1
        add 1 to n-in
    end-if
    if fld (3) not = "-"
        move 3 to ws-i perform parse-num move num-val to u-x (n-in)
        if n-in = 1
            move 6 to ws-i perform parse-num move num-val to ref-g1
        else
            move 6 to ws-i perform parse-num move num-val to ref-g2
        end-if
        add 1 to n-in
    end-if
    move 4 to ws-i perform parse-num move num-val to ref-v
    if fn-name (1:13) = "rectangular_l" or fn-name (1:9) = "annular_l"
        subtract 1 from rows
        exit paragraph
    end-if
    *> Independent inputs.
    compute u-s (1) = sd-1 * u-x (1)
    move 0 to u-s (2)
    if n-in = 3 compute u-s (2) = sd-2 * u-x (2) end-if
    move 'N' to u-corr-flag
    perform call-u
    if found-fn = 'N' or st not = 0
        perform fail-check
        exit paragraph
    end-if
    compute diff = function abs(u-value - ref-v)
    compute tol = 1.0E-9 * function abs(ref-v)
    if diff > tol perform fail-check end-if
    compute diff = function abs(u-grad (1) - ref-g1)
    compute tol = 1.0E-6 * function abs(ref-g1) + 1.0E-300
    if diff > tol perform fail-check end-if
    if n-in = 3
        compute diff = function abs(u-grad (2) - ref-g2)
        compute tol = 1.0E-6 * function abs(ref-g2) + 1.0E-300
        if diff > tol perform fail-check end-if
    end-if
    compute want-sd = function sqrt((ref-g1 * u-s (1)) ** 2 + (ref-g2 * u-s (2)) ** 2)
    compute diff = function abs(u-std - want-sd)
    compute tol = 1.0E-6 * want-sd
    if diff > tol perform fail-check end-if
    *> All-exact inputs: zero deviation, same value.
    move 0 to u-s (1) u-s (2)
    perform call-u
    if st not = 0 or u-std not = 0 or u-note not = 0 perform fail-check end-if.

check-extra.
    move "extra" to fn-name
    *> Fully correlated inputs: std = |g1 s1 + g2 s2|.
    move "colebrook-U" to fn-name
    move 1.0E5 to u-x (1)
    move 1.0E-4 to u-x (2)
    move 1.0E3 to u-s (1)
    move 1.0E-6 to u-s (2)
    move 1.0 to u-c (1) u-c (4) u-c (2) u-c (3)
    move 'Y' to u-corr-flag
    perform call-u
    compute want-sd = function abs(u-grad (1) * u-s (1) + u-grad (2) * u-s (2))
    compute diff = function abs(u-std - want-sd)
    if st not = 0 or diff > 1.0E-9 * want-sd perform fail-check end-if
    *> Bad deviations: status 7 (bad std_dev), detail names std_dev.
    move 'N' to u-corr-flag
    move -1.0 to u-s (1)
    perform call-u
    if function mod(st, 256) not = 7 perform fail-check end-if
    set address of rm-text to u-detail
    if rm-text (1:7) not = "std_dev" perform fail-check end-if
    move 1.0E3 to u-s (1)
    *> Nominal error keeps the core status (kind 1 is bad input).
    move -1.0 to u-x (1)
    perform call-u
    if st = 0 or st = 7 perform fail-check end-if
    *> Near limit: re - 2 s leaves the range, the call succeeds and the note names input 1.
    move 100.0 to u-x (1)
    move 80.0 to u-s (1)
    move 1.0E-4 to u-x (2)
    move 1.0E-6 to u-s (2)
    perform call-u
    if st not = 0 or u-note-kind not = 1 or u-note-input not = 1
        perform fail-check
    end-if.
