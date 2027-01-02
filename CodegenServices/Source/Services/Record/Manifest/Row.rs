//! # CodegenServices::Services::Record::Manifest::Row: the authored Services.d.ts manifest rows
//!
//! ## Contract
//!
//! - `Fn` in each row leaf returns one authored `Services.d.ts` interface, bag
//!   or derived row verbatim: its name, kind, doc, fact reference, derivation,
//!   members and bag keys.
//! - `Manifest::Fn::Fn` assembles the 48 row leaves in authored manifest order;
//!   `Check::Validate::Fn` resolves their fact references against the Rest
//!   `services` and `schemas` facts.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation: only their fact references are checked
//!   against the fact tree; the TypeScript member text and derived shapes stay
//!   authored in the leaves.
//!
//! Schema index: `Row` declares the authored manifest rows grouped by service
//! domain and owns no definition of its own.

pub mod CelCommentServiceLike;

pub mod CelSearchServiceLike;

pub mod CelServicesProbe;

pub mod CelTextFileServiceLike;

pub mod CelURICtorLike;

pub mod Command;

pub mod Dialog;

pub mod Editor;

pub mod Language;

pub mod Message;

pub mod Notebook;

pub mod Output;

pub mod QuickDiff;

pub mod QuickInput;

pub mod Statusbar;

pub mod Terminal;

pub mod View;

pub mod Webview;
