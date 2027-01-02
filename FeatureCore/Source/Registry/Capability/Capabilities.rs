//! # FeatureCore::Registry::Capability::Capabilities: every declared capability, once
//!
//! ## Contract
//!
//! - `Fn`: the capability table accessor with the single-owner capability contract.
//!
//! ## Limits
//!
//! - Pure lookup over the canonical capability table.

/// Every declared tier capability, once.
///
/// One authoritative capability decision per row: `Strategy` names the
/// implementation owner, `Default` names the default routing tier, and
/// `TierGate` names whether the Mountain IPC family is gated by
/// `MountainIPCInvoke`. `FeatureCore::Validate` enforces the agreement:
/// a `Mountain` default is Rust-native at the host boundary, a `Node`
/// default is the upstream TypeScript shim (or another non-native strategy),
/// a `NodeDeferred` default needs an explicit typed `TierRationale`, and
/// every `TierGate::Routed` row is gated by a Common IPC Descriptor
/// `Row::DispatchGate` row mapped through `Route::Tier`. The
/// generated Wind `Tier.ts` defaults, the Mountain tier resolver fallback and
/// the SurfaceDescriptor `Capability`/`Tier` columns all read these rows;
/// no parallel capability table exists.
pub fn Fn() -> &'static [CapabilityRow] { super::Table::Const }

use crate::Model::CapabilityRow;
