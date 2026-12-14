using RawVanillaModel = ApiWorld.wit.Imports.guise.api.v0_1_0.IVanillaModelImports;

namespace Guise;

public static class VanillaModel
{
    public static VanillaPart Player => field ??= new(RawVanillaModel.Get(RawVanillaModel.PartTypes.PLAYER));
    
    public static VanillaPart Armor => field ??= new(RawVanillaModel.Get(RawVanillaModel.PartTypes.ARMOR));

    public static VanillaPart Helmet => field ??= new(RawVanillaModel.Get(RawVanillaModel.PartTypes.HELMET));

    public static VanillaPart Chestplate => field ??= new(RawVanillaModel.Get(RawVanillaModel.PartTypes.CHESTPLATE));

    public static VanillaPart Leggings => field ??= new(RawVanillaModel.Get(RawVanillaModel.PartTypes.LEGGINGS));

    public static VanillaPart Boots => field ??= new(RawVanillaModel.Get(RawVanillaModel.PartTypes.BOOTS));
    
    public static VanillaPart All => field ??= new(RawVanillaModel.Get(RawVanillaModel.PartTypes.ALL));
}

public sealed class VanillaPart
{
    private readonly RawVanillaModel.VanillaPart _rawPart;

    internal VanillaPart(RawVanillaModel.VanillaPart rawPart) => _rawPart = rawPart;
    
    public void SetVisible(bool? visible) => _rawPart.SetVisible(visible);
}