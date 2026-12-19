const guise = @import("guise");

const vanilla_model = guise.vanilla_model;

comptime {
    guise.register(@This());
}

pub fn init() void {
    guise.print("Hello, {s}!", .{"guise"});
    vanilla_model.get(.all).setVisible(false);
}