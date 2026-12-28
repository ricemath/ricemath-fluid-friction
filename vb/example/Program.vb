Imports System.Globalization
Imports RiceMath.FluidFriction

Module Example
    Sub Main()
        Dim dp As Double = FluidFriction.OnePhaseDp(10.0, 1000.0, 0.00001, 0.1, 0.0, 1.0)
        Console.WriteLine("pressure drop: " & dp.ToString("F4", CultureInfo.InvariantCulture) & " Pa")
        Dim f As Double = FluidFriction.Colebrook(100000.0, 0.0001)
        Console.WriteLine("colebrook: " & f.ToString("F10", CultureInfo.InvariantCulture))
        Dim r As UncertainResult = FluidFriction.Colebrook(New Measured(100000.0, 1000.0), New Measured(0.0001, 0.00001))
        Console.WriteLine("with a standard deviation: " & r.Value.ToString("F6", CultureInfo.InvariantCulture) & " +/- " & r.StdDev.ToString("F6", CultureInfo.InvariantCulture))
        Console.WriteLine("warnings: " & r.Warnings.Count)
        Try
            FluidFriction.Colebrook(-1.0, 0.0)
        Catch e As FluidFrictionException
            Console.WriteLine(e.Kind.ToString() & " at input " & e.InputIndex & " (" & e.KindName & ")")
        End Try
    End Sub
End Module
