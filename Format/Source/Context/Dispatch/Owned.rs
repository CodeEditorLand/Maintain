//! # Format::Context::Dispatch::Owned: Every extension a formatter owns, and the pass that owns it.
//!
//! ## Contract
//!
//! - `Const`: Every extension a formatter owns, and the pass that owns it.
//! - `Markdown_Extensions`: the one owner of the two Markdown extensions shared
//!   by the Prettier rows of `Const` and the native Markdown table pass's
//!   `Beside` pairing in `Kind::Pass::Rows`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Context::Dispatch`; the parent module owns the shared
//!   contract.

/// The short Markdown extension Prettier owns and the native `Markdown` table
/// pass pairs beside.
const MARKDOWN_MD: &str = "md";

/// The long Markdown extension Prettier owns and the native `Markdown` table
/// pass pairs beside.
const MARKDOWN_LONG: &str = "markdown";

/// Every Markdown extension a formatter owns: Prettier owns both, and the
/// native Markdown table pass pairs beside Prettier on them through
/// `Kind::Pass::Rows`.
pub const Markdown_Extensions: &'static [&'static str] =
	&[MARKDOWN_MD, MARKDOWN_LONG];

/// Every extension a formatter owns, and the pass that owns it.
///
/// The Prettier rows are the set its configuration and ignore file already
/// cover: the markup and template extensions, the styles, the JSON family,
/// TOML, YAML and the two Markdown extensions. A Markdown file also
/// receives the native table pass, which `Tree` adds beside this one so the
/// tables are normalised before Prettier reads the prose.
pub const Const: [(&str, Kind::FormatKindEnum); 27] = [
	("sh", Kind::FormatKindEnum::Shell),
	("bash", Kind::FormatKindEnum::Shell),
	("zsh", Kind::FormatKindEnum::Shell),
	("rs", Kind::FormatKindEnum::Rust),
	("ts", Kind::FormatKindEnum::Prettier),
	("tsx", Kind::FormatKindEnum::Prettier),
	("mts", Kind::FormatKindEnum::Prettier),
	("cts", Kind::FormatKindEnum::Prettier),
	("js", Kind::FormatKindEnum::Prettier),
	("jsx", Kind::FormatKindEnum::Prettier),
	("mjs", Kind::FormatKindEnum::Prettier),
	("cjs", Kind::FormatKindEnum::Prettier),
	("json", Kind::FormatKindEnum::Prettier),
	("jsonc", Kind::FormatKindEnum::Prettier),
	("css", Kind::FormatKindEnum::Prettier),
	("scss", Kind::FormatKindEnum::Prettier),
	("html", Kind::FormatKindEnum::Prettier),
	("astro", Kind::FormatKindEnum::Prettier),
	("vue", Kind::FormatKindEnum::Prettier),
	("svelte", Kind::FormatKindEnum::Prettier),
	("toml", Kind::FormatKindEnum::Prettier),
	("yml", Kind::FormatKindEnum::Prettier),
	("yaml", Kind::FormatKindEnum::Prettier),
	("mdx", Kind::FormatKindEnum::Prettier),
	("py", Kind::FormatKindEnum::Python),
	(MARKDOWN_MD, Kind::FormatKindEnum::Prettier),
	(MARKDOWN_LONG, Kind::FormatKindEnum::Prettier),
];

use crate::Kind;
