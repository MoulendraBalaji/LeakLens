#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! Platform abstraction layer (traits + desktop/test mocks).
//!
//! Native Android (`jni`/`ndk` Keystore, Camera2, `FLAG_SECURE`, Airlock share
//! intent) and iOS (`objc2-*` Keychain, `AVFoundation`) bindings sit behind these
//! traits in future device-tested builds. All `unsafe` FFI must be logged in
//! `docs/UNSAFE.md`.

/// Platform capability snapshot read from the OS at runtime.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct PlatformCapabilities {
    /// Camera capture available.
    pub camera: bool,
    /// Haptics available.
    pub haptics: bool,
    /// Share sheet/intent available.
    pub share: bool,
    /// Hardware-backed keystore/keychain available.
    pub keystore: bool,
    /// Screen-capture blocking supported (Android `FLAG_SECURE`).
    pub secure_window: bool,
    /// Declared OS permissions read at runtime (never assumed).
    pub declared_permissions: Vec<String>,
}

/// Device-bound keystore contract for the Fingerprint Vault.
pub trait KeyStore {
    /// Loads or creates a 32-byte device-bound master key.
    fn load_or_create_key(&mut self, alias: &str) -> Result<[u8; 32], &'static str>;
    /// Deletes a key alias (used by Wipe/Burn).
    fn delete_key(&mut self, alias: &str) -> Result<(), &'static str>;
}

/// In-memory mock keystore for desktop harnesses and unit tests.
#[derive(Debug, Default)]
pub struct MockKeyStore {
    key: Option<[u8; 32]>,
}

impl KeyStore for MockKeyStore {
    fn load_or_create_key(&mut self, _alias: &str) -> Result<[u8; 32], &'static str> {
        let k = self.key.unwrap_or([0xA5; 32]);
        self.key = Some(k);
        Ok(k)
    }

    fn delete_key(&mut self, _alias: &str) -> Result<(), &'static str> {
        self.key = None;
        Ok(())
    }
}

/// Contract for inspecting declared OS permissions on the PROVE screen.
pub trait PermissionInspector {
    /// Returns the list of declared permissions read from the OS package metadata.
    fn declared_permissions(&self) -> Vec<String>;
}

#[cfg(test)]
mod tests {
    use super::{KeyStore, MockKeyStore, PlatformCapabilities};

    #[test]
    fn default_capabilities_are_conservative() {
        let caps = PlatformCapabilities::default();
        assert!(!caps.camera);
        assert!(!caps.haptics);
        assert!(!caps.share);
        assert!(!caps.keystore);
        assert!(!caps.secure_window);
        assert_eq!(caps.declared_permissions, [] as [String; 0]);
    }

    #[test]
    fn mock_keystore_roundtrips_and_deletes() {
        let mut ks = MockKeyStore::default();
        let k1 = ks.load_or_create_key("vault").unwrap_or([0; 32]);
        let k2 = ks.load_or_create_key("vault").unwrap_or([1; 32]);
        assert_eq!(k1, k2);
        assert!(ks.delete_key("vault").is_ok());
    }
}
