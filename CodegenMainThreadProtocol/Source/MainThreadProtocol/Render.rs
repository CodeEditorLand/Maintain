//! # CodegenMainThreadProtocol::MainThreadProtocol::Render: render the generated MainThread protocol TypeScript module
//!
//! ## Contract
//!
//! - `TypeScript::Fn`: format the derived rows into the emitted TypeScript
//!   module using the shared pools and positional row encoders.
//! - `JSON::Fn`: pretty-print one JSON value with tab indentation.
//! - `Pool`: build the deduplicated string, payload and guard pools and encode
//!   the positional row values.
//!
//! ## Limits
//!
//! - Rendering only; `Fn::Fn` owns probing the pre-render cache, deriving rows,
//!   writing and publishing.
//!
//! Schema index: `Render` declares its children and owns no definition of its
//! own.

pub mod JSON;

pub mod Pool;

pub mod TypeScript;
