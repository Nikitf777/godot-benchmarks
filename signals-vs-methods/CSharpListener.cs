using System.Runtime.CompilerServices;
using Godot;

[GlobalClass]
public partial class CSharpListener : Node
{
    private void _OnCSharpEmitterEmitted(float param1, int param2) { }

    [MethodImpl(MethodImplOptions.NoInlining)]
    public void Method(float param1, int param2) { }
}
