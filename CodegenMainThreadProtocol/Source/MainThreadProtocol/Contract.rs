//! # CodegenMainThreadProtocol::MainThreadProtocol::Contract: validate the derived method contracts and authored payload mappings
//!
//! ## Contract
//!
//! - `Validate::Fn`: validate one derived method contract row against the
//!   owner, reply, side-effect, event-forwarding, origin, raw-relay,
//!   mountain-forward, reply-routing, split, refresh, provider-id, object-key
//!   and guard rules.
//! - `Payload::Fn`: validate one authored payload mapping against the upstream
//!   parameters and project it to the JSON payload mapping.
//! - `RefreshRoute::Fn`, `Owner::Fn`, `SideEffect::Fn`, `EventForwarding::Fn`
//!   and `Origin::Fn`: the field-rule validators shared by `Validate::Fn` and
//!   the derivation.
//!
//! ## Limits
//!
//! - Pure validation only; `Fn::Fn` owns reading the facts, invoking the checks
//!   and refusing before rendering.
//!
//! Schema index: `Contract` declares its children and owns no definition of its
//! own.

pub mod EventForwarding;

pub mod Origin;

pub mod Owner;

pub mod Payload;

pub mod RefreshRoute;

pub mod SideEffect;

pub mod Validate;
