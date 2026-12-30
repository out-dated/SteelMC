//! # Steel Via
//!
//! Compatibility layer that lets older Minecraft clients talk to a server that runs the
//! target version pinned in `Cargo.toml`.
//!
//! Every client protocol version in the supported range maps to a [`PacketTranslator`]
//! through [`translator_for`]. A translator converts packets between the client protocol
//! and the server protocol. The target protocol uses an identity translator. Older
//! protocols need a translator that is registered before the server accepts them at
//! handshake.

pub mod packet_ids;
mod translator;
mod version;

pub use steel_protocol::translator::PacketTranslator;
pub use translator::translator_for;

pub use version::{
    MIN_CLIENT_PROTOCOL, ProtocolVersion, SERVER_PROTOCOL, SUPPORTED_VERSIONS, find_version,
    is_supported_client,
};
