//! EHR security layer over the IPFS node: did:key from the node key, password-protected key
//! store, OpenPGP (encryption + signature) and contact cards.
//! The `ipfs-*` crates do not depend on this crate; they only see plain bytes made here.
pub mod card;
pub mod consts;
pub mod envelope;
pub mod error;
pub mod identity;
pub mod keystore;
pub mod models;
pub mod pgp;
pub mod utils;

pub use error::SecurityError;
pub use identity::peer_id_from_did;
pub use models::{CardPayload, ContactCard, Identity, Signed};
