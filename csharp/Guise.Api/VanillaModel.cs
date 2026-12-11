using RawVanillaModel = ApiWorld.wit.Imports.guise.api.v0_1_0.IVanillaModelImports;

namespace Guise;

public static class VanillaModel
{
    public static VanillaPart Player => field ??= new(RawVanillaModel.Player());
    
    public static VanillaPart Armor => field ??= new(RawVanillaModel.Armor());

    public static VanillaPart Helmet => field ??= new(RawVanillaModel.Helmet());

    public static VanillaPart Chestplate => field ??= new(RawVanillaModel.Chestplate());

    public static VanillaPart Leggings => field ??= new(RawVanillaModel.Leggings());

    public static VanillaPart Boots => field ??= new(RawVanillaModel.Boots());
}

public sealed class VanillaPart
{
    private readonly RawVanillaModel.VanillaPart _rawPart;

    internal VanillaPart(RawVanillaModel.VanillaPart rawPart) => this._rawPart = rawPart;
    
    public void SetVisible(bool? visible) => _rawPart.SetVisible(visible);
}