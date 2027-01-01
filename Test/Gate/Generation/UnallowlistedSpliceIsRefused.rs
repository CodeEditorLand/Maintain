//! # Test::Gate::Generation::UnallowlistedSpliceIsRefused: Manual executable-source emission outside typed exemptions and the committed baseline is refused.
//!
//! ## Contract
//!
//! - `Fn`: proves the generation emission gate refuses a manual source-emission
//!   marker on a registered emitter, ignores refusal/message literals, honors
//!   typed exemptions (including scoped/stale/unknown cases and still-scanned
//!   exempt sources), skips mechanism-exempt rows, enforces the
//!   per-file/per-pattern `Emission_Baseline` ratchet on increase and stale
//!   counts, and refuses unexempted `Find` splicing.
//!
//! ## Limits
//!
//! - Synthetic scratch roots and explicit ledger views only; never runs the
//!   live tree Gate or writes generated artifacts.

#[test]
fn UnallowlistedSpliceIsRefused() {
	let _Serial = Serial::Fn();

	let Root = Scratch::Dir::Fn("land-gate-emission", "fixtures");

	let Source = "Element/Test/Source.rs";

	// 1. Refusal/message literals are ignored; executable-source markers are
	//    refused.
	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn() -> Result<(), String> { Err(format!(\"refused: missing input\")) }\n",
	);

	Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			Vec::new(),
		),
	)
	.expect("refusal message text passes");

	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn() { let mut Text = String::new(); Text.push_str(\"pub fn Thing() {}\\n\"); }\n",
	);

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			Vec::new(),
		),
	)
	.expect_err("manual push_str source emission is refused");

	assert!(
		Error.contains("manual source-emission site")
			&& Error.contains("PushStr"),
		"unexpected refusal: {Error}"
	);

	// TypeScript output is language-aware: write! with TS markers is flagged.
	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn(Out: &mut String) { let _ = write!(Out, \"export const Thing = 1;\"); }\n",
	);

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Syntactic",
			"TypeScript",
			"Element/Test/Output.ts",
			Vec::new(),
			Vec::new(),
		),
	)
	.expect_err("manual TypeScript source emission is refused");

	assert!(
		Error.contains("manual source-emission site")
			&& Error.contains("Write"),
		"unexpected refusal: {Error}"
	);

	// 2. Typed exemptions: Report suppresses; RefusalText does not suppress
	//    markers;
	// stale and unknown exemptions are refused; exempt sources are still
	// scanned.
	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn() { let _ = format!(\"pub fn Thing() {}\"); }\n",
	);

	let Report = Exemption(Source, "Fmt", "Report");

	Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			vec![Report],
			Vec::new(),
		),
	)
	.expect("typed Report exemption suppresses the Fmt marker");

	let Refusal = Exemption(Source, "Fmt", "RefusalText");

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			vec![Refusal],
			Vec::new(),
		),
	)
	.expect_err(
		"RefusalText exemption does not suppress a code-marker Fmt literal",
	);

	assert!(
		Error.contains("manual source-emission site"),
		"unexpected refusal: {Error}"
	);

	Scratch::Write::Fn(&Root, Source, "pub fn Fn() {}\n");

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			vec![Exemption(Source, "Fmt", "RefusalText")],
			Vec::new(),
		),
	)
	.expect_err("stale typed exemption is refused");

	assert!(
		Error.contains("stale emission exemption")
			&& Error.contains("matches no site"),
		"unexpected refusal: {Error}"
	);

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			vec![Exemption("Element/Test/Missing.rs", "Fmt", "RefusalText")],
			Vec::new(),
		),
	)
	.expect_err("exemption naming no registered source is refused");

	assert!(
		Error.contains("names no registered ledger source"),
		"unexpected refusal: {Error}"
	);

	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn() -> Result<(), String> { let _ = format!(\"refused\"); let mut T = String::new(); T.push_str(\"pub const X:&str = \\\"x\\\";\"); Err(String::new()) }\n",
	);

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			vec![Exemption(Source, "Fmt", "RefusalText")],
			Vec::new(),
		),
	)
	.expect_err("an exempt source is still scanned for other patterns");

	assert!(Error.contains("PushStr"), "unexpected refusal: {Error}");

	// 3. Mechanism-exempt rows are skipped; baselines on them are refused.
	Check(
		&Root,
		&Ledger(
			Source,
			"Report",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			Vec::new(),
		),
	)
	.expect("Report mechanism source is skipped");

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Report",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			vec![Baseline(Source, "PushStr", 1)],
		),
	)
	.expect_err("baseline on a mechanism-exempt source is refused");

	assert!(
		Error.contains("mechanism-exempt source"),
		"unexpected refusal: {Error}"
	);

	// 4. Baseline ratchet: exact match passes; increase and stale counts fail.
	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn() { let mut T = String::new(); T.push_str(\"pub fn Thing() {}\"); }\n",
	);

	Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			vec![Baseline(Source, "PushStr", 1)],
		),
	)
	.expect("matching baseline passes");

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			vec![Baseline(Source, "PushStr", 2)],
		),
	)
	.expect_err("stale baseline count is refused");

	assert!(
		Error.contains("stale emission baseline"),
		"unexpected refusal: {Error}"
	);

	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn() { let mut T = String::new(); T.push_str(\"pub fn A() {}\"); T.push_str(\"pub fn B() {}\"); }\n",
	);

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			vec![Baseline(Source, "PushStr", 1)],
		),
	)
	.expect_err("baseline increase is refused");

	assert!(
		Error.contains("emission baseline increase"),
		"unexpected refusal: {Error}"
	);

	// 5. Legacy Find splicing needs a RowLookup exemption or a baseline.
	Scratch::Write::Fn(
		&Root,
		Source,
		"pub fn Fn(Items: &[String]) -> Option<usize> { let _ = Items.iter().find(|Each| **Each == \"x\"); None }\n",
	);

	let Error = Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			Vec::new(),
		),
	)
	.expect_err("unexempted Find is refused");

	assert!(Error.contains("Find"), "unexpected refusal: {Error}");

	Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			vec![Exemption(Source, "Find", "RowLookup")],
			Vec::new(),
		),
	)
	.expect("RowLookup exemption allows Find");

	Check(
		&Root,
		&Ledger(
			Source,
			"Quote",
			"Rust",
			"Element/Test/Output.rs",
			Vec::new(),
			vec![Baseline(Source, "Find", 1)],
		),
	)
	.expect("matching Find baseline passes");

	let _ = std::fs::remove_dir_all(&Root);
}

fn Check(
	Root: &std::path::Path,

	Ledger: &LibraryMaintain::Registry::Ledger::RegistryLedgerRow,
) -> Result<(), String> {
	LibraryMaintain::Gate::Generation::At::Generation_Splice_Check_At::Check(
		Root, Ledger,
	)
}

fn Ledger(
	Source: &str,

	Mechanism: &str,

	Language: &str,

	Output: &str,

	Exemptions:Vec<LibraryMaintain::Registry::Ledger::Emission_Exemption::LedgerEmissionExemptionRow>,

	Baseline:Vec<LibraryMaintain::Registry::Ledger::Emission_Baseline::LedgerEmissionBaselineRow>,
) -> LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
	LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Schema: String::from("Land.Generation/1"),

		Generators: vec![
			LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
				ID: String::from("Test.Generator"),

				Owner: String::from("Test"),

				Producer: String::from("Test"),

				Source: Source.to_string(),

				Version: String::from("1"),

				Schema: String::from("Land.Test/1"),

				Regen: String::from("cargo run -q -p Maintain -- Test"),

				Policy: String::from("CheckedIn"),

				CertificatePolicy: String::from("GateOnly"),

				Status: String::from("Registered"),

				Model: String::from("test"),

				Inputs: Vec::new(),

				Outputs: vec![Output.to_string()],

				Renderer: String::from("Raw"),

				Effect: String::from("test"),

				Gate: String::from("TestGate"),

				Renderers: vec![Source.to_string()],

				Mechanism: Mechanism.to_string(),

				Language: Language.to_string(),

				..Default::default()
			},
		],

		EmissionExemptions: Exemptions,

		EmissionBaseline: Baseline,

		..Default::default()
	}
}

fn Exemption(
	Source:&str,

	Pattern:&str,

	Kind:&str,
) -> LibraryMaintain::Registry::Ledger::Emission_Exemption::LedgerEmissionExemptionRow{
	LibraryMaintain::Registry::Ledger::Emission_Exemption::LedgerEmissionExemptionRow {
		Source:Source.to_string(),

		Pattern:Pattern.to_string(),

		Kind:Kind.to_string(),

		Reason:String::from("test exemption"),

		Owner:String::from("Test"),

		Task:String::from("test"),
	}
}

fn Baseline(
	Source:&str,

	Pattern:&str,

	Count:usize,
) -> LibraryMaintain::Registry::Ledger::Emission_Baseline::LedgerEmissionBaselineRow{
	LibraryMaintain::Registry::Ledger::Emission_Baseline::LedgerEmissionBaselineRow {
		Source:Source.to_string(),

		Pattern:Pattern.to_string(),

		Count,
	}
}

use TestSupport::{Scratch, Serial};
