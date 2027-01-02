//! # CodegenMainThreadProtocol::MainThreadProtocolInference: infer MainThread wire, payload and ambiguity overlays from upstream facts and Mountain customers
//!
//! ## Contract
//!
//! - `Infer::Fn(LandRoot:&Path, Facts:&Store::Upstream::VSCodeProtocol::Fact,
//!   Policy:&Policy::MainThreadProtocolPolicy) -> Result<Inference, String>`:
//!   derives the default wire name for every upstream `MainThread*Shape` method
//!   from the typed Rest protocol rows (`Store::Upstream::VSCodeProtocol`),
//!   including methods inherited through upstream interface heritage, derives
//!   shape-qualified ambiguity names from Mountain's accepted wire vocabulary,
//!   infers every wire override that has exactly one Mountain-backed candidate,
//!   infers payload shapes from parameter type markers and Mountain field
//!   readers, and derives legacy payload aliases by matching legacy wire names
//!   to canonical methods.
//! - Every remaining authored wire/payload/legacy row is returned as a typed
//!   exception carrying the policy provenance path and reason, and is validated
//!   against upstream facts and Mountain customer code: a key that no longer
//!   exists upstream, a wire literal no Mountain handler accepts, a legacy row
//!   that is now upstream, or a payload argument index out of range without
//!   `AllowOutOfRangeArguments` is a hard error (stale exception = build
//!   failure).
//! - `MUST` not require edits to the authored policy for derivation: defaults
//!   and inferred overrides are produced from facts + Mountain source alone
//!   (mechanism: `ReadMountain` reads `Element/Mountain/Configuration/Source`).
//! - `MUST` keep the inference read-only: it never writes policy or generated
//!   output (mechanism: only `std::fs::read_to_string` is called).
//!
//! ## Limits
//!
//! - A wire override whose Mountain handlers accept several equivalent aliases
//!   is not uniquely derivable; it stays an authored exception and the
//!   validator checks that the authored wire is still accepted.
//! - Payload object mappings whose indices are out of range of the current
//!   upstream signature (runtime drift preserved by Relay) stay authored
//!   exceptions with `AllowOutOfRangeArguments: true`.
//! - Field-level aliases are checked as findings, not hard errors: a field name
//!   may be consumed by a shared helper outside the handler arm.
//!
//! Because: upstream protocol facts and Mountain customer handlers are the
//! owners of wire and payload knowledge; the policy should only carry the
//! small set of canonical choices that those facts cannot determine.
//!
//! ## Hierarchy
//!
//! - Row modules: `Exception` (`Struct`/`Kind`/`Type`/`Validate`/`As_Container`), `Inference` and `MountainIndex` (`Struct`/`Kind`/`Type`/`As_Container`).
//! - Const/type/enum/struct leaves one per former item; function leaves one per former function; `Tests` holds the former inline test module.

pub mod MountainSource;

pub mod FactsPath;

pub mod Method_Fact;

pub mod PolicyPath;

pub mod WireOrigin;

pub mod PayloadOrigin;

pub mod Exception;

pub mod Arm;

pub mod Comment;

pub mod MountainIndex;

pub mod Inference;

pub mod ReadMountain;

pub mod CollectFiles;

pub mod NormalizePath;

pub mod ParseMountainSources;

pub mod IsHandler;

pub mod ExtractQuoted;

pub mod ParseArms;

pub mod ParseComments;

pub mod ParseRoutes;

pub mod SplitCamel;

pub mod MethodTokens;

pub mod WireTokens;

pub mod TokensMatch;

pub mod IsWireShaped;

pub mod ShapeMethods;

pub mod ShapeFiles;

pub mod RelativeSourcePath;

pub mod SourceDomain;

pub mod DeriveAmbiguousNames;

pub mod DeriveSCMSurfaces;

pub mod DefaultWire;

pub mod WireCandidates;

pub mod ExtractBackticked;

pub mod Params;

pub mod ParamName;

pub mod ParamType;

pub mod InferPayload;

pub mod PayloadEquals;

pub mod ProvenancePath;

pub mod Infer;

pub mod InferWithIndex;

pub mod Validate_Ownership_Policy;

pub mod LegacyRowsWire;

pub mod CleanPayload;

#[cfg(test)]
mod Tests;
