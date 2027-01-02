//! # CodegenServices::Services::Record::Manifest::Row::Notebook: the authored Services notebook rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored notebook service, editor, widget,
//!   kernel or renderer-messaging `Services.d.ts` row verbatim;
//!   `Manifest::Fn::Fn` assembles every row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Notebook` declares its children and owns no definition of its
//! own.

pub mod CelNotebookEditorModelResolverServiceLike;

pub mod CelNotebookEditorServiceLike;

pub mod CelNotebookEditorWidgetLike;

pub mod CelNotebookKernelLike;

pub mod CelNotebookKernelServiceLike;

pub mod CelNotebookRendererMessagingServiceLike;

pub mod CelNotebookServiceLike;
