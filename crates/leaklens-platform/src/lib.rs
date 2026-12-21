#![deny(missing_docs)]
//! Platform abstraction layer.
//!
//! `unsafe` is allowed only in tightly scoped platform FFI modules (future
//! stages) and must be documented in `docs/UNSAFE.md`.

/// Platform capability snapshot stub.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlatformCapabilities {
    /// Camera capture available.
    pub camera: bool,
    /// Haptics available.
    pub haptics: bool,
    /// Share sheet/intent available.
    pub share: bool,
}

#[cfg(test)]
mod tests {
    use super::PlatformCapabilities;

    #[test]
    fn default_capabilities_are_conservative() {
        let caps = PlatformCapabilities::default();
        assert!(!caps.camera);
        assert!(!caps.haptics);
        assert!(!caps.share);
    }
}
