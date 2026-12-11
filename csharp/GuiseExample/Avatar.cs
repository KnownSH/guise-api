using Guise;

namespace GuiseExample;

public static class Avatar
{
    [Init]
    public static void Init()
    {
        Script.Print("Hello from GuiseExample!");
        VanillaModel.Player.SetVisible(false);
    }
}