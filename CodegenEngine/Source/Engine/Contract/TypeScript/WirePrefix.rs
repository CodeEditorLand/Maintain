//! # CodegenEngine::Engine::Contract::TypeScript::WirePrefix: the local filesystem wire prefix
//!
//! ## Contract
//!
//! - `Const`: the wire prefix Land gives the local filesystem channel.
//! - `MUST` declare the wire prefix once (Land policy, not an upstream fact).
//!
//! ## Limits
//!
//! - This is a declared Land policy: upstream names the channel, Land decides
//!   which Mountain wire prefix carries it.

/// The wire prefix Land gives the local filesystem channel.
///
/// This is a declared Land policy: upstream names the channel, Land decides
/// which Mountain wire prefix carries it.
pub const Const: &str = "file";
