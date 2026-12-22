//! DuckDB extension exposing IPv4/IPv6 address parsing into the raw binary
//! representation (4 bytes for IPv4, 16 bytes for IPv6).
//!
//! The pure-Rust parsing logic lives in `ip`; the matching FFI code
//! lives in `ip::scalar`. INET-input variants (feature-gated on `inet-interop`)
//! live in `inet` / `inet::scalar`.

mod ip;

#[cfg(feature = "inet-interop")]
mod inet;

use quack_rs::connection::Connection;
use quack_rs::error::ExtensionError;

use ip::scalar::{Blob, register_varchar_fn};

/// Registers all functions exposed by this extension.
///
/// # Safety
///
/// `con` must reference a valid DuckDB connection for the duration of the call.
unsafe fn register_all(con: &Connection) -> Result<(), ExtensionError> {
    unsafe {
        register_varchar_fn(con, "ipv6_to_binary", |s| ip::ipv6_to_bytes(s).map(Blob))?;
        register_varchar_fn(con, "ipv4_to_binary", |s| ip::ipv4_to_bytes(s).map(Blob))?;
        register_varchar_fn(con, "is_global_ipv6", ip::is_global_ipv6)?;
        register_varchar_fn(con, "is_global_ipv4", ip::is_global_ipv4)?;
        register_varchar_fn(con, "ip_to_binary", ip::ip_to_bytes)?;
        register_varchar_fn(con, "ip_family", ip::ip_family)?;

        #[cfg(feature = "inet-interop")]
        inet::register(con)?;
    }
    Ok(())
}

quack_rs::entry_point_v2!(duckdb_ip_extension_init_c_api, |con| register_all(con));
