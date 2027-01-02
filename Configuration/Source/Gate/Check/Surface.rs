//! # Gate::Check::Surface: Surface category router
//!
//! ## Contract
//!
//! - Declares the `Surface` categories `Checks` (the public effect-claims,
//!   track-model and services-parity checks), `Internal` (the restricted
//!   generated-source, gate-file, codegen, fixture and factory checks); each
//!   category router declares its children from `Surface/<Child>.rs`.
//! - Public re-export contract: `pub use Checks::*;` preserves every old path
//!   `Surface::<Child>`.
//! - Restricted re-export contract: `pub(in crate::Gate) use Internal::*;`
//!   preserves every old path `Surface::<Child>` at the original visibility
//!   inside `crate::Gate`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.
//! - Migration status: the two `pub use` facades stay until the no-pub-use
//!   lane rewrites all `Gate::Check::Surface::<Child>` callers. Static count:
//!   67 non-doc references across 31 files; 54 are inside `Gate` (including
//!   `Gate/Checks.rs`) and 13 are outside the Gate owner (`Validate/Check/
//!   Environment_Registry.rs` 3, `Build/Resolution/Profile_Descriptor/
//!   Invariants.rs` 2, `CodegenServices` 2, `DeriveTransport` 1, `Codegen/
//!   Engine/All*` 3, `Maintain/Test` 2), plus 112 docs references. Migrating
//!   them needs `Internal` to become `pub(in crate::Gate)`-visible for direct
//!   child paths and the callers updated in the same change; recorded as the
//!   Surface no-pub-use follow-up.
//! - task-158: migration was not performed here because task-38 owns
//!   `Gate/Checks.rs`, `Gate/Stage.rs` and `Template_Check.rs`, and 13 callers
//!   live in Validate/Build/CodegenServices/DeriveTransport/Maintain-Test files
//!   outside this lane; the next lane migrates the callers and drops the two
//!   facades in one change.
//! - task-160: reconfirmed blocked (task-38 still owns the adjacent Gate
//!   files and the 13 out-of-Gate callers remain outside the test/Format/Gate
//!   write scope); migration stays in the residual follow-up.

pub mod Checks;

mod Internal;

pub use Checks::*;
pub(in crate::Gate) use Internal::*;
