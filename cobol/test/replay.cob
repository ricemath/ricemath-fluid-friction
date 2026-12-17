>>SOURCE FORMAT FREE
*> Replays the cases of the repository tables (tests/fixtures/friction.tsv and pressure.tsv)
*> through the C library, and checks the statuses of input that the library rejects.
*> The folder of the tables comes from the environment variable RICEMATH_FIXTURES.
identification division.
program-id. replay.
environment division.
input-output section.
file-control.
    select table-in assign to dynamic path organization line sequential.
data division.
file section.
fd table-in.
01 table-rec pic x(2048).
working-storage section.
copy RMFFCONS.
copy RMFFARGS.
01 fixture-dir      pic x(1000).
01 path             pic x(1100).
01 line-buf         pic x(2048).
01 fld-table.
   05 fld           pic x(80) occurs 14 times.
01 fn-name          pic x(64).
01 found-fn         pic x.
01 failures         pic 9(9) value 0.
01 rows             pic 9(9) value 0.
01 ws-i             pic 9(4).
01 file-status      pic xx.
01 end-flag         pic x value 'N'.
01 num-buf          pic x(90).
01 fmt-lf           pic x(4) value "%lf" & x"00".
01 num-val          comp-2.
01 num-have         pic x.
01 w-o              comp-2.
01 w-x              comp-2.
01 w-k              comp-2.
01 w-y              comp-2.
01 w-dummy          comp-2.
01 w-eps            comp-2 value 2.220446049250313E-16.
01 have-o           pic x.
01 have-x           pic x.
01 st2              pic s9(9) comp-5.
01 id-method        pic s9(9) comp-5.
01 kind-of          pic s9(9) comp-5.
01 sentinel         comp-2 value -7.0.
01 nan-bits         pic 9(18) comp-5 value 9221120237041090560.
01 nan-val          redefines nan-bits comp-2.
01 inf-bits         pic 9(18) comp-5 value 9218868437227405312.
01 inf-val          redefines inf-bits comp-2.
01 null-ptr         usage pointer value null.
01 method-names.
   05 method-name-t pic x(40) occurs 34 times.
01 name-len         pic 9(4).
01 bad-vals.
   05 bad-val       comp-2 occurs 4 times.
01 diff             comp-2.
01 tol              comp-2.
01 ws-bad-method    pic s9(9) comp-5 value 99.
01 ws-neg-method    pic s9(9) comp-5 value -1.
01 ws-status-in     pic s9(9) comp-5.
01 ws-count         pic s9(9) comp-5.
01 ws-count-disp    pic 9(9).
01 ws-start         pic s9(9) comp-5 value 0.
01 ws-st-kind       pic s9(9) comp-5.
01 ws-st-input      pic s9(9) comp-5.

procedure division.
main.
    accept fixture-dir from environment "RICEMATH_FIXTURES"
    if fixture-dir = spaces
        move "tests/fixtures" to fixture-dir
    end-if
    perform load-method-names
    perform replay-friction
    perform replay-pressure
    perform check-rejections
    perform check-info
    if failures > 0
        display "FAILED: " failures " checks"
        move 1 to return-code
        stop run
    end-if
    display "replay: all checks passed"
    move 0 to return-code
    stop run.

fail-check.
    add 1 to failures
    if failures <= 30
        display "FAIL: " function trim(fn-name) " " function trim(line-buf(1:100))
    end-if.

load-method-names.
    perform varying ws-i from 0 by 1 until ws-i > 33
        move ws-i to w-method
        call static "rm_friction_method_name" using by value w-method returning rm-text-ptr
        set address of rm-text to rm-text-ptr
        unstring rm-text delimited by x"00" into method-name-t (ws-i + 1)
    end-perform.

*> Convert fld(ws-i) to num-val. num-have is N for "-".
parse-num.
    move 'Y' to num-have
    move 0 to num-val
    if fld (ws-i) (1:1) = "-" and fld (ws-i) (2:1) = space
        move 'N' to num-have
    else
        move spaces to num-buf
        string function trim(fld (ws-i)) x"00" delimited by size into num-buf
        call static "sscanf" using by reference num-buf by reference fmt-lf
             by reference num-val
    end-if.

split-line.
    move spaces to fld-table
    unstring line-buf delimited by x"09" into fld (1) fld (2) fld (3) fld (4) fld (5) fld (6)
        fld (7) fld (8) fld (9) fld (10) fld (11) fld (12) fld (13) fld (14).

replay-friction.
    move spaces to path
    string function trim(fixture-dir) "/friction.tsv" delimited by size into path
    move 0 to rows
    move 'N' to end-flag
    open input table-in
    perform until end-flag = 'Y'
        read table-in into line-buf
            at end move 'Y' to end-flag
            not at end perform friction-row
        end-read
    end-perform
    close table-in
    if rows < 100
        move "friction.tsv: too few rows" to fn-name
        perform fail-check
    end-if
    display "friction.tsv: " rows " rows replayed".

friction-row.
    if line-buf (1:1) = "#" or line-buf (1:9) = "function" & x"09"
        exit paragraph
    end-if
    perform split-line
    add 1 to rows
    move fld (1) to fn-name
    move 2 to ws-i perform parse-num move num-val to w-re
    if num-have = 'N' move 1.0 to w-re end-if
    move 3 to ws-i perform parse-num move num-val to w-ed
    if num-have = 'N' move 0.0 to w-ed end-if
    move 5 to ws-i perform parse-num move num-val to w-o move num-have to have-o
    move 7 to ws-i perform parse-num move num-val to w-x move num-have to have-x
    move 8 to ws-i perform parse-num move num-val to w-k
    move sentinel to w-out
    move -1 to st
    copy RMFFDIR.
    if found-fn = 'N'
        perform fail-check
        exit paragraph
    end-if
    move w-out to w-y
    *> the dispatcher with an explicit method must agree with the direct call
    move -1 to id-method
    perform varying ws-i from 1 by 1 until ws-i > 34
        if function trim(method-name-t (ws-i)) = function trim(fn-name)
            compute id-method = ws-i - 1
        end-if
    end-perform
    if function trim(fn-name) = "friction_factor"
        move 2 to id-method
    end-if
    if id-method < 0
        perform fail-check
        exit paragraph
    end-if
    move st to st2
    move sentinel to w-out
    call static "rm_friction_friction_factor_with" using by value id-method w-re w-ed
         by reference w-out returning ws-status-in
    move w-out to w-dummy
    move st2 to st
    if have-o = 'N'
        call static "rm_friction_status_kind" using by value st returning kind-of
        if st = 0 or kind-of not = 2 or w-y not = sentinel
            perform fail-check
        end-if
        if w-re >= rm-friction-laminar-transition-pipe and ws-status-in not = st
            perform fail-check
        end-if
        exit paragraph
    end-if
    if st not = 0
        perform fail-check
        exit paragraph
    end-if
    if w-re >= rm-friction-laminar-transition-pipe
        if ws-status-in not = 0 or w-dummy not = w-y
            perform fail-check
        end-if
    end-if
    if not (w-y > 0)
        perform fail-check
        exit paragraph
    end-if
    compute diff = function abs(w-y - w-o)
    compute tol = w-k * w-eps * function abs(w-o)
    if diff > tol
        perform fail-check
    end-if
    if have-x = 'Y'
        compute diff = function abs(w-y - w-x)
        compute tol = w-k * w-eps * function abs(w-x) + function abs(w-x - w-o)
        if diff > tol
            perform fail-check
        end-if
    end-if.

replay-pressure.
    move spaces to path
    string function trim(fixture-dir) "/pressure.tsv" delimited by size into path
    move 0 to rows
    move 'N' to end-flag
    open input table-in
    perform until end-flag = 'Y'
        read table-in into line-buf
            at end move 'Y' to end-flag
            not at end perform pressure-row
        end-read
    end-perform
    close table-in
    if rows < 10
        move "pressure.tsv: too few rows" to fn-name
        perform fail-check
    end-if
    display "pressure.tsv: " rows " rows replayed".

pressure-row.
    if line-buf (1:1) = "#" or line-buf (1:2) = "m" & x"09"
        exit paragraph
    end-if
    move "one_phase_dp" to fn-name
    perform split-line
    add 1 to rows
    move 1 to ws-i perform parse-num move num-val to p-m
    move 2 to ws-i perform parse-num move num-val to p-rho
    move 3 to ws-i perform parse-num move num-val to p-mu
    move 4 to ws-i perform parse-num move num-val to p-d
    move 5 to ws-i perform parse-num move num-val to p-roughness
    move 6 to ws-i perform parse-num move num-val to p-l
    move 10 to ws-i perform parse-num move num-val to w-o move num-have to have-o
    move 12 to ws-i perform parse-num move num-val to w-x move num-have to have-x
    move 13 to ws-i perform parse-num move num-val to w-k
    move sentinel to p-out
    call static "rm_friction_one_phase_dp" using by value p-m p-rho p-mu p-d p-roughness p-l
         by reference p-out returning st
    if have-o = 'N'
        if st = 0 perform fail-check end-if
        exit paragraph
    end-if
    if st not = 0
        perform fail-check
        exit paragraph
    end-if
    compute diff = function abs(p-out - w-o)
    compute tol = w-k * w-eps * function abs(w-o)
    if diff > tol perform fail-check end-if
    *> darcy_weisbach from the route O values of fd (column 9) and v (column 7)
    move 9 to ws-i perform parse-num move num-val to w-re
    move 7 to ws-i perform parse-num move num-val to w-ed
    move sentinel to w-out
    call static "rm_friction_darcy_weisbach" using by value w-re p-l p-d p-rho w-ed
         by reference w-out returning st
    if st not = 0
        perform fail-check
    else
        compute diff = function abs(w-out - w-o)
        compute tol = w-k * w-eps * function abs(w-o) * 4
        if diff > tol perform fail-check end-if
    end-if
    if have-x = 'Y'
        compute diff = function abs(p-out - w-x)
        compute tol = w-k * w-eps * function abs(w-x) + function abs(w-x - w-o)
        if diff > tol perform fail-check end-if
    end-if.

*> Input that the C library rejects gives a status; the program goes on.
check-rejections.
    move "rejections" to fn-name
    move 0.0 to bad-val (1)
    move -1.0 to bad-val (2)
    move nan-val to bad-val (3)
    move inf-val to bad-val (4)
    perform varying ws-i from 1 by 1 until ws-i > 4
        move bad-val (ws-i) to w-re
        move 1.0E-4 to w-ed
        move sentinel to w-out
        call static "rm_friction_colebrook" using by value w-re w-ed
             by reference w-out returning st
        call static "rm_friction_status_kind" using by value st returning kind-of
        if st = 0 or kind-of not = 1 or w-out not = sentinel perform fail-check end-if
        call static "rm_friction_status_input" using by value st returning kind-of
        if kind-of not = 0 perform fail-check end-if
    end-perform
    *> a bad ed gives status 1 + 256 * 2
    move 1.0E5 to w-re
    move -1.0 to w-ed
    call static "rm_friction_colebrook" using by value w-re w-ed
         by reference w-out returning st
    if st not = 513 perform fail-check end-if
    *> an unknown method
    move 1.0E5 to w-re
    move 1.0E-4 to w-ed
    move sentinel to w-out
    call static "rm_friction_friction_factor_with" using by value ws-bad-method w-re w-ed
         by reference w-out returning st
    if st not = rm-friction-unknown-method or w-out not = sentinel perform fail-check end-if
    call static "rm_friction_friction_factor_with" using by value ws-neg-method w-re w-ed
         by reference w-out returning st
    if st not = rm-friction-unknown-method perform fail-check end-if
    *> a null result pointer
    call static "rm_friction_colebrook" using by value w-re w-ed
         by value null-ptr returning st
    if st not = rm-friction-null-pointer perform fail-check end-if
    *> pressure: bad diameter
    move 10.0 to p-m move 1000.0 to p-rho move 1.0E-5 to p-mu move 0.0 to p-d
    move 0.0 to p-roughness move 1.0 to p-l move sentinel to p-out
    call static "rm_friction_one_phase_dp" using by value p-m p-rho p-mu p-d p-roughness p-l
         by reference p-out returning st
    if st = 0 or p-out not = sentinel perform fail-check end-if
    display "rejections: checked".

check-info.
    move "info" to fn-name
    call static "rm_friction_method_count" returning ws-count
    if ws-count not = rm-friction-method-count perform fail-check end-if
    call static "rm_friction_version" returning rm-text-ptr
    if rm-text-ptr = null perform fail-check end-if
    move 257 to ws-status-in
    call static "rm_friction_status_name" using by value ws-status-in returning rm-text-ptr
    set address of rm-text to rm-text-ptr
    if rm-text (1:13) not = "invalid_input" perform fail-check end-if
    call static "rm_friction_status_kind" using by value ws-status-in returning ws-st-kind
    call static "rm_friction_status_input" using by value ws-status-in returning ws-st-input
    if ws-st-kind not = 1 or ws-st-input not = 0 perform fail-check end-if
    display "info: checked".
