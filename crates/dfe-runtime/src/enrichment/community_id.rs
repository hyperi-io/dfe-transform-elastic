// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Community ID hash algorithm for network flow identification.
//!
//! Implements the Community ID v1 spec for deterministic network flow hashing.
//! Reference: <https://github.com/corelight/community-id-spec>

use std::net::IpAddr;

use base64::{Engine, engine::general_purpose::STANDARD as BASE64};
use sha1::{Digest, Sha1};

/// IANA protocol numbers by the ELEVEN names Elasticsearch's processor knows.
///
/// ONE table behind [`protocol_number`], so the hash and the ICMP port switch
/// the generator emits read the same names.
///
/// The list is CLOSED, and matching it is the whole point: a name off it makes
/// Elasticsearch's processor throw, so a flow logged as `esp` carries no
/// community id at all. Accepting more names than it does invents one.
const PROTOCOLS: &[(&str, u8)] = &[
    ("icmp", PROTO_ICMP),
    ("igmp", 2),
    ("tcp", PROTO_TCP),
    ("udp", PROTO_UDP),
    ("gre", 47),
    ("icmpv6", PROTO_ICMPV6),
    ("ipv6-icmp", PROTO_ICMPV6),
    ("eigrp", 88),
    ("ospf", 89),
    ("pim", 103),
    ("sctp", PROTO_SCTP),
];

/// IANA protocol number from a transport name, or from its decimal number.
///
/// Compared without allocating, because this runs per event. The decimal
/// fallback covers every numeric spelling: `"58"` parses to 58 whatever the
/// table holds, which is how a portless protocol such as VRRP still hashes
/// where the pipeline hands over `network.iana_number`. 255 is reserved and
/// Elasticsearch rejects it, so the number has to fit in 0-254.
fn protocol_number(transport: &str) -> Option<u8> {
    PROTOCOLS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(transport))
        .map(|(_, number)| *number)
        .or_else(|| transport.parse::<u8>().ok().filter(|number| *number < 255))
}

const PROTO_ICMP: u8 = 1;
const PROTO_TCP: u8 = 6;
const PROTO_UDP: u8 = 17;
const PROTO_ICMPV6: u8 = 58;
const PROTO_SCTP: u8 = 132;

/// The ICMP message type that ANSWERS this one, where there is one.
///
/// The spec substitutes type and code for the ports, but a request and its
/// reply must hash to the SAME id -- so a type with a counterpart is stored
/// as `(type, counterpart)` and the pair is ordered like a port pair. A type
/// with no counterpart has no reply to match, so the flow is one-way and is
/// hashed in the direction it arrived.
fn icmp_counterpart(proto: u8, icmp_type: u16) -> Option<u16> {
    let pairs: &[(u16, u16)] = match proto {
        PROTO_ICMP => &[
            (0, 8),   // echo reply / echo
            (9, 10),  // router advertisement / solicitation
            (13, 14), // timestamp / timestamp reply
            (15, 16), // information request / reply
            (17, 18), // address mask request / reply
            (33, 34), // IPv6 where-are-you / i-am-here
            (35, 36), // mobile registration request / reply
            (37, 38), // domain name request / reply
        ],
        PROTO_ICMPV6 => &[
            (128, 129), // echo request / reply
            (130, 131), // multicast listener query / report
            (133, 134), // router solicitation / advertisement
            (135, 136), // neighbor solicitation / advertisement
            (144, 145), // home agent address discovery request / reply
        ],
        _ => return None,
    };
    pairs.iter().find_map(|&(a, b)| match icmp_type {
        t if t == a => Some(b),
        t if t == b => Some(a),
        _ => None,
    })
}

/// An IPv4-mapped IPv6 address as the four bytes it stands for.
///
/// Java hands the processor an `Inet4Address` for `::ffff:10.47.0.122`, so the
/// hash covers four bytes and the flow orders as an IPv4 address. Hashing the
/// sixteen-byte form instead both changes the digest and sorts the pair the
/// other way round, because every IPv6 address outranks every IPv4 one.
fn unmap(address: IpAddr) -> IpAddr {
    match address {
        IpAddr::V6(v6) => v6.to_ipv4_mapped().map_or(address, IpAddr::V4),
        IpAddr::V4(_) => address,
    }
}

/// Compute Community ID v1 hash.
///
/// Follows the spec: `1:<base64(sha1(seed + src_ip + dst_ip + proto + 0 + src_port + dst_port))>`
pub fn community_id_v1(
    src_ip: &str,
    dst_ip: &str,
    src_port: u16,
    dst_port: u16,
    transport: &str,
    seed: u16,
) -> std::result::Result<String, String> {
    let src = unmap(
        src_ip
            .parse()
            .map_err(|e| format!("invalid source IP '{src_ip}': {e}"))?,
    );
    let dst = unmap(
        dst_ip
            .parse()
            .map_err(|e| format!("invalid destination IP '{dst_ip}': {e}"))?,
    );
    let proto =
        protocol_number(transport).ok_or_else(|| format!("unknown transport: {transport}"))?;

    // Elastic's processor demands a real port pair on the transport protocols
    // -- `if (flow.sourcePort < 1 || flow.sourcePort > 65535) throw` -- and an
    // absent port parses to 0 and hits the same check. So a udp flow logged
    // with `(0)` for both ports gets NO id, where hashing the zeroes would
    // have invented one. A `u16` cannot exceed 65535, so 0 is the whole test.
    if matches!(proto, PROTO_TCP | PROTO_UDP | PROTO_SCTP) {
        if src_port == 0 {
            return Err("invalid source port [0]".to_string());
        }
        if dst_port == 0 {
            return Err("invalid destination port [0]".to_string());
        }
    }

    // Only five protocols carry a port pair; for the rest the spec omits the
    // four port bytes rather than hashing zeroes. ICMP substitutes the
    // message type and code, pairing a type with its counterpart so a reply
    // hashes to the same id, and leaving an unpaired type as a one-way flow.
    let ports = match proto {
        PROTO_ICMP | PROTO_ICMPV6 => Some(match icmp_counterpart(proto, src_port) {
            Some(counterpart) => (src_port, counterpart, true),
            None => (src_port, dst_port, false),
        }),
        PROTO_TCP | PROTO_UDP | PROTO_SCTP => Some((src_port, dst_port, true)),
        _ => None,
    };
    let (src_port, dst_port, orderable) = ports.unwrap_or((0, 0, true));

    // Determine ordering: lower IP first, then lower port for tie-breaking
    let (ordered_src, ordered_dst, ordered_src_port, ordered_dst_port) =
        if !orderable || src < dst || (src == dst && src_port < dst_port) {
            (src, dst, src_port, dst_port)
        } else {
            (dst, src, dst_port, src_port)
        };

    let mut hasher = Sha1::new();

    // Seed (2 bytes, big-endian)
    hasher.update(seed.to_be_bytes());

    // Source IP (4 bytes for IPv4, 16 for IPv6)
    match ordered_src {
        IpAddr::V4(ip) => hasher.update(ip.octets()),
        IpAddr::V6(ip) => hasher.update(ip.octets()),
    }

    // Destination IP
    match ordered_dst {
        IpAddr::V4(ip) => hasher.update(ip.octets()),
        IpAddr::V6(ip) => hasher.update(ip.octets()),
    }

    // Protocol (1 byte)
    hasher.update([proto]);

    // Padding (1 byte)
    hasher.update([0u8]);

    // Port pair (2 bytes each, big-endian), only where the protocol has one.
    if ports.is_some() {
        hasher.update(ordered_src_port.to_be_bytes());
        hasher.update(ordered_dst_port.to_be_bytes());
    }

    let hash = hasher.finalize();
    Ok(format!("1:{}", BASE64.encode(hash)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn tcp_basic() {
        let cid = community_id_v1("123.124.125.126", "55.56.57.58", 12345, 80, "TCP", 0).unwrap();
        // Known test vector from the community-id spec
        assert_eq!(cid, "1:9qr9Z1LViXcNwtLVOHZ3CL8MlyM=");
    }

    #[test]
    fn tcp_reversed() {
        // Reversing src/dst should give the same community ID
        let cid1 = community_id_v1("1.2.3.4", "5.6.7.8", 1000, 80, "TCP", 0).unwrap();
        let cid2 = community_id_v1("5.6.7.8", "1.2.3.4", 80, 1000, "TCP", 0).unwrap();
        assert_eq!(cid1, cid2);
    }

    #[test]
    fn udp_basic() {
        let cid = community_id_v1("1.2.3.4", "5.6.7.8", 1234, 5678, "UDP", 0).unwrap();
        assert!(cid.starts_with("1:"));
        assert!(cid.len() > 5);
    }

    #[test]
    fn iana_number_string() {
        // Protocol can be specified as IANA number string
        let cid1 = community_id_v1("1.2.3.4", "5.6.7.8", 80, 443, "TCP", 0).unwrap();
        let cid2 = community_id_v1("1.2.3.4", "5.6.7.8", 80, 443, "6", 0).unwrap();
        assert_eq!(cid1, cid2);
    }

    /// A destination-unreachable (type 3) has no counterpart, so the flow is
    /// hashed one-way. The id is the Community ID reference implementation's
    /// (pycommunityid) for the same flow.
    #[test]
    fn icmp_without_a_counterpart_is_one_way() {
        let cid = community_id_v1("192.0.2.1", "198.51.100.5", 3, 1, "icmp", 0).unwrap();
        assert_eq!(cid, "1:8/umfqCQF5APY5DKIWML6FFbPhQ=");
    }

    /// An echo and its reply are the same flow, so they hash the same.
    #[test]
    fn an_icmp_echo_and_its_reply_hash_alike() {
        let echo = community_id_v1("1.2.3.4", "5.6.7.8", 8, 0, "icmp", 0).unwrap();
        let reply = community_id_v1("5.6.7.8", "1.2.3.4", 0, 0, "icmp", 0).unwrap();
        assert_eq!(echo, reply);
    }

    /// IGMP has no ports, and hashing a zero pair in their place yields a
    /// different id from the reference implementation's (pycommunityid).
    #[test]
    fn a_protocol_without_ports_omits_the_port_bytes() {
        let cid = community_id_v1("192.0.2.10", "224.0.0.22", 0, 0, "igmp", 0).unwrap();
        assert_eq!(cid, "1:xiviNiFKvUdlceTUn8b2yIf4CK4=");
    }

    /// Verbatim from `testdata/compat/cisco_ios/log/test-asr920`: an ACL deny
    /// logging `81.2.69.192(0) -> 224.0.0.252(0)` over udp. Elasticsearch
    /// throws on the zero port and the pipeline's `ignore_failure` swallows
    /// it, so the event carries no community id at all.
    #[test]
    fn a_transport_flow_with_a_zero_port_gets_no_id() {
        let err = community_id_v1("81.2.69.192", "224.0.0.252", 0, 0, "udp", 0)
            .expect_err("a udp flow with no ports must not hash");
        assert!(err.contains("source port"), "{err}");
    }

    /// Its neighbour in the same fixture is VRRP, which is not a transport
    /// protocol, so it needs no ports and still hashes. The id is the one
    /// Elasticsearch 9.2.2 produced for that event.
    #[test]
    fn a_portless_protocol_still_hashes() {
        let cid = community_id_v1("89.160.20.112", "224.0.0.18", 0, 0, "112", 0).unwrap();
        assert_eq!(cid, "1:yTOnBBP4TTf0EyFmw0nUNwq2Tgo=");
    }

    #[test]
    fn invalid_ip() {
        let result = community_id_v1("not-an-ip", "5.6.7.8", 80, 443, "TCP", 0);
        assert!(result.is_err());
    }

    /// Both spellings of `ICMPv6` Elasticsearch accepts name the same protocol,
    /// on the hash and on the field switch alike.
    #[test]
    fn the_icmpv6_spellings_all_name_protocol_58() {
        for spelling in ["icmpv6", "ICMPv6", "ipv6-icmp", "IPv6-ICMP", "58"] {
            assert_eq!(protocol_number(spelling), Some(58), "{spelling}");
        }
    }

    /// A name Elasticsearch's processor does not know throws there, so the
    /// event carries no community id -- `esp` is the one iptables logs, and
    /// `icmp6` reads like a spelling of 58 without being one.
    #[test]
    fn a_transport_name_elasticsearch_rejects_gets_no_id() {
        for spelling in ["esp", "ah", "hopopt", "rsvp", "vrrp", "icmp6"] {
            assert_eq!(protocol_number(spelling), None, "{spelling}");
        }
        let err = community_id_v1("192.168.110.116", "192.168.2.25", 0, 0, "esp", 0)
            .expect_err("esp is not a transport protocol Elasticsearch knows");
        assert!(err.contains("esp"), "{err}");
    }

    /// 255 is reserved and Elasticsearch's own range check stops at 254.
    #[test]
    fn the_reserved_protocol_number_is_rejected() {
        assert_eq!(protocol_number("254"), Some(254));
        assert_eq!(protocol_number("255"), None);
    }

    /// Verbatim from `testdata/compat/system/security/test-5152`: Windows logs
    /// the source as an IPv4-mapped IPv6 address, and Elasticsearch hashes the
    /// four bytes it stands for.
    #[test]
    fn an_ipv4_mapped_address_hashes_as_ipv4() {
        let mapped = community_id_v1(
            "::ffff:10.47.0.122",
            "255.255.255.255",
            58231,
            1947,
            "udp",
            0,
        )
        .unwrap();
        assert_eq!(mapped, "1:FgoAQGl+ATfnW8e628q6RGGOh/I=");
        assert_eq!(
            mapped,
            community_id_v1("10.47.0.122", "255.255.255.255", 58231, 1947, "udp", 0).unwrap()
        );
    }
}
