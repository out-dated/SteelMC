//! Packet translation between older client protocols and the server protocol.

use crate::utils::{ConnectionProtocol, PacketError, RawPacket};

/// Converts packets between one client protocol and the server protocol.
pub trait PacketTranslator: Send + Sync {
    /// Returns the client protocol handled by this translator.
    fn client_protocol(&self) -> i32;

    /// Converts a packet received from the client into server-protocol packets.
    ///
    /// Returns an empty list to drop the packet.
    ///
    /// # Errors
    /// Returns an error when the packet cannot be translated.
    fn translate_inbound(
        &self,
        phase: ConnectionProtocol,
        packet: RawPacket,
    ) -> Result<Vec<RawPacket>, PacketError>;

    /// Converts a packet sent by the server into client-protocol packets.
    ///
    /// Returns an empty list to drop the packet.
    ///
    /// # Errors
    /// Returns an error when the packet cannot be translated.
    fn translate_outbound(
        &self,
        phase: ConnectionProtocol,
        packet: RawPacket,
    ) -> Result<Vec<RawPacket>, PacketError>;
}
