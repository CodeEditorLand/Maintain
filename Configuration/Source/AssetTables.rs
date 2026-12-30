//! # AssetTables: derived static asset MIME and shipped-theme tables
//!
//! ## Contract
//!
//! - `Facts`: reads the canonical Rest contribution fact
//!   (`Target/Knowledge.redb`), the pinned editor's `package.nls.json` label
//!   tables for every theme-contributing built-in extension and the
//!   `Hosted::MIME::FromExtension::ROWS` source file; never re-scans upstream
//!   `package.json` manifests.
//! - `Model`: typed MIME rows (extension, full media type, bare type and the
//!   `Cacheable`/`AssetRequest` policy flags) plus typed built-in theme
//!   contribution rows with resolved labels.
//! - `Compute`: pure projection over `Hosted::MIME::FromExtension::ROWS` and
//!   the contribution fact; the `Cacheable` and `AssetRequest` policy rows are
//!   explicit overrides (the single authored policy location) and must name
//!   extensions present in the shared MIME table. Label resolution mirrors the
//!   Sky fallback (`%key%` through `package.nls.json`, then the theme id, else
//!   the raw label).
//! - `Render`: deterministic Rust projection
//!   (`Element/Mountain/Configuration/Generated/Asset/Tables.rs`) and
//!   TypeScript projection (`Element/Sky/Source/Generated/Asset/Themes.ts`)
//!   plus the canonical `Land.Certificate/1` certificate.
//! - `Derive::Domain`: the `Hosted::Derivation::Domain` adapter
//!   (`Maintain.AssetTables`, version `asset-tables/2`), callable through
//!   `Hosted::Derivation::Machine::{Derive,Emit,Check}` and the catalog.
//! - `Gate`: freshness and invariant check consumed by `Maintain Gate` and
//!   `Maintain AssetTables --Check`.
//!
//! `Model`, `Compute` and `Facts` live in the lower `AssetTables` leaf crate
//! (`::AssetTables::{Model, Compute, Facts}`); this module keeps the domain
//! adapters (`Derive`, `Gate`, `Render`, `Tests`).
//!
//! ## Limits
//!
//! - MIME types stay owned by `Hosted::MIME::FromExtension::ROWS`; this domain
//!   emits a typed projection and policy columns, never a second extension
//!   table. Unknown extensions keep each consumer's existing fallback.
//! - Theme rows cover every built-in extension the contribution fact reports
//!   with theme contributions. The Rust projection carries every row with its
//!   `Kind`; Mountain's `themes:list` handler selects `Kind == "theme"` and
//!   maps `UITheme` to the wire kind. Which extensions the Sky fallback
//!   registers stays Sky's shipped-directory selection policy.
//! - The generated tables are typed projections for Mountain and Sky; the
//!   derivation itself never parses the generated files back.

pub mod Derive;

pub mod Gate;

pub mod Render;

#[cfg(test)]
mod Tests;
