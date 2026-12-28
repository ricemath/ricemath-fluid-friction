Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.FluidFriction

' Plain test program for the Visual Basic layer. It calls the C# assembly one time for each form
' of call and compares with the data that the C# tests replay. The exit code is not 0 when a test fails.
Module Program
    Private ReadOnly Eps64 As Double = Math.Pow(2, -52)
    Private ReadOnly Eps32 As Double = Math.Pow(2, -23)

    Function Main() As Integer
        Dim names As String() = {"Numbers", "Single", "Array", "Record", "Rejected", "Page"}
        Dim tests As Action() = {AddressOf NumbersOnly, AddressOf SingleForm, AddressOf ArrayForm,
                                 AddressOf RecordForm, AddressOf Rejected, AddressOf PageNames}
        Dim failed As Integer = 0
        For i As Integer = 0 To tests.Length - 1
            Try
                tests(i)()
                Console.WriteLine("ok   " & names(i))
            Catch e As Exception
                failed += 1
                Console.WriteLine("FAIL " & names(i) & ": " & e.Message)
            End Try
        Next
        Console.WriteLine(If(failed = 0, "all tests passed", failed & " test(s) failed"))
        Return If(failed = 0, 0, 1)
    End Function

    Private Sub That(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function Root() As String
        Dim d As String = AppContext.BaseDirectory
        While d IsNot Nothing AndAlso Not File.Exists(Path.Combine(d, "capi", "include", "ricemath_fluid_friction.h"))
            d = Path.GetDirectoryName(d)
        End While
        If d Is Nothing Then Throw New InvalidOperationException("repository root not found")
        Return d
    End Function

    Private Function D(s As String) As Double
        Return Double.Parse(s, CultureInfo.InvariantCulture)
    End Function

    Private Function Rows(path As String) As List(Of String())
        Dim result As New List(Of String())
        Dim header As Boolean = True
        For Each line As String In File.ReadAllLines(path)
            If line.StartsWith("#", StringComparison.Ordinal) OrElse line.Trim().Length = 0 Then Continue For
            If header Then
                header = False
                Continue For
            End If
            result.Add(line.Split(ChrW(9)))
        Next
        Return result
    End Function

    Private Function Fixture(file As String) As String
        Dim dir As String = Environment.GetEnvironmentVariable("RICEMATH_FIXTURES")
        If String.IsNullOrEmpty(dir) Then dir = Path.Combine(Root(), "tests", "fixtures")
        Return Path.Combine(dir, file)
    End Function

    ' Test: plain numbers (Double) give the value of the fixture at the tolerance of the C# test.
    Private Sub NumbersOnly()
        Dim n As Integer = 0
        For Each r As String() In Rows(Fixture("friction.tsv"))
            If r(0) <> "colebrook" OrElse r(4) = "-" Then Continue For
            Dim o As Double = D(r(4))
            Dim y As Double = FluidFriction.Colebrook(D(r(1)), D(r(2)))
            That(Math.Abs(y - o) <= D(r(7)) * Eps64 * Math.Abs(o), "colebrook " & r(1) & " " & r(2) & ": " & y)
            n += 1
        Next
        That(n > 10, "too few rows")
        Dim m As Integer = 0
        For Each r As String() In Rows(Fixture("pressure.tsv"))
            Dim v(r.Length - 1) As Double
            For i As Integer = 0 To r.Length - 1
                v(i) = If(r(i) = "-", 0.0, D(r(i)))
            Next
            Dim dp As Double = D(r(9))
            Dim k As Double = D(r(12))
            Dim a As Double = FluidFriction.OnePhaseDp(v(0), v(1), v(2), v(3), v(4), v(5))
            Dim b As Double = FluidFriction.DarcyWeisbach(v(8), v(5), v(3), v(1), v(6))
            That(Math.Abs(a - dp) <= k * Eps64 * Math.Abs(dp), "OnePhaseDp row " & m & ": " & a)
            That(Math.Abs(b - dp) <= k * Eps64 * Math.Abs(dp), "DarcyWeisbach row " & m & ": " & b)
            m += 1
        Next
        That(m > 100, "too few pressure rows")
    End Sub

    ' Test: Single numbers give a Single result at the f32 tolerance.
    Private Sub SingleForm()
        Dim n As Integer = 0
        For Each r As String() In Rows(Fixture("friction_f32.tsv"))
            If r(0) <> "colebrook" OrElse r(4) = "-" Then Continue For
            Dim o As Double = D(r(4))
            Dim y As Single = FluidFriction.Colebrook(CSng(D(r(1))), CSng(D(r(2))))
            That(Math.Abs(CDbl(y) - o) <= D(r(7)) * Eps32 * Math.Abs(o), "colebrook f32 " & r(1) & " " & r(2) & ": " & y)
            n += 1
        Next
        That(n > 10, "too few rows")
    End Sub

    Private Function ReferenceRows() As List(Of String())
        Return Rows(Path.Combine(Root(), "tests", "data", "uncertain_reference.tsv"))
    End Function

    Private Function Close(a As Double, b As Double) As Boolean
        Return Math.Abs(a - b) <= 1.0E-9 * Math.Abs(b) + 1.0E-30
    End Function

    ' Test: the array form (Propagation) gives the value and the slopes of tests/data/uncertain_reference.tsv.
    Private Sub ArrayForm()
        Dim n As Integer = 0
        For Each f As String() In ReferenceRows()
            If f(0) <> "colebrook" Then Continue For
            Dim x As Double() = {D(f(1)), D(f(2))}
            Dim s As Double() = {0.0, 0.0}
            Dim u As UncertainResult = Propagation.ColebrookPropagate(x, s, New Double() {})
            That(Close(u.Value, D(f(3))), "value " & u.Value)
            That(u.Gradient.Count = 2, "gradient length")
            That(Math.Abs(u.Gradient(0) - D(f(4))) <= 1.0E-6 * Math.Abs(D(f(4))) + 1.0E-30, "slope 0")
            That(Math.Abs(u.Gradient(1) - D(f(5))) <= 1.0E-6 * Math.Abs(D(f(5))) + 1.0E-30, "slope 1")
            n += 1
        Next
        That(n >= 1, "no colebrook row")
    End Sub

    ' Test: the Measured record gives a value that equals the plain result and a standard deviation from the slopes.
    Private Sub RecordForm()
        Dim n As Integer = 0
        For Each f As String() In ReferenceRows()
            If f(0) <> "colebrook" Then Continue For
            Dim x1 As Double = D(f(1))
            Dim x2 As Double = D(f(2))
            Dim s1 As Double = Math.Abs(x1) * 0.000001
            Dim s2 As Double = Math.Abs(x2) * 0.000001
            Dim u As UncertainResult = FluidFriction.Colebrook(New Measured(x1, s1), New Measured(x2, s2))
            That(u.IsAvailable, "unavailable")
            That(u.Value = FluidFriction.Colebrook(x1, x2), "value differs from the plain result")
            Dim want As Double = Math.Sqrt((D(f(4)) * s1) ^ 2 + (D(f(5)) * s2) ^ 2)
            That(Math.Abs(u.StdDev - want) <= 0.000001 * want + 1.0E-30, "std dev " & u.StdDev)
            Dim e As UncertainResult = FluidFriction.Colebrook(Measured.Exact(x1), Measured.Exact(x2))
            That(e.StdDev = 0.0, "exact inputs give std dev 0")
            n += 1
        Next
        That(n >= 1, "no colebrook row")
        Dim threw As Boolean = False
        Try
            FluidFriction.Colebrook(New Measured(100000.0, -1.0), New Measured(0.0001, 0.0))
        Catch e As FluidFrictionException
            threw = e.Kind = ErrorKind.BadStdDev
        End Try
        That(threw, "a negative standard deviation must give BadStdDev")
    End Sub

    ' Test: a rejected input gives an exception with the kind and the field (the input position).
    Private Sub Rejected()
        Dim kind As ErrorKind = ErrorKind.Unknown
        Dim index As Integer = -2
        Dim name As String = ""
        Dim caught As Boolean = False
        Try
            FluidFriction.Colebrook(-1.0, 0.0)
        Catch e As FluidFrictionException
            caught = True
            kind = e.Kind
            index = e.InputIndex
            name = e.KindName
        End Try
        That(caught, "no exception")
        That(kind = ErrorKind.InvalidInput AndAlso index = 0 AndAlso name = "invalid_input", "kind " & kind.ToString() & " field " & index & " " & name)
        caught = False
        Try
            FluidFriction.Colebrook(100000.0, -1.0)
        Catch e As FluidFrictionException
            caught = e.Kind = ErrorKind.InvalidInput AndAlso e.InputIndex = 1
        End Try
        That(caught, "second input")
    End Sub

    ' Test: each function name of a section of vb/README.md is a method of the assembly.
    Private Sub PageNames()
        Dim text As String = File.ReadAllText(Path.Combine(Root(), "vb", "README.md"))
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(FluidFriction).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            methods.Add(m.Name)
        Next
        Dim n As Integer = 0
        For Each m As Match In Regex.Matches(text, "^### (\w+)\s*$", RegexOptions.Multiline)
            That(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & ", the assembly has no such method")
            n += 1
        Next
        That(n > 40, "the page has too few function sections")
    End Sub
End Module
