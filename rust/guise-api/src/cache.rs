#[cfg(feature = "std")]
type Inner<T> = std::sync::OnceLock<T>;

#[cfg(not(feature = "std"))]
type Inner<T> = core::cell::OnceCell<T>;

pub(crate) struct Slot<T>(Inner<T>);

#[cfg(not(feature = "std"))]
unsafe impl<T: Send + Sync> Sync for Slot<T> {}

impl<T> Slot<T> {
    pub(crate) const fn new() -> Self {
        Self(Inner::new())
    }

    #[inline]
    pub(crate) fn get_or_init(&self, initalize: impl FnOnce() -> T) -> &T {
        self.0.get_or_init(initalize)
    }
}

pub(crate) struct SlotArray<T, const LENGTH: usize>([Slot<T>; LENGTH]);

impl<T, const LENGTH: usize> SlotArray<T, LENGTH> {
    pub(crate) const fn new() -> Self {
        Self([const { Slot::new() }; LENGTH])
    }

    #[inline]
    pub(crate) fn get_or_init(&self, index: usize, initalize: impl FnOnce() -> T) -> &T {
        self.0[index].get_or_init(initalize)
    }
}
