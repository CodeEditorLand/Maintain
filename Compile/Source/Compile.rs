//! # Compile::Compile: compile a TypeScript template with Rest
//!
//! ## Contract
//!
//! - `Fn(Source:&Path, Literal:&syn::LitStr) -> Result<String, syn::Error>`:
//!   compiles `Source` with Rest through the Hosted::Execution Maintain Tokio
//!   runtime (`Runtime::Build(Topology::Maintain().Tokio)` driven by
//!   `Runtime::Block_On_Owned`) and returns the emitted JavaScript text.
//! - Refuses a tokio runtime build failure, a Rest compile failure, or a
//!   missing emitted `.js` with a `syn::Error` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Hard-codes `esmodule` module format and excludes `node_modules` and
//!   `.d.ts`; it does not expose compile options.
//! - Does not guarantee cleanup of the temporary `MaintainCompile-<pid>-<stem>`
//!   directory when compilation fails.

/// Compiles `Source` with Rest through a local tokio runtime and returns the
/// emitted JavaScript text.
pub(super) fn Fn(
	Source: &Path,

	Literal: &syn::LitStr,
) -> Result<String, syn::Error> {

	let Dir = Source
		.parent()
		.map(|Item| Item.to_path_buf())
		.unwrap_or_else(|| Source.to_path_buf());

	let Stem = Source
		.file_stem()
		.and_then(|Item| Item.to_str())
		.unwrap_or("Template")
		.to_string();

	let Out = std::env::temp_dir().join(format!(
		"MaintainCompile-{}-{}",

		std::process::id(),

		Stem
	));

	let _ = std::fs::remove_dir_all(&Out);

	std::fs::create_dir_all(&Out).map_err(|Error| {
		syn::Error::new(
			Literal.span(),

			format!("create {}: {Error}", Out.display()),
		)
	})?;

	let mut Config =
		Rest::Configuration::Request::Compiler::RequestCompilerRow::default();

	Config.Module = "esmodule".to_string();

	Config.ModuleFormat =
		Rest::Configuration::ModuleFormat::ConfigurationModuleFormat::Parse(
			"esmodule",
		);

	let Options = Rest::Configuration::Request::Compile::RequestCompileRow {
		Config,

		Entry: vec![vec![Dir.to_string_lossy().to_string()]],

		Exclude: vec!["node_modules".to_string(), ".d.ts".to_string()],

		Output: Out.to_string_lossy().to_string(),
		..Rest::Configuration::Request::Compile::RequestCompileRow::default()
	};

	let Runtime = Hosted::Execution::Runtime::Build(
		Hosted::Execution::Topology::Topology::Maintain().Tokio,
	)
	.map_err(|Error| {
		syn::Error::new(Literal.span(), format!("tokio runtime: {}", Error))
	})?;

	if let Err(Error) = Hosted::Execution::Runtime::Block_On_Owned(
		&Runtime,

		Rest::Compiler::Lifecycle::Run::Fn::Fn(Options, false),
	) {
		return Err(syn::Error::new(
			Literal.span(),

			format!("Rest compile failed for {}: {}", Source.display(), Error),
		));
	}

	let Compiled = Out.join(format!("{}.js", Stem));

	let Text = std::fs::read_to_string(&Compiled).map_err(|Error| {
		syn::Error::new(
			Literal.span(),

			format!("Rest did not emit {}: {}", Compiled.display(), Error),
		)
	})?;

	let _ = std::fs::remove_dir_all(&Out);

	Ok(Text)
}

use std::path::Path;
