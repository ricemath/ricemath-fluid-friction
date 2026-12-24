"""Writes the generated measured regions of the Fortran binding.

The argument lists come from the table in capi/src/measured.rs. Each generated region sits between
the lines `! BEGIN GENERATED <name>` and `! END GENERATED <name>` in the two files under
fortran/src.
Run without arguments to rewrite them; run with --check to compare only (exit 1 on a difference).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "fortran" / "src"
TABLE = (ROOT / "capi" / "src" / "measured.rs").read_text()
Q = '"'


def entries() -> list[tuple[str, list[str], bool]]:
    """Return (name, argument names, takes a method) for each propagate entry."""
    pat = (
        r"rm_friction_(\w+?)_u, rm_friction_\w+?_f32_u, rm_friction_\w+?_propagate, "
        r"rm_friction_\w+?_propagate_f32, \[([\w, ]+)\];"
    )
    out = [
        (m.group(1), [a.strip() for a in m.group(2).split(",")], False)
        for m in re.finditer(pat, TABLE)
    ]
    out.append(("friction_factor_with", ["re", "ed"], True))
    return out


def c_part(es: list[tuple[str, list[str], bool]]) -> list[str]:
    """Return the lines of the raw _propagate interfaces."""
    s = [
        "  ! Raw _propagate interfaces (capi/include/ricemath_fluid_friction_uncertain.h).",
        "  integer(c_int32_t), parameter :: RM_FRICTION_BAD_STD_DEV = 7_c_int32_t",
        "  integer(c_int32_t), parameter :: RM_FRICTION_BAD_CORRELATION = 8_c_int32_t",
        "  integer(c_int32_t), parameter :: RM_FRICTION_UNAVAILABLE = 9_c_int32_t",
        "  integer(c_int32_t), parameter :: RM_FRICTION_NOTE_NEAR_LIMIT = 1_c_int32_t",
        "  integer(c_int32_t), parameter :: RM_FRICTION_NOTE_UNAVAILABLE = 2_c_int32_t",
        "  interface",
        f"    type(c_ptr) function c_note_text(note) bind(C, name={Q}rm_friction_note_text{Q})",
        "      import :: c_ptr, c_int32_t",
        "      integer(c_int32_t), value :: note",
        "    end function c_note_text",
    ]
    for n, _, meth in es:
        m = "method, " if meth else ""
        s += [
            (
                f"    integer(c_int32_t) function c_{n}_propagate({m}x, sd, corr, v, s, "
                f"note, grad, detail) &"
            ),
            f"      & bind(C, name={Q}rm_friction_{n}_propagate{Q})",
            "      import :: c_double, c_int32_t, c_ptr",
        ]
        if meth:
            s.append("      integer(c_int32_t), value :: method")
        s += [
            "      real(c_double), intent(in) :: x(*), sd(*)",
            "      type(c_ptr), value :: corr",
            "      real(c_double), intent(out) :: v, s, grad(*)",
            "      integer(c_int32_t), intent(out) :: note",
            "      type(c_ptr), intent(inout) :: detail",
            f"    end function c_{n}_propagate",
        ]
    s.append("  end interface")
    return s


def types_part() -> list[str]:
    """Return the lines of the measured types."""
    return [
        "  type :: measured",
        (
            "    ! A value with its standard deviation, in the units of the value (a temperature "
            "difference for a"
        ),
        "    ! temperature). A standard deviation of 0 is an exact input.",
        "    real(c_double) :: value = 0.0_c_double",
        "    real(c_double) :: std_dev = 0.0_c_double",
        "  end type measured",
        "",
        "  type :: measured_result",
        (
            "    ! The output of a measured call: value, standard deviation, the note and the "
            "partial derivatives"
        ),
        (
            "    ! grad(1:n_grad). note is 0 for nothing to report; see note_kind, note_input and "
            "note_text."
        ),
        "    real(c_double) :: value = 0.0_c_double",
        "    real(c_double) :: std_dev = 0.0_c_double",
        "    integer(c_int32_t) :: note = 0_c_int32_t",
        "    integer :: n_grad = 0",
        "    real(c_double) :: grad(6) = 0.0_c_double",
        "  end type measured_result",
    ]


def public_part() -> list[str]:
    """Return the lines of the public statement."""
    return [
        "  public :: measured, measured_result, note_text, note_kind, note_input, &",
        "    & RM_FRICTION_BAD_STD_DEV, RM_FRICTION_BAD_CORRELATION, RM_FRICTION_UNAVAILABLE, &",
        "    & RM_FRICTION_NOTE_NEAR_LIMIT, RM_FRICTION_NOTE_UNAVAILABLE",
    ]


def generic_part(es: list[tuple[str, list[str], bool]]) -> list[str]:
    """Return the lines of the generic interfaces."""
    s = []
    for n, _, _ in es:
        s += [f"  interface {n}", f"    module procedure {n}, {n}_m", f"  end interface {n}"]
    return s


def body_part(es: list[tuple[str, list[str], bool]]) -> list[str]:
    """Return the lines of the module procedures."""
    s = [
        "  function note_text(note) result(s)",
        "    integer(c_int32_t), intent(in) :: note",
        "    character(len=:), allocatable :: s",
        "    type(c_ptr) :: p",
        "    p = c_note_text(note)",
        "    if (c_associated(p)) then",
        "      s = from_c(p)",
        "    else",
        "      s = ''",
        "    end if",
        "  end function note_text",
        "",
        "  integer function note_kind(note)",
        "    integer(c_int32_t), intent(in) :: note",
        "    note_kind = int(mod(note, 256_c_int32_t))",
        "  end function note_kind",
        "",
        "  integer function note_input(note)",
        "    ! The 1-based position of the input the note names; 0 when it names none.",
        "    integer(c_int32_t), intent(in) :: note",
        "    note_input = int(note / 256_c_int32_t)",
        "  end function note_input",
        "",
        "  subroutine prepare(n, correlation, c, cp, ok)",
        "    integer, intent(in) :: n",
        "    real(c_double), intent(in), optional :: correlation(:, :)",
        "    real(c_double), intent(out), target :: c(36)",
        "    type(c_ptr), intent(out) :: cp",
        "    logical, intent(out) :: ok",
        "    ok = .true.",
        "    cp = c_null_ptr",
        "    c = 0.0_c_double",
        "    if (.not. present(correlation)) return",
        "    if (size(correlation, 1) /= n .or. size(correlation, 2) /= n) then",
        "      ok = .false.",
        "      return",
        "    end if",
        "    c(1:n * n) = reshape(transpose(correlation), [n * n])",
        "    cp = c_loc(c)",
        "  end subroutine prepare",
        "",
        "  integer function finish(st, n, r, out, dp, detail)",
        "    ! Copies a successful result to out; on any other status out is left as it was.",
        "    integer(c_int32_t), intent(in) :: st",
        "    integer, intent(in) :: n",
        "    type(measured_result), intent(in) :: r",
        "    type(measured_result), intent(inout) :: out",
        "    type(c_ptr), intent(in) :: dp",
        "    character(len=*), intent(inout), optional :: detail",
        "    finish = int(st)",
        "    if (present(detail)) then",
        "      if (st /= 0_c_int32_t .and. c_associated(dp)) detail = from_c(dp)",
        "    end if",
        "    if (st /= 0_c_int32_t) return",
        "    out = r",
        "    out%n_grad = n",
        "  end function finish",
        "",
    ]
    for n, args, meth in es:
        k = len(args)
        al = ", ".join(args)
        m = "method, " if meth else ""
        s += [
            f"  integer function {n}_m({m}{al}, out, correlation, detail) result(status)",
            f"    ! Measured form of {n}: plain arguments in order, each real as a measured value.",
        ]
        if meth:
            s.append("    integer(c_int32_t), intent(in) :: method")
        xs = ", ".join(a + "%value" for a in args)
        ss = ", ".join(a + "%std_dev" for a in args)
        s += [
            f"    type(measured), intent(in) :: {al}",
            "    type(measured_result), intent(inout) :: out",
            "    real(c_double), intent(in), optional :: correlation(:, :)",
            "    character(len=*), intent(inout), optional :: detail",
            "    type(measured_result) :: r",
            "    real(c_double), target :: c(36)",
            "    type(c_ptr) :: cp, dp",
            "    logical :: ok",
            "    integer(c_int32_t) :: st",
            f"    call prepare({k}, correlation, c, cp, ok)",
            "    if (.not. ok) then",
            "      status = int(RM_FRICTION_BAD_CORRELATION)",
            "      if (present(detail)) detail = 'correlation'",
            "      return",
            "    end if",
            "    dp = c_null_ptr",
            (
                f"    st = c_{n}_propagate({m}[{xs}], [{ss}], cp, r%value, r%std_dev, r%note, "
                f"r%grad, dp)"
            ),
            f"    status = finish(st, {k}, r, out, dp, detail)",
            f"  end function {n}_m",
            "",
        ]
    return s[:-1]


def region(t: str, name: str, lines: list[str], anchor: str) -> str:
    """Return the text t with the generated region name set to lines."""
    b, e = f"  ! BEGIN GENERATED {name}", f"  ! END GENERATED {name}"
    block = b + "\n" + "\n".join(lines) + "\n" + e + "\n"
    if b in t:
        return re.sub(
            re.escape(b) + r".*?" + re.escape(e) + r"\n", lambda _: block, t, flags=re.DOTALL
        )
    i = t.index(anchor)
    return t[:i] + block + ("\n" if not anchor.startswith("\n") else "") + t[i:]


def dispatch_part(es: list[tuple[str, list[str], bool]]) -> str:
    """Return a test-support module that calls the plain and the measured generic of each name by name."""
    s = [
        "module measured_dispatch",
        (
            "  ! Generated by tools/fortran/gen_measured.py: calls a function by name through its "
            "plain and"
        ),
        "  ! its measured generic, for the tests.",
        "  use ricemath_fluid_friction",
        "  implicit none",
        "contains",
        "",
        (
            "  subroutine dispatch(name, n, x, sd, corr, use_corr, known, plain_status, plain, "
            "status, out, detail)"
        ),
        "    character(len=*), intent(in) :: name",
        "    integer, intent(in) :: n",
        "    real(c_double), intent(in) :: x(n), sd(n), corr(n, n)",
        "    logical, intent(in) :: use_corr",
        "    logical, intent(out) :: known",
        "    integer, intent(out) :: plain_status, status",
        "    real(c_double), intent(inout) :: plain",
        "    type(measured_result), intent(inout) :: out",
        "    character(len=*), intent(inout) :: detail",
        "    type(measured) :: m(6)",
        "    integer :: i",
        "    known = .true.",
        "    do i = 1, n",
        "      m(i) = measured(x(i), sd(i))",
        "    end do",
        "    select case (name)",
    ]
    for n, args, meth in es:
        if meth:
            continue
        k = len(args)
        ps = ", ".join(f"x({i + 1})" for i in range(k))
        ms = ", ".join(f"m({i + 1})" for i in range(k))
        s += [
            f"    case ('{n}')",
            f"      plain_status = {n}({ps}, plain)",
            "      if (use_corr) then",
            f"        status = {n}({ms}, out, correlation=corr, detail=detail)",
            "      else",
            f"        status = {n}({ms}, out, detail=detail)",
            "      end if",
        ]
    s += [
        "    case default",
        "      known = .false.",
        "      plain_status = -1",
        "      status = -1",
        "    end select",
        "  end subroutine dispatch",
        "",
        "end module measured_dispatch",
    ]
    return "\n".join(s) + "\n"


def main() -> int:
    """Write or check the generated files; return the exit status."""
    es = entries()
    main_f = SRC / "ricemath_fluid_friction.f90"
    c_f = SRC / "ricemath_fluid_friction_c.f90"
    outs = {
        c_f: region(c_f.read_text(), "measured", c_part(es), "end module ricemath_fluid_friction_c")
    }
    t = main_f.read_text()
    t = region(t, "measured-public", public_part(), "  public :: status_kind,")
    t = region(t, "measured-types", [*types_part(), "", *generic_part(es)], "\ncontains\n")
    t = region(t, "measured-body", body_part(es), "end module ricemath_fluid_friction")
    outs[main_f] = t
    outs[ROOT / "fortran" / "test" / "measured_dispatch.f90"] = dispatch_part(es)
    bad = False
    for p, txt in outs.items():
        if "--check" in sys.argv:
            bad |= (not p.exists()) or p.read_text() != txt
        else:
            p.write_text(txt)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
