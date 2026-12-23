use std::net::SocketAddrV4;

/// Whether a node on the public internet can have this address.
///
/// Follows the [IANA registry](https://www.iana.org/assignments/iana-ipv4-special-registry) and
/// the unstable `Ipv4Addr::is_global`.
pub(crate) fn is_public(address: &SocketAddrV4) -> bool {
    let ip = address.ip();

    let special = match ip.octets() {
        // This network
        [0, ..] => true,
        // Shared address space of carrier grade NATs
        [100, b, ..] => b & 0b1100_0000 == 64,
        // Protocol assignments
        [192, 0, 0, _] => true,
        // 6to4 relays, deprecated
        [192, 88, 99, _] => true,
        // Benchmarks
        [198, b, ..] if b & 0b1111_1110 == 18 => true,
        // Multicast, reserved and broadcast
        [a, ..] => a >= 224,
    };

    address.port() != 0
        && !special
        && !ip.is_private()
        && !ip.is_loopback()
        && !ip.is_link_local()
        && !ip.is_documentation()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_addresses() {
        for address in [
            "0.1.2.3:1",
            "10.0.0.1:1",
            "100.64.0.1:1",
            "100.127.255.255:1",
            "127.0.0.1:1",
            "169.254.1.1:1",
            "172.16.0.1:1",
            "172.31.255.255:1",
            "192.0.0.1:1",
            "192.0.2.1:1",
            "192.88.99.1:1",
            "192.168.1.1:1",
            "198.18.0.1:1",
            "198.19.255.255:1",
            "198.51.100.1:1",
            "203.0.113.1:1",
            "224.0.0.1:1",
            "240.0.0.1:1",
            "255.255.255.255:1",
            "8.8.8.8:0",
        ] {
            assert!(!is_public(&address.parse().unwrap()), "{address}");
        }

        for address in [
            "1.1.1.1:1",
            "8.8.8.8:65535",
            "100.63.255.255:1",
            "100.128.0.1:1",
            "172.32.0.1:1",
            "192.0.1.1:1",
            "198.17.255.255:1",
            "198.20.0.1:1",
            "223.255.255.255:1",
        ] {
            assert!(is_public(&address.parse().unwrap()), "{address}");
        }
    }
}
