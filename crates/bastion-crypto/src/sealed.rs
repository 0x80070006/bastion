// SPDX-License-Identifier: GPL-3.0-or-later
//! Anonymous sealed boxes, compatible with libsodium `crypto_box_seal` (used for
//! `PairingHello`, PROTOCOL.md §3.2 step 5).
//!
//! Construction (libsodium `crypto_box_seal`, byte for byte):
//! - `epk, esk` = fresh X25519 key pair;
//! - `k = HSalsa20(X25519(esk, rpk), 0^16)` (`crypto_box_beforenm`);
//! - `n = BLAKE2b-192(epk || rpk)`;
//! - output `epk || XSalsa20-Poly1305(k, n, m)` (`crypto_secretbox_easy`: tag first).
//!
//! Like libsodium, an all-zero X25519 result (low-order point) is rejected.

use crypto_secretbox::aead::Aead;
use crypto_secretbox::aead::generic_array::GenericArray;
use crypto_secretbox::{Kdf, KeyInit, XSalsa20Poly1305};
use zeroize::Zeroizing;

use blake2::Blake2b;
use blake2::digest::Digest;
use blake2::digest::consts::U24;

use crate::identity::ExchangeKeypair;
use crate::{CryptoError, random};

/// Overhead added by a sealed box (ephemeral public key + tag).
pub const OVERHEAD: usize = 32 + 16;

/// Seals `message` to an X25519 public key.
///
/// # Errors
/// [`CryptoError::InvalidKey`] if the recipient key is low-order or encryption fails.
pub fn seal(recipient_exchange: &[u8; 32], message: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let ephemeral = Zeroizing::new(random::bytes::<32>());
    seal_with_ephemeral(recipient_exchange, &ephemeral, message)
}

/// Seals with a caller-provided ephemeral secret (deterministic test vectors only).
pub(crate) fn seal_with_ephemeral(
    recipient_exchange: &[u8; 32],
    ephemeral_secret: &[u8; 32],
    message: &[u8],
) -> Result<Vec<u8>, CryptoError> {
    let ephemeral = ExchangeKeypair::from_secret(ephemeral_secret, 0);
    let ephemeral_public = ephemeral.public();
    let shared = ephemeral
        .diffie_hellman(recipient_exchange)
        .map_err(|_| CryptoError::InvalidKey)?;
    let cipher = secretbox(&shared);
    let nonce = seal_nonce(&ephemeral_public, recipient_exchange);
    let ciphertext = cipher
        .encrypt(GenericArray::from_slice(&nonce), message)
        .map_err(|_| CryptoError::InvalidKey)?;

    let mut out = Vec::with_capacity(OVERHEAD + message.len());
    out.extend_from_slice(&ephemeral_public);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Opens a sealed box with the recipient exchange key.
///
/// # Errors
/// [`CryptoError::DecryptionFailed`].
pub fn open(recipient: &ExchangeKeypair, sealed: &[u8]) -> Result<Vec<u8>, CryptoError> {
    if sealed.len() < OVERHEAD {
        return Err(CryptoError::DecryptionFailed);
    }
    let (ephemeral_public, ciphertext) = sealed.split_at(32);
    let ephemeral_public: [u8; 32] = ephemeral_public
        .try_into()
        .map_err(|_| CryptoError::DecryptionFailed)?;
    let shared = recipient
        .diffie_hellman(&ephemeral_public)
        .map_err(|_| CryptoError::DecryptionFailed)?;
    let nonce = seal_nonce(&ephemeral_public, &recipient.public());
    secretbox(&shared)
        .decrypt(GenericArray::from_slice(&nonce), ciphertext)
        .map_err(|_| CryptoError::DecryptionFailed)
}

/// `crypto_box_beforenm`: `HSalsa20` of the X25519 output with a zero input block.
fn secretbox(shared: &[u8; 32]) -> XSalsa20Poly1305 {
    let key = Zeroizing::new(XSalsa20Poly1305::kdf(
        GenericArray::from_slice(shared),
        &GenericArray::default(),
    ));
    XSalsa20Poly1305::new(&key)
}

/// libsodium `crypto_box_seal` nonce: BLAKE2b-192 of `epk || rpk`.
fn seal_nonce(ephemeral_public: &[u8; 32], recipient_public: &[u8; 32]) -> [u8; 24] {
    let mut hasher = Blake2b::<U24>::new();
    hasher.update(ephemeral_public);
    hasher.update(recipient_public);
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_wrong_recipient() {
        let recipient = ExchangeKeypair::generate(0);
        let sealed = seal(&recipient.public(), b"hello").unwrap();
        assert_eq!(sealed.len(), 5 + OVERHEAD);
        assert_eq!(open(&recipient, &sealed).unwrap(), b"hello");
        assert!(open(&ExchangeKeypair::generate(0), &sealed).is_err());
        assert!(open(&recipient, &sealed[..10]).is_err());
    }

    #[test]
    fn low_order_points_are_rejected() {
        assert_eq!(seal(&[0u8; 32], b"hello"), Err(CryptoError::InvalidKey));
        let recipient = ExchangeKeypair::generate(0);
        let mut forged = vec![0u8; OVERHEAD + 5];
        forged[0] = 1; // u = 1 is a low-order point.
        assert_eq!(
            open(&recipient, &forged),
            Err(CryptoError::DecryptionFailed)
        );
    }
}
