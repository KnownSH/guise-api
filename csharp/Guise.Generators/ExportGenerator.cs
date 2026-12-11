using System.Collections.Immutable;
using Microsoft.CodeAnalysis;

namespace Guise.Generators;

[Generator]
public sealed class ExportGenerator : IIncrementalGenerator
{
    private static readonly ExportKind[] ExportKinds = 
    [
        new("Guise.InitAttribute", "init", "", ""),
        new("Guise.TickAttribute", "tick", "", ""),
        new("Guise.RenderAttribute", "render", "float partialTicks", "partialTicks"),
    ];

    private static readonly DiagnosticDescriptor DuplicateExport =
        new(
            "GUISE001",
            "Duplicate Guise export",
            "Only one method can be marked [{0}], but {1} methods are",
            "Guise",
            DiagnosticSeverity.Error,
            isEnabledByDefault: true);

    public void Initialize(IncrementalGeneratorInitializationContext context)
    {
        foreach (ExportKind exportKind in ExportKinds) {
            IncrementalValueProvider<ImmutableArray<string>> targetMethods = context.SyntaxProvider
                .ForAttributeWithMetadataName(
                    exportKind.AttributeName,
                    static (_, _) => true,
                    static (attributeContext, _) => QualifiedName((IMethodSymbol)attributeContext.TargetSymbol))
                .Collect();
            
            context.RegisterSourceOutput(
                targetMethods,
                (sourceContext, methodNames) => Generate(sourceContext, exportKind, methodNames));
        }
    }

    private static string QualifiedName(IMethodSymbol method) =>
        $"{method.ContainingType.ToDisplayString(SymbolDisplayFormat.FullyQualifiedFormat)}.{method.Name}";

    private static void Generate(
        SourceProductionContext sourceContext,
        ExportKind exportKind,
        ImmutableArray<string> methodNames)
    {
        if (methodNames.IsEmpty) return;

        if (methodNames.Length > 1) 
        {
            string shortName = exportKind.AttributeName.Substring("Guise.".Length).Replace("Attribute", "");
            sourceContext.ReportDiagnostic(
                Diagnostic.Create(DuplicateExport, Location.None, shortName, methodNames.Length));
            return;
        }

        string source = $$"""
                          namespace Guise.Generated
                          {
                            internal static class {{exportKind.ClassName}}
                            {
                                [global::System.Runtime.InteropServices.UnmanagedCallersOnly(EntryPoint = "{{exportKind.ExportName}}")]
                                private static void Export({{exportKind.Parameters}})
                                {
                                    {{methodNames[0]}}({{exportKind.Arguments}});
                                }
                            }
                          }
                          """;
        
        sourceContext.AddSource($"{exportKind.ClassName}.g.cs", source);
    }

    private sealed class ExportKind(string attributeName, string exportName, string parameters, string arguments)
    {
        public string AttributeName { get; } = attributeName;
        
        public string ExportName { get; } = exportName;
        
        public string Parameters { get; } = parameters;
        
        public string Arguments { get; } = arguments;
        
        public string ClassName { get; } = char.ToUpperInvariant(exportName[0]) + exportName.Substring(1) + "Export";
    }
}