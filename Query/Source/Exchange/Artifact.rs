//! # Query::Exchange::Artifact: the build context, public surface and consumer selection
//!
//! ## Contract
//!
//! - `Compatible::Fn(Producer, Consumer) -> bool`: whether one recorded
//!   observation may be consumed by this build.
//! - `ContextValid::Fn(Context) -> Type<()>`: reject a build context that
//!   cannot scope a record.
//! - `Surface::Fn(Text) -> Type<Vec<String>>`: the public surface of generated
//!   Rust, syntactic only.
//! - `ConsumerRequire::ArtifactConsumerRequire`: a downstream Element's stored
//!   selection.
//!
//! ## Limits
//!
//! - Does not establish compilation or qualification; `Surface::Fn` is
//!   syntactic only.
//!
//! Schema index: `Artifact` declares its four leaves.

pub mod Compatible;

pub mod ConsumerRequire;

pub mod ContextValid;

pub mod Surface;
