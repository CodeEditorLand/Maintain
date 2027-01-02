//! # LanguageAssociations::Compute: normalize contribution rows into typed tables
//!
//! ## Contract
//!
//! - `Fn(&InputFacts) -> Result<Output, String>`: walks built-in extension
//!   manifests in canonical order (extension id ascending, manifest language
//!   order, each association list in its fact order), appends supplemental
//!   languages and aliases, lowercases every association key, deduplicates
//!   identical `(key, language)` pairs keeping the last occurrence and sorts
//!   aliases and language ids.
//! - Refuses a contribution fact whose language rows lack `Filenames` or
//!   `FilenamePatterns` with a message naming `Rest Fact`; a stale pre-field
//!   fact never silently produces a table with every filename missing.
//! - `Digest_Of`: length-prefixed SHA-256 over the canonical table rows
//!   (`E`/`F`/`P`/`A`/`L`), independent of the digest field itself.
//! - Non-fatal collisions (the same lowercased association or alias offered by
//!   more than one language) become sorted `Note` findings; the last canonical
//!   row wins, matching VS Code's last-registered rule.
//!
//! ## Limits
//!
//! - The canonical order is the fact's deterministic order, not the upstream
//!   extension load order: the Rest contribution fact sorts extension rows and
//!   association lists. Built-in cross-language collisions are reported as
//!   findings so a future manifest change that makes order observable surfaces
//!   in the certificate instead of silently changing a winner.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	Facts::{
		ContributionFact,
		InputFacts,
		Language_IDs_Of,
		ManifestExtension,
		Supplemental,
	},
	Model::{
		AliasRow,
		Counts,
		ExtensionRow,
		FilenameRow,
		Finding,
		Output,
		Output_Schema,
		PatternRow,
	},
};

fn Push_Part(Buffer: &mut Vec<u8>, Text: &str) {
	Buffer.extend_from_slice(&(Text.len() as u64).to_le_bytes());

	Buffer.extend_from_slice(Text.as_bytes());
}

/// Length-prefixed SHA-256 of the canonical typed tables.
pub fn Digest_Of(Output: &Output) -> String {
	let mut Buffer: Vec<u8> = Vec::new();

	Push_Part(&mut Buffer, Output.Schema.as_str());

	for Row in &Output.Extensions {
		Push_Part(
			&mut Buffer,
			&format!("E\t{}\t{}", Row.Extension, Row.Language),
		);
	}

	for Row in &Output.Filenames {
		Push_Part(
			&mut Buffer,
			&format!("F\t{}\t{}", Row.Filename, Row.Language),
		);
	}

	for Row in &Output.FilenamePatterns {
		Push_Part(
			&mut Buffer,
			&format!(
				"P\t{}\t{}\t{}",
				Row.Pattern,
				Row.Language,
				match Row.OnPath {
					true => "true",

					false => "false",
				}
			),
		);
	}

	for Row in &Output.Aliases {
		Push_Part(&mut Buffer, &format!("A\t{}\t{}", Row.Alias, Row.Language));
	}

	for Row in &Output.LanguageIDs {
		Push_Part(&mut Buffer, &format!("L\t{}", Row));
	}

	Hosted::Digest::Bytes::Fn(&Buffer)
}

/// Keep the last occurrence of each key, preserving the surviving row order.
fn Dedup_Last<T>(Rows: Vec<T>, Key: impl Fn(&T) -> String) -> Vec<T> {
	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	let mut Out: Vec<T> = Vec::new();

	for Row in Rows.into_iter().rev() {
		if Seen.insert(Key(&Row)) {
			Out.push(Row);
		}
	}

	Out.reverse();

	Out
}

fn Insert_Alias(
	Aliases: &mut BBTreeMap<String, String>,

	Conflicts: &mut BBTreeMap<String, BBTreeSet<String>>,

	Key: String,

	Target: String,
) {
	if Key.is_empty() || Target.is_empty() {
		return;
	}

	if let Some(Previous) = Aliases.get(&Key) {
		if Previous != &Target {
			let Entry = Conflicts.entry(Key.clone()).or_default();

			Entry.insert(Previous.clone());

			Entry.insert(Target.clone());
		}
	}

	Aliases.insert(Key, Target);
}

fn Alias_Key(Text: &str) -> String { Text.trim().to_ascii_lowercase() }

fn Language_Rows<'a>(
	Extensions: &'a [ManifestExtension],
) -> Vec<&'a ManifestExtension> {
	let mut Out: Vec<&'a ManifestExtension> = Extensions.iter().collect();

	Out.sort_by(|A, B| A.ID.cmp(&B.ID));

	Out
}

fn Collect_Collisions(
	Findings: &mut Vec<Finding>,

	Code: &str,

	Subject: &str,

	Rows: Vec<(String, String)>,
) {
	let mut Languages: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for (Key, Language) in Rows {
		Languages.entry(Key).or_default().insert(Language);
	}

	for (Key, Owners) in Languages {
		if Owners.len() > 1 {
			Findings.push(Finding {
				Severity:String::from("Note"),
				Code:String::from(Code),
				Message:format!(
					"{Subject} `{Key}` is contributed by {} languages ({}); the last canonical row wins",

					Owners.len(),

					Owners.into_iter().collect::<Vec<_>>().join(", ")
				),
				Subject:Some(Key),
			});
		}
	}
}

/// Normalize the typed inputs into the association tables.
pub fn Fn(Input: &InputFacts) -> Result<Output, String> {
	let Contributions: &ContributionFact = &Input.Contributions;

	let Supplemental: &Supplemental = &Input.Supplemental;

	if Contributions.Extensions.is_empty() {
		return Err(String::from(
			"language-association fact has no Extensions rows; run `Rest Fact` to refresh the Target/Knowledge.redb contribution rows",
		));
	}

	let mut Raw_Extensions: Vec<ExtensionRow> = Vec::new();

	let mut Raw_Filenames: Vec<FilenameRow> = Vec::new();

	let mut Raw_Patterns: Vec<PatternRow> = Vec::new();

	let mut Aliases: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Conflicts: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for Extension in Language_Rows(&Contributions.Extensions) {
		for Language in &Extension.Languages {
			let ID = Language.ID.trim();

			if ID.is_empty() {
				continue;
			}

			let Some(Filenames) = Language.Filenames.as_ref() else {
				return Err(format!(
					"language-association fact {} language `{ID}` has no `Filenames` field; refresh the Target/Knowledge.redb contribution rows with `Rest Fact` (the Rest contribution projection emits `Filenames` and `FilenamePatterns`)",
					Extension.ID
				));
			};

			let Some(FilenamePatterns) = Language.FilenamePatterns.as_ref()
			else {
				return Err(format!(
					"language-association fact {} language `{ID}` has no `FilenamePatterns` field; refresh the Target/Knowledge.redb contribution rows with `Rest Fact` (the Rest contribution projection emits `Filenames` and `FilenamePatterns`)",
					Extension.ID
				));
			};

			let Target = ID.to_string();

			Insert_Alias(
				&mut Aliases,
				&mut Conflicts,
				Alias_Key(ID),
				Target.clone(),
			);

			for Alias in &Language.Aliases {
				Insert_Alias(
					&mut Aliases,
					&mut Conflicts,
					Alias_Key(Alias),
					Target.clone(),
				);
			}

			for Raw in &Language.Extensions {
				let Value = Raw.trim().to_ascii_lowercase();

				if Value.is_empty() {
					continue;
				}

				Raw_Extensions.push(ExtensionRow {
					Extension: Value,
					Language: Target.clone(),
				});
			}

			for Raw in Filenames {
				let Value = Raw.trim().to_ascii_lowercase();

				if Value.is_empty() {
					continue;
				}

				Raw_Filenames.push(FilenameRow {
					Filename: Value,
					Language: Target.clone(),
				});
			}

			for Raw in FilenamePatterns {
				let Value = Raw.trim().to_ascii_lowercase();

				if Value.is_empty() {
					continue;
				}

				Raw_Patterns.push(PatternRow {
					OnPath: Value.contains('/'),
					Pattern: Value,
					Language: Target.clone(),
				});
			}
		}
	}

	for Language in &Supplemental.Languages {
		let ID = Language.ID.trim();

		if ID.is_empty() {
			return Err(String::from(
				"language-association supplemental language has an empty ID",
			));
		}

		let Target = ID.to_string();

		Language_IDs.push(Target.clone());

		Insert_Alias(
			&mut Aliases,
			&mut Conflicts,
			Alias_Key(ID),
			Target.clone(),
		);

		for Alias in &Language.Aliases {
			Insert_Alias(
				&mut Aliases,
				&mut Conflicts,
				Alias_Key(Alias),
				Target.clone(),
			);
		}

		for Raw in &Language.Extensions {
			let Value = Raw.trim().to_ascii_lowercase();

			if Value.is_empty() {
				continue;
			}

			Raw_Extensions.push(ExtensionRow {
				Extension: Value,
				Language: Target.clone(),
			});
		}

		for Raw in &Language.Filenames {
			let Value = Raw.trim().to_ascii_lowercase();

			if Value.is_empty() {
				continue;
			}

			Raw_Filenames.push(FilenameRow {
				Filename: Value,
				Language: Target.clone(),
			});
		}

		for Raw in &Language.FilenamePatterns {
			let Value = Raw.trim().to_ascii_lowercase();

			if Value.is_empty() {
				continue;
			}

			Raw_Patterns.push(PatternRow {
				OnPath: Value.contains('/'),
				Pattern: Value,
				Language: Target.clone(),
			});
		}
	}

	for Always in &Supplemental.AlwaysIDs {
		let ID = Always.trim();

		if ID.is_empty() {
			continue;
		}

		Aliases.entry(Alias_Key(ID)).or_insert_with(|| ID.to_string());
	}

	let Language_IDs = Language_IDs_Of(Contributions, Supplemental)?.All();

	let Known: BBTreeSet<String> = Language_IDs.iter().cloned().collect();

	for Alias in &Supplemental.Aliases {
		let Key = Alias_Key(&Alias.Alias);

		let Target = Alias.Language.trim();

		if Key.is_empty() || Target.is_empty() {
			return Err(String::from(
				"language-association supplemental alias needs both Alias and Language",
			));
		}

		if !Known.contains(Target) {
			return Err(format!(
				"language-association supplemental alias `{}` targets unknown language `{Target}`",
				Alias.Alias
			));
		}

		Insert_Alias(&mut Aliases, &mut Conflicts, Key, Target.to_string());
	}

	let Extensions = Dedup_Last(Raw_Extensions, |Row| {
		format!("{}\t{}", Row.Extension, Row.Language)
	});

	let Filenames = Dedup_Last(Raw_Filenames, |Row| {
		format!("{}\t{}", Row.Filename, Row.Language)
	});

	let FilenamePatterns = Dedup_Last(Raw_Patterns, |Row| {
		format!("{}\t{}", Row.Pattern, Row.Language)
	});

	let Aliases: Vec<AliasRow> = Aliases
		.into_iter()
		.map(|(Alias, Language)| AliasRow { Alias, Language })
		.collect();

	let mut Findings: Vec<Finding> = Vec::new();

	Collect_Collisions(
		&mut Findings,
		"extension-collision",
		"extension",
		Extensions
			.iter()
			.map(|Row| (Row.Extension.clone(), Row.Language.clone()))
			.collect(),
	);

	Collect_Collisions(
		&mut Findings,
		"filename-collision",
		"filename",
		Filenames
			.iter()
			.map(|Row| (Row.Filename.clone(), Row.Language.clone()))
			.collect(),
	);

	Collect_Collisions(
		&mut Findings,
		"filename-pattern-collision",
		"filename pattern",
		FilenamePatterns
			.iter()
			.map(|Row| (Row.Pattern.clone(), Row.Language.clone()))
			.collect(),
	);

	for (Alias, Owners) in Conflicts {
		if Owners.len() > 1 {
			Findings.push(Finding {
				Severity:String::from("Note"),
				Code:String::from("alias-collision"),
				Message:format!(
					"alias `{Alias}` maps to {} languages ({}); the last canonical mapping wins",

					Owners.len(),

					Owners.into_iter().collect::<Vec<_>>().join(", ")
				),
				Subject:Some(Alias),
			});
		}
	}

	Findings.sort_by(|A, B| {
		(&A.Code, &A.Subject, &A.Message)
			.cmp(&(&B.Code, &B.Subject, &B.Message))
	});

	let Counts = Counts {
		Extensions: Extensions.len(),

		Filenames: Filenames.len(),

		FilenamePatterns: FilenamePatterns.len(),

		Aliases: Aliases.len(),

		Languages: Language_IDs.len(),

		Supplemental: Supplemental.Languages.len(),
	};

	let mut Output = Output {
		Schema: Output_Schema.to_string(),

		Digest: String::new(),

		Extensions,

		Filenames,

		FilenamePatterns,

		Aliases,

		LanguageIDs: Language_IDs,

		Counts,

		Findings,

		Inputs: Input.Inputs.clone(),
	};

	Output.Digest = Digest_Of(&Output);

	Ok(Output)
}

#[cfg(test)]
mod Tests {
	use super::Fn;
	use crate::Facts::{
		ContributionFact,
		InputFacts,
		Language_IDs_Of,
		ManifestExtension,
		ManifestLanguage,
		Supplemental,
		SupplementalLanguage,
	};

	#[test]
	fn canonical_extraction_and_compute_preserve_contributed_and_always_ids() {
		let Contributions = ContributionFact {
			Schema: String::from("Land.VSCodeContributions/1"),
			Scanned: 1,
			Skipped: 0,
			Extensions: vec![ManifestExtension {
				ID: String::from("builtin"),
				Directory: String::from("builtin"),
				Languages: vec![ManifestLanguage {
					ID: String::from(" rust "),
					Aliases: vec![],
					Extensions: vec![String::from(".rs")],
					Filenames: Some(vec![]),
					FilenamePatterns: Some(vec![]),
				}],
			}],
		};

		let Supplemental = Supplemental {
			Schema: String::from("Land.LanguageAssociationsSupplemental/1"),
			Languages: vec![SupplementalLanguage {
				ID: String::from("toml"),
				Aliases: vec![],
				Extensions: vec![String::from(".toml")],
				Filenames: vec![],
				FilenamePatterns: vec![],
			}],
			Aliases: vec![],
			AlwaysIDs: vec![String::from("plaintext"), String::from(" ")],
		};

		let Extracted =
			Language_IDs_Of(&Contributions, &Supplemental).expect("language ids");

		assert_eq!(
			Extracted.Contributed,
			vec![String::from("rust"), String::from("toml")]
		);
		assert_eq!(Extracted.AlwaysIDs, vec![String::from("plaintext")]);
		assert_eq!(
			Extracted.All(),
			vec![
				String::from("plaintext"),
				String::from("rust"),
				String::from("toml"),
			]
		);

		let Input = InputFacts { Contributions, Supplemental, Inputs: vec![] };

		let Output = Fn(&Input).expect("association output");

		assert_eq!(Output.LanguageIDs, Extracted.All());
	}

	#[test]
	fn canonical_extraction_refuses_empty_supplemental_language_id() {
		let Contributions = ContributionFact::default();
		let Supplemental = Supplemental {
			Languages: vec![SupplementalLanguage::default()],
			..Supplemental::default()
		};

		let Error = Language_IDs_Of(&Contributions, &Supplemental)
			.expect_err("empty supplemental language id must be refused");

		assert_eq!(
			Error,
			"language-association supplemental language has an empty ID"
		);
	}
}
