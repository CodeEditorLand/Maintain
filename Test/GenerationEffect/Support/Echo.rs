//! # Test::GenerationEffect::Support::Echo: A minimal artifact kind that echoes its model into a comment.

/// A minimal artifact kind that echoes its model into a comment.
pub(crate) struct SupportEchoRow;

#[path = "Echo/ImplKind.rs"]
pub mod ImplKind;
