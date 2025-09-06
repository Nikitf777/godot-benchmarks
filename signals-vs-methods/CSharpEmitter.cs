using Godot;

[GlobalClass]
public partial class CSharpEmitter : Node
{
    [Signal]
    public delegate void EmittedEventHandler(float param1, int param2);

    [Export]
    private CSharpListener _listener;
    [Export(PropertyHint.Range, "0, 10000000")]
    private uint iterations = 10000000u;

    public override void _Ready()
    {
        var start = Time.GetTicksUsec();
        for (var i = 0; i < iterations; i++)
        {
            EmitSignal(nameof(Emitted), 99.99f, -8);
        }
        var finish = Time.GetTicksUsec();
        var elapsedTime = (float)(finish - start);

        var signalTime = elapsedTime / 1000000f;
        var signalAvgTime = elapsedTime / iterations;

        start = Time.GetTicksUsec();
        for (var i = 0; i < iterations; i++)
        {
            _listener.Method(99.99f, -8);
        }
        finish = Time.GetTicksUsec();
        elapsedTime = (float)(finish - start);

        var methodTime = elapsedTime / 1000000f;
        var methodAvgTime = elapsedTime * 1000f / iterations;

        GD.Print($"C#\t{signalTime}\t{methodTime}\t{signalAvgTime}\t{methodAvgTime}");
    }
}
