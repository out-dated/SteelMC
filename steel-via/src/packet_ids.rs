//! Packet ID maps between the server protocol and older client protocols.

use steel_protocol::utils::ConnectionProtocol;

include!(concat!(env!("OUT_DIR"), "/generated_packet_ids.rs"));

/// Maps a serverbound packet ID from Minecraft 26.2 to its Minecraft 26.3 packet ID.
///
/// Returns `None` when the packet has no direct Minecraft 26.3 ID equivalent.
#[must_use]
pub fn serverbound_26_2_to_26_3(phase: ConnectionProtocol, id: i32) -> Option<i32> {
    let table = match phase {
        ConnectionProtocol::Handshake => SERVERBOUND_HANDSHAKE_26_2_TO_26_3,
        ConnectionProtocol::Status => SERVERBOUND_STATUS_26_2_TO_26_3,
        ConnectionProtocol::Login => SERVERBOUND_LOGIN_26_2_TO_26_3,
        ConnectionProtocol::Config => SERVERBOUND_CONFIG_26_2_TO_26_3,
        ConnectionProtocol::Play => SERVERBOUND_PLAY_26_2_TO_26_3,
    };
    remap(table, id)
}

/// Maps a clientbound packet ID from Minecraft 26.3 to its Minecraft 26.2 packet ID.
///
/// Returns `None` when the packet has no direct Minecraft 26.2 ID equivalent.
#[must_use]
pub fn clientbound_26_3_to_26_2(phase: ConnectionProtocol, id: i32) -> Option<i32> {
    let table = match phase {
        ConnectionProtocol::Handshake => return None,
        ConnectionProtocol::Status => CLIENTBOUND_STATUS_26_3_TO_26_2,
        ConnectionProtocol::Login => CLIENTBOUND_LOGIN_26_3_TO_26_2,
        ConnectionProtocol::Config => CLIENTBOUND_CONFIG_26_3_TO_26_2,
        ConnectionProtocol::Play => CLIENTBOUND_PLAY_26_3_TO_26_2,
    };
    remap(table, id)
}

fn remap(table: &[i32], id: i32) -> Option<i32> {
    let index = usize::try_from(id).ok()?;
    let mapped = *table.get(index)?;
    (mapped >= 0).then_some(mapped)
}

#[cfg(test)]
mod tests {
    use steel_protocol::utils::ConnectionProtocol;

    use super::{clientbound_26_3_to_26_2, serverbound_26_2_to_26_3};

    #[test]
    fn remaps_serverbound_play_ids() {
        // 26.2 swing is 26.3 punch.
        assert_eq!(
            serverbound_26_2_to_26_3(ConnectionProtocol::Play, 63),
            Some(46)
        );
        // recipe_book_change_settings moves from 46 to 47.
        assert_eq!(
            serverbound_26_2_to_26_3(ConnectionProtocol::Play, 46),
            Some(47)
        );
    }

    #[test]
    fn remaps_clientbound_ids() {
        assert_eq!(
            clientbound_26_3_to_26_2(ConnectionProtocol::Config, 11),
            Some(10)
        );
        assert_eq!(
            clientbound_26_3_to_26_2(ConnectionProtocol::Play, 45),
            Some(44)
        );
        assert_eq!(
            clientbound_26_3_to_26_2(ConnectionProtocol::Play, 143),
            Some(140)
        );
    }

    #[test]
    fn rejects_packets_without_a_26_2_equivalent() {
        // post_effects is new in 26.3.
        assert!(clientbound_26_3_to_26_2(ConnectionProtocol::Play, 83).is_none());
        assert!(clientbound_26_3_to_26_2(ConnectionProtocol::Config, 10).is_none());
    }
}
