//! # CodegenMainThreadProtocol::MainThreadProtocol::Constants::Renderer: the renderer identity and version
//!
//! ## Contract
//!
//! - `Const`: the renderer identity
//!   `Codegen::Generator::MainThreadProtocol::Render/2` used by the pre-render
//!   cache key.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Constants`;
//!   the parent module owns the shared contract.

/// The renderer identity and version.
pub const Const: &str = "Codegen::Generator::MainThreadProtocol::Render/2";
