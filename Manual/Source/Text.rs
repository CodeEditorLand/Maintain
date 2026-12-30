//! # Manual::Text: authored per-build text sources and their variables
//!
//! ## Contract
//!
//! - `Source` loads the authored `.md.template` files from
//!   `Element/Maintain/Manual/Source/Text/`, next to this generator.
//! - `Resolve` replaces every `{{Name}}` variable and refuses an unknown or
//!   unclosed variable.
//! - `Defaults` supplies the fallback page layout when a build has no authored
//!   source yet, so a new build still generates.
//! - A custom source may use `{{Icon}}`, `{{Tables}}`, `{{BuildCommands}}`,
//!   `{{Launch}}`, `{{Related}}`, and the per-build metadata variables listed
//!   in `Text/README.md`.
//!
//! ## Limits
//!
//! - Does not evaluate Rust expressions; variables are plain text blocks.
//! - Does not recursively expand a variable value; authored sources are
//!   expanded once.
//! - Does not write pages; `Manual::Render` renders them through Topcoat and
//!   `Manual::Write` publishes them.

pub mod Defaults;

pub mod Resolve;

pub mod Source;
