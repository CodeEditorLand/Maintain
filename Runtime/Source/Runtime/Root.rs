//! # Runtime::Root: find the Land root
//!
//! ## Contract
//!
//! - `Fn::Fn() -> Type<PathBuf>`: starts at `MAINTAIN_ROOT`, or the working
//!   directory when that is unset, canonicalizes it without a Windows verbatim
//!   prefix (`\\?\`), and walks up to the first directory that holds
//!   `Marker::Const`.
//! - `MUST` return the first directory holding `Marker::Const`, never its
//!   parent.
//! - `MUST NOT` read `CARGO_MANIFEST_DIR`: the answer depends on where the
//!   binary is started, not on this crate's depth in the tree.
//! - Refuses a start that is neither `MAINTAIN_ROOT` nor a readable working
//!   directory (mechanism: `Enum::Refused` in `Fn::Fn`).
//! - Refuses a walk that reaches the file-system root without `Marker::Const`
//!   (mechanism: `Enum::Refused` in the `None` parent arm).
//!
//! ## Limits
//!
//! - Does not verify that `Marker::Const` is a workspace manifest; it checks
//!   only that the file exists.
//!
//! Implementation detail: `Marker::Const` names the file whose presence marks
//! the root, and `Fn::Fn` is its only reader. The marker is the workspace
//! manifest only the Land root owns; `Policy.json` was retired, and a per-crate
//! file such as `Cargo.toml` would stop the walk inside an Element.
//!
//! Schema index: `Root` declares its two leaves.

#[path = "Root/Fn.rs"]
pub mod Fn;

#[path = "Root/Marker.rs"]
pub mod Marker;
