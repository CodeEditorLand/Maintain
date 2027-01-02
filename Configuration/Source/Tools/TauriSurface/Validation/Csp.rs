//! # Tools::TauriSurface::Validation::Csp: validate one CSP object (directive -> source list or trusted-types names).
//!
//! ## Contract
//!
//! - `Fn`: Validate one CSP object (directive -> source list or trusted-types
//!   names).
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Validate one CSP object (directive -> source list or trusted-types names).
pub fn Fn(Csp: &serde_json::Value, Label: &str) -> (Vec<String>, Vec<String>) {
	let mut Errors = Vec::new();

	let mut Warnings = Vec::new();

	let Some(Object) = Csp.as_object() else {
		return (vec![format!("{Label}: csp must be an object")], Warnings);
	};

	let Keywords = Hosted::Regex::Compile::Fn(
		r"^'(?:self|none|unsafe-inline|unsafe-eval|unsafe-hashes|strict-dynamic|report-sample|wasm-unsafe-eval|unsafe-allow-redirects)'$",
	)
	.expect("CSP keyword regex is valid");

	let HashOrNonce = Hosted::Regex::Compile::Fn(
		r"^'(?:nonce|sha256|sha384|sha512)-[A-Za-z0-9+/=_-]+'$",
	)
	.expect("CSP hash regex is valid");

	let Scheme = Hosted::Regex::Compile::Fn(r"(?i)^[a-z][a-z0-9+.-]*:$")
		.expect("CSP scheme regex is valid");

	let Host = Hosted::Regex::Compile::Fn(
		r"(?i)^(?:[a-z][a-z0-9+.-]*://)?(?:\*\.)?[a-z0-9](?:[a-z0-9.-]*[a-z0-9])?(?::(?:\*|\d{1,5}))?(?:/[^\s]*)?$",
	)
	.expect("CSP host regex is valid");

	for (Directive, Raw) in Object {
		if !CSP_DIRECTIVES.contains(&Directive.as_str()) {
			Errors.push(format!(
				"{Label}: unknown CSP directive \"{Directive}\""
			));
		}

		let Value = match Raw {
			serde_json::Value::String(Text) => Text.clone(),

			serde_json::Value::Array(Items) => {
				if Items.iter().any(|Each| !Each.is_string()) {
					Errors.push(format!(
						"{Label}: directive \"{Directive}\" must be a string or string array"
					));

					continue;
				}

				Items
					.iter()
					.filter_map(|Each| Each.as_str())
					.collect::<Vec<_>>()
					.join(" ")
			},

			_ => {
				Errors.push(format!(
					"{Label}: directive \"{Directive}\" must be a string or string array"
				));

				continue;
			},
		};

		if Directive == "trusted-types" {
			if Value.trim().is_empty() {
				Errors.push(format!("{Label}: trusted-types is empty"));
			}

			continue;
		}

		if Value.trim().is_empty() {
			continue;
		}

		let Tokens = Value.split_whitespace().collect::<Vec<_>>();

		for Token in &Tokens {
			if !Keywords.is_match(Token)
				&& !HashOrNonce.is_match(Token)
				&& !Scheme.is_match(Token)
				&& !Host.is_match(Token)
			{
				Errors.push(format!(
					"{Label}: {Directive} has an unrecognised source \"{Token}\""
				));
			}
		}

		if Directive == "script-src"
			&& Tokens.iter().any(|Each| {
				*Each == "'unsafe-eval'" || *Each == "'unsafe-inline'"
			}) {
			Warnings.push(format!(
				"{Label}: script-src allows 'unsafe-inline'/'unsafe-eval'; required by the prebuilt workbench, keep review explicit"
			));
		}

		if (Directive == "connect-src" || Directive == "img-src")
			&& Tokens.contains(&"https:")
		{
			Warnings
				.push(format!("{Label}: {Directive} allows every https: host"));
		}
	}

	(Errors, Warnings)
}

use crate::Tools::TauriSurface::Constant::Scan::CspDirectives::Const as CSP_DIRECTIVES;
