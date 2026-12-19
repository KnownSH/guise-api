const std = @import("std");

fn genBindings(b: *std.Build, target: std.Build.ResolvedTarget, optimize: std.builtin.Optimize, wit_abi: *std.Build.Module) *std.Build.Module {
    const gen = b.addSystemCommand(&.{ "wit-bindgen", "zig", "--world", "api", "--abi-path", "wit_abi" });
    gen.addDirectoryArg(b.path("../wit"));
    gen.addArg("--out-dir");

    const gen_dir = gen.addOutputDirectoryArg("bindings");
    _ = gen.captureStdErr(.{});

    return b.createModule(.{
        .root_source_file = gen_dir.path(b, "wit.zig"),
        .target = target,
        .optimize = optimize,
        .imports = &.{
            .{ .name = "wit_abi", .module = wit_abi },
        },
    });
}

pub fn build(b: *std.Build) void {
    const optimize = b.standardOptimizeOption(.{
        .preferred_optimize_mode = .small,
    });

    const target = b.resolveTargetQuery(.{
        .cpu_arch = .wasm32,
        .os_tag = .freestanding,
    });

    const wit_abi = b.createModule(.{
        .root_source_file = b.path("guise-api/abi.zig"),
        .target = target,
        .optimize = optimize,
    });

    const wit = genBindings(b, target, optimize, wit_abi);

    const api = b.addModule("guise-api", .{
        .root_source_file = b.path("guise-api/lib.zig"),
        .target = target,
        .optimize = optimize,
        .imports = &.{
            .{ .name = "wit", .module = wit },
            .{ .name = "wit_abi", .module = wit_abi },
        },
    });

    const example_bin = b.addExecutable(.{
        .name = "guise_example",
        .root_module = b.createModule(.{
            .root_source_file = b.path("example/avatar.zig"),
            .target = target,
            .optimize = optimize,
            .imports = &.{
                .{ .name = "guise", .module = api },
            },
        }),
    });
    example_bin.entry = .disabled;
    example_bin.rdynamic = true;
    //example_bin.wasi_exec_model = .reactor;

    b.installArtifact(example_bin);
}
