const std = @import("std");
const wit = @import("wit");
const abi = @import("wit_abi");

pub const vanilla_model = @import("vanilla_model.zig");

pub fn arena() std.mem.Allocator {
    return abi.arena();
}

pub const rawprint = wit.root.print;

pub fn print(comptime fmt: []const u8, args: anytype) void {
    var buf: [64]u8 = undefined;
    const formatted = std.fmt.bufPrint(&buf, fmt, args) catch {
        rawprint("zigerr: out of space for formatting, use guise.rawprint instead");
        return;
    };
    rawprint(formatted);
}

pub fn register(comptime Script: type) void {
    if (@hasDecl(Script, "init")) wit.exports.init(wrap(Script.init, .{}));
    if (@hasDecl(Script, "tick")) wit.exports.tick(wrap(Script.tick, .{}));
    if (@hasDecl(Script, "render")) wit.exports.render(wrap(Script.render, .{f32}));
}

fn wrap(comptime func: anytype, comptime params: anytype) Wrapped(params) {
    return switch (params.len) {
        0 => struct {
            fn call() void {
                report(func());
            }
        }.call,
        1 => struct {
            fn call(a: params[0]) void {
                report(func(a));
            }
        }.call,
        else => @compileError("unsupported callback arity"),
    };
}

fn Wrapped(comptime params: anytype) type {
    return switch (params.len) {
        0 => fn () void,
        1 => fn (params[0]) void,
        else => unreachable,
    };
}

fn report(result: anytype) void {
    switch (@typeInfo(@TypeOf(result))) {
        .void => {},
        .error_union => result catch |err| print("script error: {s}", .{@errorName(err)}),
        else => @compileError("guise callbacks must return void or !void"),
    }
}