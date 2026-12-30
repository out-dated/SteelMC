//! Supported Minecraft protocol versions.

use steel_registry::packets::CURRENT_MC_PROTOCOL;
use steel_utils::MC_VERSION;

/// The oldest client protocol version accepted by the compatibility layer: Minecraft 1.12.
pub const MIN_CLIENT_PROTOCOL: i32 = 335;

/// The protocol version the server speaks.
pub const SERVER_PROTOCOL: i32 = CURRENT_MC_PROTOCOL;

/// A Minecraft release with its own protocol version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProtocolVersion {
    /// The numeric protocol version the client sends in its handshake.
    pub protocol: i32,
    /// The Minecraft version name shown to players.
    pub name: &'static str,
}

/// Every release from Minecraft 1.12 up to the server target, ordered by protocol version.
///
/// Protocol numbers and release names follow the `ViaVersion` `ProtocolVersion` table.
pub const SUPPORTED_VERSIONS: &[ProtocolVersion] = &[
    ProtocolVersion {
        protocol: 335,
        name: "1.12",
    },
    ProtocolVersion {
        protocol: 338,
        name: "1.12.1",
    },
    ProtocolVersion {
        protocol: 340,
        name: "1.12.2",
    },
    ProtocolVersion {
        protocol: 393,
        name: "1.13",
    },
    ProtocolVersion {
        protocol: 401,
        name: "1.13.1",
    },
    ProtocolVersion {
        protocol: 404,
        name: "1.13.2",
    },
    ProtocolVersion {
        protocol: 477,
        name: "1.14",
    },
    ProtocolVersion {
        protocol: 480,
        name: "1.14.1",
    },
    ProtocolVersion {
        protocol: 485,
        name: "1.14.2",
    },
    ProtocolVersion {
        protocol: 490,
        name: "1.14.3",
    },
    ProtocolVersion {
        protocol: 498,
        name: "1.14.4",
    },
    ProtocolVersion {
        protocol: 573,
        name: "1.15",
    },
    ProtocolVersion {
        protocol: 575,
        name: "1.15.1",
    },
    ProtocolVersion {
        protocol: 578,
        name: "1.15.2",
    },
    ProtocolVersion {
        protocol: 735,
        name: "1.16",
    },
    ProtocolVersion {
        protocol: 736,
        name: "1.16.1",
    },
    ProtocolVersion {
        protocol: 751,
        name: "1.16.2",
    },
    ProtocolVersion {
        protocol: 753,
        name: "1.16.3",
    },
    ProtocolVersion {
        protocol: 754,
        name: "1.16.4-1.16.5",
    },
    ProtocolVersion {
        protocol: 755,
        name: "1.17",
    },
    ProtocolVersion {
        protocol: 756,
        name: "1.17.1",
    },
    ProtocolVersion {
        protocol: 757,
        name: "1.18-1.18.1",
    },
    ProtocolVersion {
        protocol: 758,
        name: "1.18.2",
    },
    ProtocolVersion {
        protocol: 759,
        name: "1.19",
    },
    ProtocolVersion {
        protocol: 760,
        name: "1.19.1-1.19.2",
    },
    ProtocolVersion {
        protocol: 761,
        name: "1.19.3",
    },
    ProtocolVersion {
        protocol: 762,
        name: "1.19.4",
    },
    ProtocolVersion {
        protocol: 763,
        name: "1.20-1.20.1",
    },
    ProtocolVersion {
        protocol: 764,
        name: "1.20.2",
    },
    ProtocolVersion {
        protocol: 765,
        name: "1.20.3-1.20.4",
    },
    ProtocolVersion {
        protocol: 766,
        name: "1.20.5-1.20.6",
    },
    ProtocolVersion {
        protocol: 767,
        name: "1.21-1.21.1",
    },
    ProtocolVersion {
        protocol: 768,
        name: "1.21.2-1.21.3",
    },
    ProtocolVersion {
        protocol: 769,
        name: "1.21.4",
    },
    ProtocolVersion {
        protocol: 770,
        name: "1.21.5",
    },
    ProtocolVersion {
        protocol: 771,
        name: "1.21.6",
    },
    ProtocolVersion {
        protocol: 772,
        name: "1.21.7-1.21.8",
    },
    ProtocolVersion {
        protocol: 773,
        name: "1.21.9-1.21.10",
    },
    ProtocolVersion {
        protocol: 774,
        name: "1.21.11",
    },
    ProtocolVersion {
        protocol: 775,
        name: "26.1-26.1.2",
    },
    ProtocolVersion {
        protocol: 776,
        name: "26.2",
    },
    ProtocolVersion {
        protocol: SERVER_PROTOCOL,
        name: MC_VERSION,
    },
];

/// Finds the supported release for a numeric protocol version.
#[must_use]
pub const fn find_version(protocol: i32) -> Option<&'static ProtocolVersion> {
    let mut index = 0;
    while index < SUPPORTED_VERSIONS.len() {
        if SUPPORTED_VERSIONS[index].protocol == protocol {
            return Some(&SUPPORTED_VERSIONS[index]);
        }
        index += 1;
    }
    None
}

/// Returns `true` when a client protocol version is in the supported range.
#[must_use]
pub const fn is_supported_client(protocol: i32) -> bool {
    protocol >= MIN_CLIENT_PROTOCOL && protocol <= SERVER_PROTOCOL
}

#[cfg(test)]
mod tests {
    use steel_utils::MC_VERSION;

    use super::{MIN_CLIENT_PROTOCOL, SERVER_PROTOCOL, find_version, is_supported_client};

    #[test]
    fn finds_release_versions() {
        let oldest = find_version(335).expect("1.12 is supported");
        assert_eq!(oldest.name, "1.12");
        let target = find_version(SERVER_PROTOCOL).expect("the server target is supported");
        assert_eq!(target.name, MC_VERSION);
    }

    #[test]
    fn rejects_versions_outside_the_range() {
        assert!(is_supported_client(MIN_CLIENT_PROTOCOL));
        assert!(is_supported_client(SERVER_PROTOCOL));
        assert!(!is_supported_client(MIN_CLIENT_PROTOCOL - 1));
        assert!(!is_supported_client(SERVER_PROTOCOL + 1));
        assert!(find_version(SERVER_PROTOCOL + 1).is_none());
    }
}
