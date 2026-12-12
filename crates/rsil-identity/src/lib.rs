//! Ra-Thor Sovereign Identity Lattice (RSIL)
//! Post-Quantum Self-Sovereign Identity for Powrush-MMO
//!
//! This crate provides the core cryptographic primitives for player identity.
//! It is designed to be used by both the native client and sovereign servers.

use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};
use rand::rngs::OsRng;
use std::fmt;

pub mod persist;
pub use persist::IdentityPersist;

/// RSIL Error types
#[derive(Debug)]
pub enum RsilError {
    KeyGenerationFailed,
    InvalidPublicKey,
    SigningFailed,
    VerificationFailed,
}

impl fmt::Display for RsilError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RsilError::KeyGenerationFailed => write!(f, "Failed to generate ML-DSA keypair"),
            RsilError::InvalidPublicKey => write!(f, "Invalid public key"),
            RsilError::SigningFailed => write!(f, "Failed to sign message"),
            RsilError::VerificationFailed => write!(f, "Signature verification failed"),
        }
    }
}

/// A sovereign identity keypair (ML-DSA based)
pub struct SovereignKeypair {
    pub verifying_key: VerifyingKey,
    signing_key: SigningKey,
}

impl SovereignKeypair {
    /// Generate a new post-quantum resistant keypair
    pub fn generate() -> Result<Self, RsilError> {
        // NOTE: In production, replace with actual ML-DSA (Dilithium) implementation
        // This is a placeholder using ed25519 for skeleton purposes.
        // Real implementation will use pq-dilithium or similar.
        let mut csprng = OsRng;
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();

        Ok(Self {
            verifying_key,
            signing_key,
        })
    }

    /// Sign a message (challenge) with the private key
    pub fn sign(&self, message: &[u8]) -> Result<Signature, RsilError> {
        Ok(self.signing_key.sign(message))
    }

    /// Get the public key as bytes
    pub fn public_key_bytes(&self) -> [u8; 32] {
        self.verifying_key.to_bytes()
    }
}

/// Create a Decentralized Identifier (DID) from a public key
/// Format: did:powrush:<base58 or hex of public key>
pub fn create_did(public_key: &[u8]) -> String {
    // In production, use proper multibase / base58btc encoding
    let hex = hex::encode(public_key);
    format!("did:powrush:{}", hex)
}

/// Verify a signature
pub fn verify_signature(
    public_key: &VerifyingKey,
    message: &[u8],
    signature: &Signature,
) -> Result<bool, RsilError> {
    public_key
        .verify(message, signature)
        .map(|_| true)
        .map_err(|_| RsilError::VerificationFailed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_key_generation_and_signing() {
        let keypair = SovereignKeypair::generate().unwrap();
        let message = b"Powrush-MMO test challenge";
        let signature = keypair.sign(message).unwrap();

        let result = verify_signature(&keypair.verifying_key, message, &signature).unwrap();
        assert!(result);
    }

    #[test]
    fn test_did_creation() {
        let keypair = SovereignKeypair::generate().unwrap();
        let did = create_did(&keypair.public_key_bytes());
        assert!(did.starts_with("did:powrush:"));
    }

    // RSIL-EDGE-TESTS-1: edge cases the two tests above do not reach. Tests only.

    #[test]
    fn rsil_e1_tampered_message_is_rejected() {
        let keypair = SovereignKeypair::generate().unwrap();
        let signature = keypair.sign(b"Powrush-MMO challenge 1").unwrap();
        let err = verify_signature(&keypair.verifying_key, b"Powrush-MMO challenge 2", &signature).unwrap_err();
        assert!(matches!(err, RsilError::VerificationFailed));
    }

    #[test]
    fn rsil_e2_signature_from_another_key_is_rejected() {
        let signer = SovereignKeypair::generate().unwrap();
        let other = SovereignKeypair::generate().unwrap();
        let message = b"Powrush-MMO challenge";
        let signature = signer.sign(message).unwrap();
        assert!(matches!(
            verify_signature(&other.verifying_key, message, &signature),
            Err(RsilError::VerificationFailed)
        ));
    }

    #[test]
    fn rsil_e3_flipped_signature_byte_is_rejected() {
        let keypair = SovereignKeypair::generate().unwrap();
        let message = b"Powrush-MMO challenge";
        let mut bytes = keypair.sign(message).unwrap().to_bytes();
        bytes[0] ^= 0x01;
        let bad = Signature::from_bytes(&bytes);
        assert!(verify_signature(&keypair.verifying_key, message, &bad).is_err());
    }

    #[test]
    fn rsil_e4_signing_is_deterministic_and_repeatable() {
        // ed25519 signatures are deterministic: same key and message give the same bytes,
        // and verifying twice (a reconnect replaying the same challenge) gives the same answer.
        let keypair = SovereignKeypair::generate().unwrap();
        let message = b"Powrush-MMO challenge";
        let a = keypair.sign(message).unwrap();
        let b = keypair.sign(message).unwrap();
        assert_eq!(a.to_bytes(), b.to_bytes());
        assert!(verify_signature(&keypair.verifying_key, message, &a).unwrap());
        assert!(verify_signature(&keypair.verifying_key, message, &a).unwrap());
    }

    #[test]
    fn rsil_e5_empty_message_signs_and_verifies() {
        let keypair = SovereignKeypair::generate().unwrap();
        let signature = keypair.sign(b"").unwrap();
        assert!(verify_signature(&keypair.verifying_key, b"", &signature).unwrap());
        assert!(verify_signature(&keypair.verifying_key, b"x", &signature).is_err());
    }

    #[test]
    fn rsil_e6_fresh_keypairs_differ() {
        let a = SovereignKeypair::generate().unwrap();
        let b = SovereignKeypair::generate().unwrap();
        assert_ne!(a.public_key_bytes(), b.public_key_bytes());
        assert_eq!(a.public_key_bytes(), a.verifying_key.to_bytes());
    }

    #[test]
    fn rsil_e7_did_is_lowercase_hex_and_round_trips_to_the_key() {
        let keypair = SovereignKeypair::generate().unwrap();
        let pk = keypair.public_key_bytes();
        let did = create_did(&pk);
        let tail = did.strip_prefix("did:powrush:").unwrap();
        assert_eq!(tail.len(), 64);
        assert!(tail.chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
        assert_eq!(hex::decode(tail).unwrap(), pk.to_vec());
        let back = VerifyingKey::from_bytes(&pk).unwrap();
        assert_eq!(back, keypair.verifying_key);
        assert_eq!(create_did(&pk), did, "same key, same DID");
    }

    #[test]
    fn rsil_e8_did_of_fixed_and_empty_input_is_pinned() {
        assert_eq!(create_did(&[0x00, 0xab, 0xff]), "did:powrush:00abff");
        assert_eq!(create_did(&[]), "did:powrush:");
    }

    #[test]
    fn rsil_e9_error_display_strings_are_pinned() {
        assert_eq!(RsilError::KeyGenerationFailed.to_string(), "Failed to generate ML-DSA keypair");
        assert_eq!(RsilError::InvalidPublicKey.to_string(), "Invalid public key");
        assert_eq!(RsilError::SigningFailed.to_string(), "Failed to sign message");
        assert_eq!(RsilError::VerificationFailed.to_string(), "Signature verification failed");
    }
}
