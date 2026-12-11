namespace Guise;

[AttributeUsage(AttributeTargets.Method)]
public sealed class InitAttribute : Attribute;

[AttributeUsage(AttributeTargets.Method)]
public sealed class TickAttribute : Attribute;

[AttributeUsage(AttributeTargets.Method)]
public sealed class RenderAttribute : Attribute;