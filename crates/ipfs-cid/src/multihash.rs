use crate::consts::{SHA2_256, SHA2_512};
use crate::error::CidError;
use crate::models::Multihash;
use sha2::{Digest, Sha256, Sha512};

impl Multihash {
    /// Multihash of `data` with the hash algorithm `code` (e.g. `SHA2_256`).
    pub fn compute(data: &[u8], code: u64) -> Result<Self, CidError> {
        let digest = match code {
            SHA2_256 => {
                let mut hasher = Sha256::new();
                hasher.update(data);
                hasher.finalize().to_vec()
            }
            SHA2_512 => {
                let mut hasher = Sha512::new();
                hasher.update(data);
                hasher.finalize().to_vec()
            }
            _ => return Err(CidError::UnsupportedHashAlgorithm(code)),
        };

        Ok(Multihash {
            code,
            size: digest.len() as u8,
            digest,
        })
    }

    /// Binary multihash: varint code, varint digest length, digest (also the DHT record key).
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.digest.len() + 4);
        let mut varint_buf = unsigned_varint::encode::u64_buffer();
        bytes.extend_from_slice(unsigned_varint::encode::u64(self.code, &mut varint_buf));
        bytes.extend_from_slice(unsigned_varint::encode::u64(
            self.size as u64,
            &mut varint_buf,
        ));
        bytes.extend_from_slice(&self.digest);
        bytes
    }
}
