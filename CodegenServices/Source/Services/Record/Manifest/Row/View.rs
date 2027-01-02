//! # CodegenServices::Services::Record::Manifest::Row::View: the authored Services view rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored views, decorations, tree-view or
//!   drag-and-drop controller `Services.d.ts` row verbatim; `Manifest::Fn::Fn`
//!   assembles every row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `View` declares its children and owns no definition of its
//! own.

pub mod CelDecorationsServiceLike;

pub mod CelTreeViewDragAndDropControllerLike;

pub mod CelTreeViewLike;

pub mod CelViewsServiceLike;
