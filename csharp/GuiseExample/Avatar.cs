using Guise;

namespace GuiseExample;

public static class Avatar
{
    private const int Frequency = 10;
    
    private static int _ticks = 0;
    private static bool _showArmor = false;
    
    [Init]
    public static void Init()
    {
        Script.Print("Hello, world! From c#!");
        VanillaModel.Player.SetVisible(false);
    }

    [Tick]
    public static void Tick()
    {
        _ticks++;
        if (_ticks >= Frequency) {
            _ticks = 0;
            _showArmor = !_showArmor;
            VanillaModel.Armor.SetVisible(_showArmor);
        }
    }

    [Render]
    public static void Render(float ticks)
    {
        Script.Print($"{ticks}");
    }
}