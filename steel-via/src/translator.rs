//! Packet translation between a client protocol and the server protocol.

use steel_protocol::translator::PacketTranslator;
use steel_protocol::utils::{ConnectionProtocol, PacketError, RawPacket};

use crate::version::SERVER_PROTOCOL;

/// Passes packets through unchanged when the client speaks the server protocol.
struct IdentityTranslator;

impl PacketTranslator for IdentityTranslator {
    fn client_protocol(&self) -> i32 {
        SERVER_PROTOCOL
    }

    fn translate_inbound(
        &self,
        _phase: ConnectionProtocol,
        packet: RawPacket,
    ) -> Result<Vec<RawPacket>, PacketError> {
        Ok(vec![packet])
    }

    fn translate_outbound(
        &self,
        _phase: ConnectionProtocol,
        packet: RawPacket,
    ) -> Result<Vec<RawPacket>, PacketError> {
        Ok(vec![packet])
    }
}

/// Returns a new translator for a client protocol version.
///
/// Returns `None` when the client protocol is outside the supported range or no
/// translator is registered for it yet. A client that gets `None` cannot connect.
#[must_use]
pub fn translator_for(client_protocol: i32) -> Option<Box<dyn PacketTranslator>> {
    if client_protocol == SERVER_PROTOCOL {
        Some(Box::new(IdentityTranslator))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use steel_protocol::utils::{ConnectionProtocol, RawPacket};

    use super::translator_for;
    use crate::version::SERVER_PROTOCOL;

    #[test]
    fn translates_target_protocol_without_changes() {
        let translator = translator_for(SERVER_PROTOCOL).expect("target has a translator");
        let packet = RawPacket::new(0, vec![1, 2, 3]);
        let translated = translator
            .translate_inbound(ConnectionProtocol::Play, packet)
            .expect("identity translation");
        assert_eq!(translated.len(), 1);
        assert_eq!(translated[0].id, 0);
        assert_eq!(translated[0].payload(), &[1, 2, 3][..]);
    }

    #[test]
    fn has_no_translator_for_older_protocols_yet() {
        assert!(translator_for(766).is_none());
    }
}
