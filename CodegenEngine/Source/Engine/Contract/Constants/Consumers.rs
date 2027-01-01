//! # CodegenEngine::Engine::Contract::Constants::Consumers: the consumer directories
//!
//! ## Contract
//!
//! - `Const`: the consumer directories the generated module is placed in.
//!
//! ## Limits
//!
//! - The directory is ignored by its Element's `.gitignore`, so the projection
//!   is generated content that a build regenerates rather than tracked source.

/// The consumer directories the generated module is placed in.
///
/// The directory is ignored by its Element's `.gitignore`, so the projection is
/// generated content that a build regenerates rather than tracked source.
pub const Const: [&str; 1] = ["Element/Wind/Source/Service/Generated"];
