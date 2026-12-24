//! # Derive::Transport::Path: the store and generated-table locations the transport derivation reads.
//!
//! ## Contract
//!
//! - `StorePath`: the store path used to locate the generated fact tree.
//! - `MainContextPath`: the generated MainContext table.
//! - `EffectClaimsPath`: the generated Mountain effect claim table.
//!
//! ## Limits
//!
//! - Holds locations only; `Derive::Transport::Fn::Fn` owns the derivation.
//!
//! Because: the fact tree and generated cross-check tables are one authored
//! statement shared by the derivation and its audit.

pub mod EffectClaimsPath;

pub mod MainContextPath;

pub mod StorePath;
