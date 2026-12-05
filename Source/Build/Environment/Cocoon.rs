
//! # Build::Environment::Cocoon: the esbuild-define variable
//!
//! ## What this is
//!
//! The name of the variable that carries the JSON blob of
//! `__LandTier_<Capability>__` replacement tokens.
//!
//! ## Why it exists
//!
//! Two definitions read it: the argument set, which parses the flag, and the
//! orchestration, which forwards the value to the child process so Cocoon's
//! esbuild configuration can merge it. One spelling means the flag and the
//! forwarded variable cannot diverge.
//!
//! ## What it refuses
//!
//! - A derived name: the literal is the shipped contract.
//! - A second reader: the value is passed through, never parsed here.

/// The variable carrying the Cocoon esbuild defines.
pub const Const:&str = "CocoonEsbuildDefine";
