const wit = @import("wit").vanilla_model;

pub const PartTypes = wit.PartTypes;

pub const VanillaPart = struct {
    handle: wit.VanillaPart,

    /// Sets the visibility of this vanilla part.
    ///
    /// Both `null` and `true` mean the part is visible, only
    /// `false` makes the part invisible.
    pub fn setVisible(self: VanillaPart, state: ?bool) void {
        self.handle.setVisible(state);
    }

    /// Alias of `setVisible`.
    pub const visible = setVisible;

    /// Handles get dropped automatically at the end of a callback.
    /// Call this to store the VanillaPart globally, then call `release` when done.
    pub fn keep(self: VanillaPart) VanillaPart {
        self.handle.keep();
        return self;
    }

    pub fn release(self: VanillaPart) void {
        self.handle.deinit();
    }
};

pub fn get(part: PartTypes) VanillaPart {
    return .{ .handle = wit.get(part) };
}