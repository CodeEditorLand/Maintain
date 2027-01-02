//! # CLI::Run::Generate::ContributionGraph: emit the generated contribution DCE liveness table
//!
//! ## Contract
//!
//! - `Fn(Operation) -> Type<()>`: the DCE-only `ContributionGraph` verb. `Emit`
//!   (default) ensures the Rest facts are fresh, derives the contribution DCE
//!   plan and writes
//!   `Element/Rest/Configuration/Generated/ContributionLiveness.rs`
//!   write-if-changed through `ContributionGraph::DCE::Emit`; prints the changed
//!   artifact count.
//! - `MUST` keep fact reading, graph/DCE computation and rendering in
//!   `ContributionGraph::DCE`; this handler only maps the verb to the owner. No
//!   report, certificate, derived rows or gates are restored.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; outputs only the generated DCE liveness table.
//! - `Emit` is a write path (bytes change only when the table differs).

/// The `ContributionGraph` operations.
pub mod Verb {
	/// One contribution DCE operation.
	#[derive(clap::Subcommand, Debug, Clone)]
	pub enum ContributionGraphVerbEnum {
		/// Emit the generated contribution DCE liveness table.
		#[command(name = "Emit")]
		Emit,
	}
}

/// Emit the generated contribution DCE liveness table.
pub fn Fn(Operation: Option<Verb::ContributionGraphVerbEnum>) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	match Operation.unwrap_or(Verb::ContributionGraphVerbEnum::Emit) {
		Verb::ContributionGraphVerbEnum::Emit => {
			::Facts::Ensure::Auto(&LandRoot)
				.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

			let Changed = crate::ContributionGraph::DCE::Emit(&LandRoot)
				.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

			let Count = if Changed { 1 } else { 0 };

			println!("contribution graph: {Count} artifact(s) changed");
		},
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
