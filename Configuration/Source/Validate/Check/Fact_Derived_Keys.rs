//! # Validate::Check::Fact_Derived_Keys: freshness for fact-derived key tables
//!
//! ## Contract
//!
//! - `Maintain FactKeys` (derive-keys-from-facts) is the single owner of the
//!   derivation of the two Rust key tables from parsed VS Code facts and
//!   authored routing arms:
//!   - `Element/Mountain/Configuration/Generated/Fact/Keys.rs`
//!     (`SCMMethods::Const`, `LanguageFeatureChannels::Const`)
//!   - `Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json` `{
//!     Generator, Schema, Inputs:[{Path,SHA256}], Outputs:[{Path,SHA256}],
//!     Counts }`
//! - This validator does not re-derive protocol methods or `Route.rs` channels
//!   itself. It calls the owning Rust API
//!   `crate::Derive::FactKeys::Check::At::Fn(&Root)` — which recomputes both
//!   artifacts through `Compute::Fn` and compares the committed `Keys.rs` and
//!   certificate text (including their input/output digests, sorted/unique
//!   `SCMMethods`, first-appearance `LanguageFeatureChannels`, and counts) —
//!   and maps a refusal into one error finding. This keeps one derivation
//!   machine for generator, `Maintain FactKeys --Check` and `Maintain
//!   Validate`.
//! - It keeps only the consumer checks: the migrated consumers
//!   (`Passthrough/SCM_METHODS.rs`, `Routing/Channels.rs`) no longer carry a
//!   string-literal key array and reference `Generated_Fact_Keys` (warning
//!   until the migration lands).
//! - `MUST` skip cleanly (info) while neither the generator output nor the
//!   certificate exists.
//! - `MUST NOT` write; regeneration belongs to `Maintain FactKeys`.
//!
//! ## Limits
//!
//! - `Derive::FactKeys::Check::At::Fn` prints its own `unchanged`/`stale`
//!   status lines; a `--JSON` run of this validator therefore has those lines
//!   before the JSON document. The JSON document itself is unchanged.
//! - Consumer checks read the consumer source with `syn` and count the string
//!   literals of the first `const Const: &[&str] = &[ … ];` array.

use crate::Validate::{
	Options,
	Parse,
	Report,
	Repository::{Is_File, Read_Text},
};

const Certificate_Relative:&str =
	"Element/Mountain/Configuration/Generated/Fact/Keys.certificate.json";

const Output_Relative:&str =
	"Element/Mountain/Configuration/Generated/Fact/Keys.rs";

const Consumers:&[&str] = &[
	"Element/Mountain/Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/Passthrough/SCM_METHODS.rs",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures/Routing/Channels.rs",
];

/// Run the fact-derived key freshness and consumer checks; returns a report.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Report = Report::Report::New("fact-keys");

	let Certificate_Path = Root.join(Certificate_Relative);

	let Output_Path = Root.join(Output_Relative);

	if !Is_File(&Certificate_Path) && !Is_File(&Output_Path) {
		Report.Info(
			"fact-derived keys",
			&format!(
				"{Certificate_Relative} not generated yet (derive-keys-from-facts); skipped"
			),
		);

		return Report;
	}

	// Freshness, certificate digests, SCM method parity and language-channel
	// parity are all owned by the FactKeys derivation machine. One call, one
	// finding; no second derivation here.
	match crate::Derive::FactKeys::Check::At::Fn(&Root) {
		Ok(()) => Report.Pass(
			"Keys.rs and Keys.certificate.json equal a fresh derivation from parsed VS Code facts and Route.rs match arms",

			"",
		),

		Err(Error) => Report.Error("fact-derived key artifacts are stale", &Error),
	}

	// ---- Consumers are thin re-exports (warning until migration lands) ---

	for Relative in Consumers {
		let Path = Root.join(Relative);

		if !Is_File(&Path) {
			Report.Warn("fact-key consumer missing", Relative);

			continue;
		}

		let Text = match Read_Text(&Path) {
			Ok(Text) => Text,

			Err(Error) => {
				Report.Warn(
					"fact-key consumer read failed",
					&format!("{Relative}: {Error}"),
				);

				continue;
			},
		};

		match Parse::Extract_Const_Literal_Count(&Text) {
			Err(Error) => {
				Report.Warn(
					"fact-key consumer parse failed",
					&format!("{Relative}: {Error}"),
				)
			},

			Ok(Literal_Count) => {
				if Literal_Count > 1 {
					Report.Warn(
						"consumer still carries a hand-maintained key array",

						&format!(
							"{Relative}: {Literal_Count} string literal(s); replace with a re-export of crate::Generated_Fact_Keys (derive-keys-from-facts migration pending)"
						),
					);
				} else if !Text.contains("Generated_Fact_Keys") {
					Report.Warn(
						"consumer does not reference Generated_Fact_Keys",
						Relative,
					);
				} else {
					Report.Pass(
						&format!(
							"{Relative} is a thin re-export of the generated key table"
						),
						"",
					);
				}
			},
		}
	}

	Report.Info(
		"inventory",

		&format!(
			"{} consumer re-export(s) checked; derivation freshness/parity owned by Derive::FactKeys::Check::At::Fn",

			Consumers.len()
		),
	);

	Report
}
