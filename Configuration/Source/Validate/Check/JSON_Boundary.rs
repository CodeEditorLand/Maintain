//! # Validate::Check::JSON_Boundary: ratchet internal JSON derivation artifacts
//!
//! ## Contract
//!
//! - Internal derivation output, caches and cross-Element hand-offs belong in
//!   redb tables (`Target/Knowledge.redb`, `LibraryStore::Derived`) or typed
//!   Rust/TS projections; JSON is only for external wire boundaries, fixtures
//!   and human reports. This validator makes that rule enforceable.
//! - Scanned scopes: `.config/land/generated/**`,
//!   `.config/land/state-authority/**`, every `Element/**/Generated/**`
//!   directory (including `Element/Rest/Generated/Fact/**`),
//!   `Element/Maintain/Model/**` and
//!   `Element/Maintain/Configuration/Validate/**`.
//! - `Rules`: the explicit, justified classification table. `External` and
//!   `Fixture` rules allow JSON that is genuinely an external boundary manifest
//!   or a golden/validator fixture. `Legacy` rules ratchet the internal JSON
//!   artifacts that already existed when the gate landed; they are reported as
//!   one `Warning` summary plus one `Info` row per rule so `--Strict` keeps
//!   tracking the debt while the normal `Maintain Validate` and `Maintain Gate`
//!   runs only fail on new debt.
//! - Any scanned `.json` file that matches no rule is an `Error`: a new
//!   internal JSON artifact was emitted or checked in. Fix it by publishing
//!   rows through the redb store (`LibraryStore::Derived::Publish`) or by
//!   emitting a typed Rust/TS projection; add a rule only when the file is an
//!   external boundary or a fixture, with the reason in `Justification`.
//! - Maintained `.mjs`/`.js`/`.cjs` scripts under `.config/land/**` are
//!   `Error`s: generators and drift checks belong to the Rust owner (`Maintain
//!   <Generator>`, `Maintain Validate`).
//! - Read-only: the policy is a typed Rust table, not a generated baseline, so
//!   no `--UpdateBaseline` path can silently ratchet new debt.
//! - `MUST` be registered in `Validate::Registry::All`, which makes it run in
//!   `Maintain Validate` and in `Maintain Gate` through
//!   `Gate::Derivation::ValidationHarnessCheck` (mechanism: one registry row).
//! - `MUST` report every unclassified artifact, not stop at the first
//!   (mechanism: one `Error` row per unmatched path, in sorted path order).
//!
//! ## Limits
//!
//! - `Target/**` is build output, not checked-in artifacts, and is not scanned;
//!   neither are Element-root JSON outputs outside a `Generated` directory.
//! - The matcher understands `*` (within one path segment) and `**` (zero or
//!   more segments) only; a rule is a path pattern, not a content check.
//! - Legacy rules are a ratchet of paths that existed when the gate landed;
//!   shrinking the table is progress, growing it requires deleting the artifact
//!   or proving an external boundary.

/// How a scanned JSON path is classified by the boundary policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
	/// External wire boundary or export manifest: JSON is the contract.
	External,

	/// Golden snapshot, validator harness configuration or test fixture.
	Fixture,

	/// Legacy internal derivation/cache/handoff artifact ratcheted out.
	Legacy,
}

/// One explicit boundary rule: a relative path pattern and its justification.
#[derive(Debug, Clone, Copy)]
pub struct Rule {
	/// Relative path pattern: `*` within one segment, `**` across segments.
	pub Pattern:&'static str,

	/// Classification when the pattern matches.
	pub Class:Class,

	/// Owning Element or Maintain domain that must migrate a legacy artifact.
	pub Owner:&'static str,

	/// Why the rule exists and what the owner must do.
	pub Justification:&'static str,
}

/// The explicit allowlist and legacy ratchet, in match order.
pub const Rules:&[Rule] = &[
	Rule {
		Pattern:"Element/Maintain/Configuration/Validate/**/*.json",
		Class:Class::Fixture,
		Owner:"Maintain.Validate",
		Justification:"Validator harness configuration (Derivations.json), golden snapshot (Golden/GeneratedArtifacts.json) and ratchet baselines (Baseline/*.json); read only by Maintain Validate, never a derivation hand-off.",
	},
	Rule {
		Pattern:"**/BUILD.json",
		Class:Class::External,
		Owner:"build package",
		Justification:"Build/export manifest at the package boundary: an allowed external manifest.",
	},
	Rule {
		Pattern:"**/package.json",
		Class:Class::External,
		Owner:"upstream package",
		Justification:"Upstream/package manifest input: an external wire boundary.",
	},
	Rule {
		Pattern:".config/land/generated/feature-core/Certificate.json",
		Class:Class::Legacy,
		Owner:"Maintain.FeatureCore",
		Justification:"Canonical Land.Certificate/1 provenance document only; the feature/capability/profile rows are typed Rust/TS projections (Mountain Manifest.rs, Sky Defines.ts, Maintain Profile_Descriptors.rs) and LibraryStore::Derived::FeatureGraph rows, no JSON matrix or per-profile snapshots are emitted.",
	},
	Rule {
		Pattern:".config/land/generated/feature-matrix/Certificate.json",
		Class:Class::Legacy,
		Owner:"Maintain.FeatureMatrix",
		Justification:"Canonical Land.Certificate/1 provenance document only; the feature-gate/knowledge view is a typed in-memory view over the FeatureCore graph, no JSON matrix is emitted.",
	},
	Rule {
		Pattern:".config/land/generated/feature-conformance/Certificate.json",
		Class:Class::Legacy,
		Owner:"Maintain.FeatureConformance",
		Justification:"Canonical Land.Certificate/1 provenance document only; the conformance matrix is a typed view over the FeatureCore graph with a human-readable Report.md, no JSON matrix is emitted.",
	},
	Rule {
		Pattern:".config/land/generated/knowledge-dce/Certificate.json",
		Class:Class::Legacy,
		Owner:"Maintain.KnowledgeDCE",
		Justification:"Canonical Land.Certificate/1 provenance document only; the plan and state are typed Derived::KnowledgeDCEPlan and Derived::KnowledgeDCEState rows in Target/Knowledge.redb (KnowledgeDCE::Rows), no JSON plan/state artifact is emitted.",
	},
	Rule {
		Pattern:".config/land/generated/contribution-graph/Certificate.json",
		Class:Class::Legacy,
		Owner:"Maintain.ContributionGraph",
		Justification:"Canonical Land.Certificate/1 provenance document only; the contribution graph report is typed Derived::ContributionGraphReport rows in Target/Knowledge.redb (Render::Rows/Publish), no JSON report is emitted.",
	},
	Rule {
		Pattern:".config/land/generated/platform-freeze/*.json",
		Class:Class::Legacy,
		Owner:"Maintain.PlatformFreeze",
		Justification:"Platform-freeze certificate; keep provenance with the typed output.",
	},
	Rule {
		Pattern:"Element/Rest/Generated/Fact/vscode-*.json",
		Class:Class::Legacy,
		Owner:"Rest.Fact.Upstream.VSCodeSchema",
		Justification:"Upstream VS Code schema/API/protocol/types/dts side-pass facts (about 2.8 MB, mostly vscode-protocol.json); MainThreadProtocol, Derive FactKeys, Inventory_Drift and ReactorSchema read them. Publish typed redb rows and delete the JSON writers and readers.",
	},
	Rule {
		Pattern:"Element/Rest/Generated/Fact/meta.json",
		Class:Class::Legacy,
		Owner:"Rest.Fact",
		Justification:"Scan coverage metadata of the staged fact generation (matched/scanned/skipped); keep it with the commit manifest in redb metadata when the manifest moves.",
	},
	Rule {
		Pattern:"Element/Rest/Generated/Fact/manifest.json",
		Class:Class::Legacy,
		Owner:"Rest.Fact",
		Justification:"Commit marker of the remaining side-pass fact tree read by Hosted::FactSnapshot, Facts::Check and RestFacts; move the snapshot into redb metadata and delete the JSON manifest.",
	},
	Rule {
		Pattern:"Element/Cocoon/Configuration/Generated/*.json",
		Class:Class::Legacy,
		Owner:"Water.Emit",
		Justification:".Water_Emit.json incremental emit state manifest; keep emit state in a typed in-memory BTreeMap or the store, not a JSON hand-off.",
	},
	Rule {
		Pattern:"Element/Vine/Configuration/Generated/*.json",
		Class:Class::Legacy,
		Owner:"Water.Emit",
		Justification:".Water_Emit.json incremental emit state manifest; keep emit state in a typed in-memory BTreeMap or the store, not a JSON hand-off.",
	},
	Rule {
		Pattern:"Element/Mountain/Configuration/Generated/Water/*.json",
		Class:Class::Legacy,
		Owner:"Water.Emit",
		Justification:"Generated language-feature surface lookup (ILanguageFeaturesService.json) and emit state manifest; emit a typed Rust/TS table instead of JSON.",
	},
	Rule {
		Pattern:"Element/Water/Generated/**/*.json",
		Class:Class::Legacy,
		Owner:"Water.Emit",
		Justification:"Generated language-feature surface lookup; emit a typed Rust/TS table instead of JSON.",
	},
	Rule {
		Pattern:"Element/Mountain/Configuration/Generated/Tauri/Certificate.json",
		Class:Class::Legacy,
		Owner:"Maintain.Tools.TauriSurface",
		Justification:"Derivation certificate for generated Tauri artifacts.",
	},
	Rule {
		Pattern:"Element/**/Generated/**/*.certificate.json",
		Class:Class::Legacy,
		Owner:"Maintain.Derivation",
		Justification:"Per-domain Land.Certificate/1 documents (Asset, Fact, IPC, ReactorConformance); provenance for outputs that move to typed projections or redb rows.",
	},
	Rule {
		Pattern:"Element/Mountain/Configuration/Source/IPC/Generated/*.json",
		Class:Class::Legacy,
		Owner:"Mountain.IPC",
		Justification:"Handler registry and discard vocabulary; emit typed Rust tables and keep the registry in memory or the store.",
	},
	Rule {
		Pattern:"Element/Mountain/Configuration/Source/IPC/ReactorConformance/Generated/*.json",
		Class:Class::Legacy,
		Owner:"Maintain.Derivation.Conformance",
		Justification:"Reactor conformance certificate manifest and certificate; publish rows to redb or emit typed projections.",
	},
	Rule {
		Pattern:"Element/Exchange/Configuration/Generated/*.json",
		Class:Class::Legacy,
		Owner:"Exchange.Catalog",
		Justification:"Exchange catalog summary and generation summary; the typed Rust Catalog model already exists, so emit a typed projection or redb rows.",
	},
	Rule {
		Pattern:"Element/Sky/Source/Generated/**/*.json",
		Class:Class::Legacy,
		Owner:"Maintain.DTO",
		Justification:"DTO derivation certificate alongside the generated typed DTO projections.",
	},
	Rule {
		Pattern:"Element/Maintain/Model/Generation.json",
		Class:Class::Legacy,
		Owner:"Maintain.Codegen",
		Justification:"Generation ledger registry (producer/source/outputs); fold rows into typed Rust tables or redb instead of a JSON registry.",
	},
	Rule {
		Pattern:"Element/Maintain/Model/ImplementationState.json",
		Class:Class::Legacy,
		Owner:"Maintain.Implementation",
		Justification:"1.7 MB generated implementation ledger compared by Implementation_State_Check; publish rows to the redb store or emit a typed projection.",
	},
];

/// Roots walked for `.json` artifacts outside `Element/**/Generated/**`.
const Config_Roots:&[&str] = &[
	".config/land/generated",
	".config/land/state-authority",
	"Element/Maintain/Model",
	"Element/Maintain/Configuration/Validate",
];

/// Directory names never descended into while looking for generated artifacts.
const Element_Ignore_Dirs:&[&str] = &[
	"node_modules",
	"Target",
	"target",
	".git",
	".turbo",
	".astro",
	"dist",
	"coverage",
	"Documentation",
	"Test",
	"tests",
	"TestHarness",
	"Harness",
	"fixtures",
	"Fixtures",
	"__fixtures__",
	"vendor",
	"Vendor",
	"Dependency",
	"doc",
];

/// Directory names never descended into under `.config/land`.
const Config_Ignore_Dirs:&[&str] =
	&["node_modules", "Target", "target", ".git", "dist", "coverage", ".turbo"];

/// Report internal JSON artifacts that are new, and ratchet the legacy ones.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::New("json-boundary");

	let mut Json_Files:Vec<String> = Vec::new();

	let Element_Options = Walk_Options {
		Extensions:Some(&[".json"]),

		Ignore_Dirs:Element_Ignore_Dirs,

		Ignore_File:None,

		Max_Bytes:None,
	};

	for File in Walk(&Root.join("Element"), &Element_Options) {
		let Relative = Relative_To(&Root, &File);

		if Relative.split('/').any(|Segment| Segment == "Generated") {
			Json_Files.push(Relative);
		}
	}

	let Config_Options = Walk_Options {
		Extensions:Some(&[".json"]),

		Ignore_Dirs:Config_Ignore_Dirs,

		Ignore_File:None,

		Max_Bytes:None,
	};

	for Prefix in Config_Roots {
		for File in Walk(&Root.join(*Prefix), &Config_Options) {
			Json_Files.push(Relative_To(&Root, &File));
		}
	}

	Json_Files.sort();

	Json_Files.dedup();

	let mut New_Files:Vec<String> = Vec::new();

	let mut Legacy:std::collections::BTreeMap<usize, (usize, u64)> =
		std::collections::BTreeMap::new();

	let mut Allowed:usize = 0;

	for Relative in &Json_Files {
		let Matched = Rules
			.iter()
			.enumerate()
			.find(|(_, Rule)| Pattern_Matches(Rule.Pattern, Relative));

		match Matched {
			Some((Index, Rule)) => {
				match Rule.Class {
					Class::Legacy => {
						let Bytes =
							std::fs::metadata(Root.join(Relative.as_str()))
								.map(|Metadata| Metadata.len())
								.unwrap_or(0);

						let Entry = Legacy.entry(Index).or_insert((0, 0));

						Entry.0 += 1;

						Entry.1 += Bytes;
					},

					Class::External | Class::Fixture => {
						Allowed += 1;
					},
				}
			},

			None => New_Files.push(Relative.clone()),
		}
	}

	if New_Files.is_empty() {
		Out.Pass(
			"no-new-internal-json",
			&format!(
				"{} JSON artifact(s) under internal scopes classified; 0 new internal derivation artifacts ({} external/fixture allowed, {} legacy ratcheted)",
				Json_Files.len(),
				Allowed,
				Legacy.values().map(|Each| Each.0).sum::<usize>(),
			),
		);
	} else {
		for Relative in &New_Files {
			Out.Error(
				"no-new-internal-json",
				&format!(
					"{Relative}: new internal JSON artifact; publish rows through the redb store (LibraryStore::Derived::Publish) or emit a typed Rust/TS projection. Add a justified rule in Validate/Check/JSON_Boundary.rs only for an external boundary or a fixture"
				),
			);
		}
	}

	let Legacy_Files:usize = Legacy.values().map(|Each| Each.0).sum();

	let Legacy_Bytes:u64 = Legacy.values().map(|Each| Each.1).sum();

	if Legacy_Files > 0 {
		Out.Warn(
			"legacy-internal-json",
			&format!(
				"{Legacy_Files} legacy internal derivation/cache/handoff JSON artifact(s), {Legacy_Bytes} bytes, remain; migrate them to redb tables (LibraryStore::Derived) or typed Rust/TS projections and delete the JSON writer, reader and file together"
			),
		);

		for (Index, (Count, Bytes)) in &Legacy {
			if let Some(Rule) = Rules.get(*Index) {
				Out.Info(
					"legacy-owner",
					&format!(
						"{}: {Count} artifact(s), {Bytes} bytes — {}",
						Rule.Owner, Rule.Justification
					),
				);
			}
		}
	}

	let Script_Options = Walk_Options {
		Extensions:Some(&[".mjs", ".js", ".cjs"]),

		Ignore_Dirs:Config_Ignore_Dirs,

		Ignore_File:None,

		Max_Bytes:None,
	};

	let mut Scripts:Vec<String> =
		Walk(&Root.join(".config/land"), &Script_Options)
			.into_iter()
			.map(|File| Relative_To(&Root, &File))
			.collect();

	Scripts.sort();

	if Scripts.is_empty() {
		Out.Pass(
			"no-maintained-config-script",
			"no maintained .mjs/.js/.cjs scripts under .config/land",
		);
	} else {
		for Script in &Scripts {
			Out.Error(
				"no-maintained-config-script",
				&format!(
					"{Script}: maintained .mjs/.js script under .config/land; move this generator or drift check into its Rust owner (Maintain <Generator> or Maintain Validate)"
				),
			);
		}
	}

	Out
}

/// Whether a relative path matches a `Rules` pattern.
pub fn Pattern_Matches(Pattern:&str, Relative:&str) -> bool {
	let Pattern_Segments:Vec<&str> = Pattern.split('/').collect();

	let Path_Segments:Vec<&str> = Relative.split('/').collect();

	Segments_Match(&Pattern_Segments, &Path_Segments)
}

fn Segments_Match(Pattern:&[&str], Path:&[&str]) -> bool {
	let Some((First, Rest)) = Pattern.split_first() else {
		return Path.is_empty();
	};

	if *First == "**" {
		if Rest.is_empty() {
			return true;
		}

		return (0..=Path.len())
			.any(|Skip| Segments_Match(Rest, &Path[Skip..]));
	}

	let Some((Name, Remaining)) = Path.split_first() else {
		return false;
	};

	Wildcard_Match(First, Name) && Segments_Match(Rest, Remaining)
}

/// Whether a single path segment matches a pattern where `*` matches any run
/// of characters within the segment.
fn Wildcard_Match(Pattern:&str, Name:&str) -> bool {
	let Pattern_Chars:Vec<char> = Pattern.chars().collect();

	let Name_Chars:Vec<char> = Name.chars().collect();

	let mut Reachable =
		vec![vec![false; Name_Chars.len() + 1]; Pattern_Chars.len() + 1];

	Reachable[0][0] = true;

	for Pattern_Index in 0..Pattern_Chars.len() {
		for Name_Index in 0..=Name_Chars.len() {
			if !Reachable[Pattern_Index][Name_Index] {
				continue;
			}

			if Pattern_Chars[Pattern_Index] == '*' {
				Reachable[Pattern_Index + 1][Name_Index] = true;

				if Name_Index < Name_Chars.len() {
					Reachable[Pattern_Index][Name_Index + 1] = true;
				}
			} else if Name_Index < Name_Chars.len()
				&& Pattern_Chars[Pattern_Index] == Name_Chars[Name_Index]
			{
				Reachable[Pattern_Index + 1][Name_Index + 1] = true;
			}
		}
	}

	Reachable[Pattern_Chars.len()][Name_Chars.len()]
}

use crate::Validate::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
