//! # ToolsCore::NLS::Projection: typed NLS bundles and locale registry
//!
//! ## Contract
//!
//! - `Derive(Root) -> Result<Output, String>`: reads the pinned upstream
//!   extension manifests' `package.nls*.json` bundles and the upstream
//!   `build/lib/i18n.ts` locale registry, folds them with the authored
//!   `Common::Localization::LocaleLabels::LOCALE_LABELS` registry and renders
//!   four deterministic typed projections:
//!   - `Element/Common/Configuration/Source/Generated/NLS/PackageBundles.rs`
//!   - `Element/Common/Configuration/Source/Generated/NLS/Locales.rs`
//!   - `Element/Sky/Source/Generated/NLS/PackageBundles.ts`
//!   - `Element/Sky/Source/Generated/NLS/Locales.ts`
//!   Every package-bundle projection also emits the sorted distinct message
//!   keys as typed lookups: `MESSAGE_KEYS`, `Message_Key` and
//!   `Find_Message_Key` in Rust; `PACKAGE_NLS_KEYS`, `PackageNLSKey` and
//!   `FindPackageNLSKey` in TypeScript. `Common::Localization::Resolver` owns
//!   the runtime bundle plan, default-row assembly, placeholder resolution and
//!   locale labels over these generated tables.
//! - `Digest_Of`: SHA-256 over the canonical typed rows, embedded in every
//!   generated file together with the canonical provenance banner, source note
//!   and regeneration command.
//! - `Drift(Root) -> Result<Vec<String>, String>`: compares each rendered
//!   projection with the committed file and reports missing or stale paths
//!   without writing.
//! - `Input_Files(Root)`: the exact relative upstream inputs fingerprinted by
//!   `Tools::Derive::NLSDomain` (the locale registry and every pinned
//!   `package.nls*.json` file).
//! - `MUST` produce the same rows and bytes for the same inputs: directories,
//!   files, rows and labels are ordered explicitly and no clock, environment or
//!   absolute root enters the output or digest.
//! - Refuses an unreadable or malformed upstream input with a labelled error
//!   instead of emitting a partial table.
//!
//! ## Limits
//!
//! - Reads only the pinned upstream tree; locale overlays for extensions that
//!   are installed later remain the runtime `Common::Localization::Resolver`
//!   concern (it reads `package.nls.<locale>.json` only for the requested
//!   locales).
//! - The upstream `build/lib/i18n.ts` arrays supply ids, folder names and
//!   translation ids only; display labels come from the authored
//!   `Common::Localization::LocaleLabels` registry.
//! - No JSON intermediate is written: rows are typed structs rendered directly
//!   to Rust and TypeScript.
//! - `Locale_Visitor` is the internal lifetime-bound OXC AST visitor that
//!   accumulates `LocaleRow`s and discovery flags; it is parser mechanism
//!   state, not a domain row or Container body.
//!
//! Because: extension manifest localization and locale labels are derived once
//! from the pinned inputs into typed projections that consumers compile, while
//! `Maintain Build` regenerates and `Validate --Only nls` checks them.
//!
//! ## Hierarchy
//!
//! - Row modules: `PackageRow`, `LocaleRow`, `LabelRow`, `OutputFile`, `Output` (each with `Struct`, `Kind`, `Type`, `Validate`, `As_Container`).
//! - Authored const leaves one per former `pub const`; function leaves one per former function; `Locale_Visitor` holds the struct and its `Visit` impl.

pub mod PackageRow;

pub mod LocaleRow;

pub mod LabelRow;

pub mod OutputFile;

pub mod Output;

pub mod Generator_ID;

pub mod Generator_Version;

pub mod Domain_ID;

pub mod Regen;

pub mod Package_Schema;

pub mod Locale_Schema;

pub mod Upstream_Extensions;

pub mod Upstream_I18N;

pub mod Rust_Package_Bundles;

pub mod Rust_Locales;

pub mod TS_Package_Bundles;

pub mod TS_Locales;

pub mod Derive;

pub mod Drift;

pub mod Input_Files;

pub mod Digest_Of;

pub mod Collect_Package_Rows;

pub mod Collect_Locale_Rows;

pub mod Collect_Label_Rows;

pub mod Locale_Visitor;

pub mod Locale_Of_File;

pub mod Read_Sorted_Entries;

pub mod Read_Sorted_Directories;

pub mod Read_Sorted_Files;

pub mod Generator;

pub mod Preamble;

pub mod Rust_String;

pub mod TypeScript_String;

pub mod Bundle_Counts;

pub mod Distinct_Message_Keys;

pub mod Render_Rust_Package_Bundles;

pub mod Render_Rust_Locales;

pub mod Push_Column;

pub mod Render_TypeScript_Package_Bundles;

pub mod Render_TypeScript_Locales;

pub mod Intern;

pub mod Push_Packed;

