use std::{
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

/// Default UDP port used by the dedicated server.
pub const SERVER_PORT: u16 = 5000;

/// Lightyear protocol identifier.
///
/// Clients and servers must use the same protocol ID in order to
/// communicate.
pub const PROTOCOL_ID: u64 = 0x1122_3344_5566_7788;

/// Development only.
///
/// Never ship a private key inside a production client.
pub const PRIVATE_KEY: [u8; 32] = [
    0x60, 0x6a, 0xbe, 0x6e, 0xc9, 0x19, 0x10, 0xea, 0x9a, 0x65, 0x62, 0xf6, 0x6f, 0x2b, 0x30, 0xe4,
    0x43, 0x71, 0xd6, 0x2c, 0xd1, 0x99, 0x27, 0x26, 0x6b, 0x3c, 0x60, 0xf4, 0xb7, 0x15, 0xab, 0xa1,
];

/// Fixed networking tick rate.
pub const NETWORK_TICK_RATE: f64 = 60.0;

/// Duration of one networking tick.
pub fn tick_duration() -> Duration {
    Duration::from_secs_f64(1.0 / NETWORK_TICK_RATE)
}

/// Address the dedicated server binds to.
///
/// 0.0.0.0 means "listen on every network interface."
pub fn server_bind_addr() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::UNSPECIFIED, SERVER_PORT))
}
