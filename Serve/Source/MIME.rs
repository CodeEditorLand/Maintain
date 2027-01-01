//! # Serve::MIME: the response media type for the static browser host
//!
//! ## Contract
//!
//! - `Resolve_Media_Type(Extension) -> &'static str`: maps one extension (with
//!   or without a leading dot, any ASCII case) to its `Content-Type`. The
//!   shared `Hosted::MIME::FromExtension` table is the one media-type owner;
//!   the browser host keeps explicit overrides for the JavaScript family
//!   (`text/javascript; charset=utf-8`) and XML (`application/xml;
//!   charset=utf-8`), matching the packaged host's spelling.
//! - `Resolve_Media_Type_For_Path(Path) -> &'static str`: the media type for a
//!   filesystem path's final extension, or `Fallback` when the path has no
//!   known extension.
//! - `Fallback`: `application/octet-stream` for unknown extensions.
//!
//! ## Limits
//!
//! - Pure lookup: no I/O, no allocation, no content sniffing.
//! - The override table is browser-host policy, not a second MIME registry:
//!   every row must also exist in `Hosted::MIME::FromExtension::ROWS`.

/// The media type used when the extension is unknown.
pub const Fallback: &str = "application/octet-stream";

/// Browser-host spellings that deliberately differ from the shared table.
const Overrides: &[(&str, &str)] = &[
	("cjs", "text/javascript; charset=utf-8"),

	("js", "text/javascript; charset=utf-8"),

	("mjs", "text/javascript; charset=utf-8"),

	("xml", "application/xml; charset=utf-8"),
];

/// The `Content-Type` for one file extension (with or without the leading dot).
pub fn Resolve_Media_Type(Extension: &str) -> &'static str {

	let Extension = Extension.strip_prefix('.').unwrap_or(Extension);

	if Extension.is_empty() {
		return Fallback;
	}

	if let Some((_, Value)) =
		Overrides.iter().find(|(Key, _)| Key.eq_ignore_ascii_case(Extension))

	{
		return Value;
	}

	Hosted::MIME::FromExtension::Fn(Extension).unwrap_or(Fallback)
}

/// Media type for a filesystem path's final extension.
pub fn Resolve_Media_Type_For_Path(Path: &std::path::Path) -> &'static str {

	Path.extension()
		.and_then(|Each| Each.to_str())
		.map(Resolve_Media_Type)
		.unwrap_or(Fallback)
}
