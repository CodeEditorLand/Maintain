//! # DeriveReverse::Reverse::Validate: the target, kind and family checks behind the reverse derivation.
//!
//! ## Contract
//!
//! - `TargetOf`: resolve the `(Shape, Proxy, Authored)` target for one route
//!   key from the dynamic targets, authored bindings or protocol index.
//! - `Split_Alias`: split an `ExtHost*$*` legacy alias key into its prefix and
//!   `$` method.
//! - `KindsOf`: resolve the route kinds for one key from the override, sender
//!   scan or signature.
//! - `Signature_Kinds`: derive the kind from the ext-host method signature.
//! - `FamilyOf`: the family name for one shape union (the first `ExtHost*`
//!   target without its prefix).
//!
//! ## Limits
//!
//! - Does not read files or parse tables; `DeriveReverse::Reverse::Fn::Fn` owns the
//!   derivation and passes the parsed facts in.
//!
//! Because: the validation loop and the helpers share one decision about which
//! target, kind and family a route key has.

#[path = "Validate/FamilyOf.rs"]
pub mod FamilyOf;

#[path = "Validate/KindsOf.rs"]
pub mod KindsOf;

#[path = "Validate/Signature_Kinds.rs"]
pub mod Signature_Kinds;

#[path = "Validate/Split_Alias.rs"]
pub mod Split_Alias;

#[path = "Validate/TargetOf.rs"]
pub mod TargetOf;
