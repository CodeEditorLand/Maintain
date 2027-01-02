//! # Provenance::Check::Verify: verify every provenance row, declared digest and recorded manifest row
//!
//! ## Contract
//!
//! - `Fn`, `Fn_From`, `Fn_With`, `Fn_From_With` and `Fn_From_With_Shards`:
//!   the checking entry points over an explicit ledger view, one optional
//!   caller-owned derived read snapshot and optional per-shard verification
//!   results (`Fn_From_With_Shards` returns the results beside the findings).
//! - `Gate`: gate form over the `Fn` findings; succeeds when there are no
//!   findings, otherwise names the first finding with its regeneration step and
//!   the total count.
//! - `Validate_Metadata` (`Certificate_Check_Identity` leaf), `Check_Recorded`,
//!   `Spec`, `Schema_Probe` and `Show`: the row-level metadata/certificate
//!   check, recorded-manifest comparison, row spec, certificate schema probe
//!   and digest display helpers.
//! - `MUST` report every finding in deterministic `(ID, Kind, Path)` order and
//!   never stop at the first one.
//!
//! ## Limits
//!
//! - Read-only; never writes repository artifacts. The parent module owns the
//!   shared contract.

pub mod Certificate_Check_Identity;

pub mod Check_Recorded;

pub mod Fn;

pub mod Fn_From;

pub mod Fn_From_With;

pub mod Fn_From_With_Shards;

pub mod Fn_With;

pub mod Gate;

pub mod Schema_Probe;

pub mod Show;

pub mod Spec;

pub mod Validate_Metadata;
