//! Packet translation between a client protocol and the server protocol.

use steel_protocol::utils::{PacketError, RawPacket};

use crate::version::SERVER_PROTOCOL;

/// Converts packets between one client protocol and the server protocol.
pub trait PacketTranslator: Send + Sync {
    /// The client protocol handled by this translator.
    fn client_protocol(&self) -> i32;

    /// Converts a packet received from the client to the server protocol.
    ///
    /// # Errors
    /// Returns an error when the packet cannot be translated.
    fn translate_inbound(&self, packet: RawPacket) -> Result<RawPacket, PacketError>;

    /// Converts a packet sent to the client to the client protocol.
    ///
    /// # Errors
    /// Returns an error when the packet cannot be translated.
    fn translate_outbound(&self, packet: RawPacket) -> Result<RawPacket, PacketError>;
}

/// Passes packets through unchanged when the client speaks the server protocol.
struct IdentityTranslator;

impl PacketTranslator for IdentityTranslator {
    fn client_protocol(&self) -> i32 {
        SERVER_PROTOCOL
    }

    fn translate_inbound(&self, packet: RawPacket) -> Result<RawPacket, PacketError> {
        Ok(packet)
    }

    fn translate_outbound(&self, packet: RawPacket) -> Result<RawPacket, PacketError> {
        Ok(packet)
    }
}

static IDENTITY: IdentityTranslator = IdentityTranslator;

/// Returns the translator for a client protocol version.
///
/// Returns `None` when the client protocol is outside the supported range or no
/// translator is registered for it yet. A client that gets `None` cannot connect.
#[must_use]
pub const fn translator_for(client_protocol: i32) -> Option<&'static dyn PacketTranslator> {
    if client_protocol == SERVER_PROTOCOL {
        let translator: &'static dyn PacketTranslator = &IDENTITY;
        Some(translator)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use steel_protocol::utils::RawPacket;

    use super::translator_for;
    use crate::version::SERVER_PROTOCOL;

    #[test]
    fn translates_target_protocol_without_changes() {
        let translator = translator_for(SERVER_PROTOCOL).expect("target has a translator");
        let packet = RawPacket::new(0, vec![1, 2, 3]);
        let translated = translator
            .translate_inbound(packet)
            .expect("identity translation");
        assert_eq!(translated.id, 0);
        assert_eq!(translated.payload(), &[1, 2, 3][..]);
    }

    #[test]
    fn has_no_translator_for_older_protocols_yet() {
        assert!(translator_for(766).is_none());
    }
}
