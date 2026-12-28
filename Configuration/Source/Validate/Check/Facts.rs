//! # Validate::Check::Facts: read-only freshness gate for the generated Rest fact tree
//!
//! ## Contract
//!
//! - `Run(Options) -> Report`: checks the fact snapshot under
//!   `Element/Rest/Generated/Fact` (the remaining side-pass facts, `meta.json`
//!   and the commit manifest) and the scanned rows in `Target/Knowledge.redb`:
//!   - `manifest`: `manifest.json` exists, parses and carries the current
//!     schema;
//!   - `table-*`: every recorded table exists and its SHA-256 matches the
//!     manifest;
//!   - `input-*`: every recorded side-pass input digest matches its file;
//!   - `upstream-commit`: the recorded upstream git HEAD matches the current
//!     checkout when both are known;
//!   - `source-*`: every row's `SourceSHA256` in the store-backed row-bearing
//!     tables (services, commands, channels, conditions, proxies, schemas)
//!     matches the current upstream source file.
//!   - Emits one `Error` row per problem plus one `regenerate` row with the
//!     exact regeneration instruction; emits a single `Pass` row when fresh.
//! - `MUST` be read-only: never writes, never runs Rest and never invokes the
//!   facts prelude. The regeneration instruction is the only remediation.
//!
//! ## Limits
//!
//! - It does not check derived tables (`Commands.rs`, `Keys.rs`, DCE
//!   certificates) — those have their own gates; `facts` only owns the fact
//!   snapshot and the source digests recorded in its rows.
//! - Upstream commit drift is skipped when git cannot answer (not a checkout);
//!   per-row source hashes remain authoritative.

use crate::Validate::{Options, Report};

/// Read-only fact freshness validator.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let Report = crate::Facts::Check::Fn(&Root, true);

	let mut Out = Report::Report::New("facts");

	if Report.Fresh {
		Out.Pass(
			"freshness",

			&format!(
				"manifest/table/input/upstream digests current; {} tables, {} source rows, {} files",

				Report.Tables, Report.Rows, Report.Files
			),
		);
	} else {
		for Problem in &Report.Problems {
			Out.Error(&Problem.Code, &Problem.Detail);
		}

		Out.Error(
			"regenerate",
			&format!(
				"facts are stale ({} problem(s)); regenerate: {}",
				Report.Problems.len(),
				crate::Facts::Regen_Instruction()
			),
		);
	}

	Commands_Table(&Root, &mut Out);

	Out
}

/// `Commands.rs` must equal a fresh emit from the current command store rows.
fn Commands_Table(Root:&std::path::Path, Out:&mut Report::Report) {
	const Relative:&str =
		"Element/Mountain/Configuration/Generated/Rest/Commands.rs";

	let Facts = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if !Facts.is_file() {
		// The freshness rows above already name the missing store.
		return;
	}

	let At = Root.join(Relative);

	let Rendered =
		match crate::Build::Transaction::Mountain::Fact::Commands::Fn::Fn(
			&Facts,
		) {
			Ok(Text) => Text,

			Err(Why) => {
				Out.Error("commands-table", &Why);

				return;
			},
		};

	let Expected = match Eliminate::Stage::Emit::Form::Fn(
		&At,
		&Rendered,
		crate::Build::Transaction::Mountain::Fact::Commands::Producer,
	) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error(
				"commands-table",
				&format!("cannot form the fresh commands table: {Why:?}"),
			);

			return;
		},
	};

	match std::fs::read_to_string(&At) {
		Ok(Actual) if Actual == Expected => {
			Out.Pass(
				"commands-table",
				"Commands.rs equals a fresh emit from the command table in Knowledge.redb",
			)
		},

		Ok(_) => {
			Out.Error(
				"commands-table",
				&format!(
					"{Relative} differs from the current command facts (missing \
				 and stale command ids); regenerate: Maintain Facts; Maintain \
				 Build"
				),
			)
		},

		Err(Why) => {
			Out.Error("commands-table", &format!("{Relative}: {Why}"));
		},
	}
}
