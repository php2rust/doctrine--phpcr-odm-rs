//! Proxies: documents that load their values on the first use.
//!
//! Upstream: none

pub mod exception;
mod proxy_factory;

pub use proxy_factory::ProxyFactory;
