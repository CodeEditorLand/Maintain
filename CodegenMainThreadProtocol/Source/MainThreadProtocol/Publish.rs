//! # CodegenMainThreadProtocol::MainThreadProtocol::Publish: publish typed MainThreadProtocol rows to the derived-knowledge store
//!
//! ## Contract
//!
//! - `Explicit::Fn`: publish the typed rows to an explicit store path through
//!   `Store::Derived::Publish::Fn`.
//! - `Shared::Fn`: publish the typed rows through `Explicit::Fn` at the shared
//!   derived store path.
//!
//! ## Limits
//!
//! - Publishing only; `Fn::Fn` decides when a real run publishes.
//!
//! Schema index: `Publish` declares its children and owns no definition of its
//! own.

pub mod Explicit;

pub mod Shared;
