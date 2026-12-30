//! # Documentation::Publish::Host: the published base URL of one rustdoc tree
//!
//! ## Contract
//!
//! - `Aggregate_URL`: the aggregate index host
//!   (`https://rust.documentation.editor.land/`).
//! - `Fn(Name) -> String`: the base URL for one tree: the aggregate host for
//!   `aggregate`, otherwise `https://rust.documentation.<lowercase-name>.editor.land/`
//!   (for example `rust.documentation.water.editor.land`,
//!   `rust.documentation.mountain.editor.land`,
//!   `rust.documentation.common.editor.land`).
//!
//! ## Limits
//!
//! - One host per tree; no path mapping, redirects or Cloudflare project ids.

/// The aggregate index host.
pub const Aggregate_URL:&str = "https://rust.documentation.editor.land/";

/// The published base URL for one tree.
pub fn Fn(Name:&str) -> String {
	match Name == crate::Documentation::Render::Aggregate::Const {
		true => Aggregate_URL.to_string(),

		false => format!(
			"https://rust.documentation.{}.editor.land/",
			Name.to_ascii_lowercase()
		),
	}
}
