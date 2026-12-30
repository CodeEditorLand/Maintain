//! # DeriveTransport::Transport::Path: the store and generated-table locations the transport derivation reads.
//!
//! ## Contract
//!
//! - `StorePath`: the store path used to locate the generated fact tree.
//! - `MainThreadProtocolPath`: the generated MainThread protocol method
//!   inventory path retained as a declared-input evidence path; the transport
//!   derivation reads the typed `Derived::MainThreadProtocol` rows instead.
//! - `EffectClaimsPath`: the generated Mountain effect claim table.
//!
//! ## Limits
//!
//! - Holds locations only; `DeriveTransport::Transport::Fn::Fn` owns the derivation.
//!
//! Because: the fact tree and generated cross-check tables are one authored
//! statement shared by the derivation and its audit.

#[path = "Path/EffectClaimsPath.rs"]
pub mod EffectClaimsPath;

#[path = "Path/MainThreadProtocolPath.rs"]
pub mod MainThreadProtocolPath;

#[path = "Path/StorePath.rs"]
pub mod StorePath;
