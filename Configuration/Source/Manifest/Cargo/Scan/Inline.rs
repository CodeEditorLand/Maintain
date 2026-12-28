//! # Manifest::Cargo::Scan::Inline: The version an inline table names, if it names one.
//!
//! ## Contract
//!
//! - `Fn`: The version an inline table names, if it names one.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// The version an inline table names, if it names one.
pub fn Fn(Rest:&str) -> Option<String> {

	let At = Rest.find("version")?;

	let Tail = Rest[At + "version".len()..].trim_start();

	let Tail = Tail.strip_prefix('=')?.trim_start();

	let Tail = Tail.strip_prefix(crate::Manifest::Cargo::Scan::Quote::Const)?;

	let End = Tail.find(crate::Manifest::Cargo::Scan::Quote::Const)?;

	Some(Tail[..End].to_string())
}
