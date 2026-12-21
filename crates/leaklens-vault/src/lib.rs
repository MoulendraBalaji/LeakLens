#![forbid(unsafe_code)]
#![deny(missing_docs)]
//! Fingerprint vault stubs.
//!
//! Stage 6 will store only keyed hashes of user-registered secrets.

/// Vault status stub.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultState {
    /// No vault initialized.
    Uninitialized,
    /// Vault initialized.
    Ready,
}

#[cfg(test)]
mod tests {
    use super::VaultState;

    #[test]
    fn vault_state_exists() {
        assert_ne!(VaultState::Uninitialized, VaultState::Ready);
    }
}
