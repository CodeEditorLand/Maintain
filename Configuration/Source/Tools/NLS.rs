//! # Tools::NLS: validate Rest's generated NLS artefacts
//!
//! ## Contract
//!
//! - Discovers compiled output directories under `Element/Rest/Target/Bundle`
//!   (or accepts explicit directories) that carry `nls.messages.json`.
//! - `nls.messages.json` is a non-empty array of non-empty strings.
//! - `nls.messages.js` parses through OXC and its
//!   `globalThis._VSCODE_NLS_MESSAGES = [...]` array equals
//!   `nls.messages.json`; the script is never executed.
//! - Every module in `nls.keys.json` has the same keys (text and order) in
//!   `nls.metadata.json`, one default message per key, no metadata module is
//!   missing from `nls.keys.json`, and concatenating the metadata messages in
//!   key order reproduces the flat message array exactly.
//! - With `--Locale <file>`, a translated message array must have the same
//!   length as the English one; empty strings are missing translations and
//!   extra entries are unused translations, each reported by index and key.
//! - Duplicate keys inside one module are legal and only counted.
//! - `Check(Root) -> Validate::Report::Report` (registered as `nls`) validates
//!   discovered outputs; with no build output it reports an `info` skip.
//! - The same `nls` check verifies the committed typed projections emitted by
//!   `Tools::NLS::Projection` (extension manifest NLS bundles and the locale
//!   registry) against the pinned upstream inputs and reports stale or missing
//!   files with the exact regeneration command.
//!
//! ## Limits
//!
//! - Writes nothing; exit code 1 on any failed check.
//! - `nls.messages.js` must use the literal string-array form Rest emits.
//!
//! Because: the runtime looks a message up by array index, so the flat array,
//! per-module messages and key lists must describe exactly the same slots.
//! The typed projections are rendered from the same upstream inputs by the
//! `tools.nls` derivation domain, which `Maintain Build` emits before
//! consumers compile.

use std::path::{Path, PathBuf};

/// Typed NLS projection generator and drift check.
pub mod Projection;

/// The compiled bundle root under Rest.
pub const BUNDLE_ROOT:&str = "Element/Rest/Target/Bundle";

/// Check the default discovered NLS outputs and return the shared report.
///
/// Registered as `nls` by `Validate::Registry`.
pub fn Check(Root:&Path) -> crate::Validate::Report::Report {

	let (mut Report, _) = ValidateTargets(Root, None, &[]);

	Check_Projection(Root, &mut Report);

	Report
}

/// Check the committed typed NLS projections against the pinned upstream
/// inputs; never writes.
fn Check_Projection(Root:&Path, Report:&mut crate::Validate::Report::Report) {

	match Projection::Drift(Root) {
		Ok(Drift) if Drift.is_empty() => {
			Report.Check("NLS typed projections are current", true, "");
		},

		Ok(Drift) => {
			for Each in Drift {
				Report.Error(
					&format!("NLS typed projection drift: {Each}"),

					&format!("run `{}`", Projection::REGEN),
				);
			}
		},

		Err(Cause) => {
			Report.Error("NLS typed projection derivation failed", &Cause);
		},
	}
}

/// Validate the given (or discovered) output directories; returns the report
/// and the number of targets considered.
fn ValidateTargets(
	Root:&Path,

	Locale:Option<&Path>,

	Directories:&[PathBuf],
) -> (crate::Validate::Report::Report, usize) {

	use crate::Validate::Report::Report;

	let mut Report = Report::New("nls");

	let Targets = match Directories.is_empty() {
		true => Discover(Root),

		false => {
			Directories
				.iter()
				.map(|Each| {
					if Each.is_absolute() {
						Each.clone()
					} else {
						std::env::current_dir()
							.unwrap_or_else(|_| PathBuf::from("."))
							.join(Each)
					}
				})
				.collect()
		},
	};

	if Targets.is_empty() {
		Report.Info(
			"no compiled NLS output directory found; build a bundle first or pass <out-dir>",

			"",
		);

		return (Report, 0);
	}

	for Out in &Targets {
		if !Out.join("nls.messages.json").exists() {
			Report.Error(
				&format!("{}: nls.messages.json missing", Out.display()),

				"",
			);

			continue;
		}

		ValidateDir(Root, Out, Locale, &mut Report);
	}

	(Report, Targets.len())
}

/// Discover compiled output directories that carry the NLS artefacts.
fn Discover(Root:&Path) -> Vec<PathBuf> {

	let BundleRoot = Root.join(BUNDLE_ROOT);

	let Ok(Variants) = std::fs::read_dir(&BundleRoot) else {
		return Vec::new();
	};

	let mut Found = Vec::new();

	let mut Variants =
		Variants.filter_map(|Each| Each.ok()).collect::<Vec<_>>();

	Variants.sort_by_key(|Each| Each.file_name());

	for Variant in Variants {
		let VariantDir = Variant.path();

		if !VariantDir.is_dir() {
			continue;
		}

		let Ok(Hosts) = std::fs::read_dir(&VariantDir) else {
			continue;
		};

		let mut Hosts = Hosts.filter_map(|Each| Each.ok()).collect::<Vec<_>>();

		Hosts.sort_by_key(|Each| Each.file_name());

		for Host in Hosts {
			let Out = Host.path();

			if Out.join("nls.messages.json").exists() {
				Found.push(Out);
			}
		}
	}

	Found.sort();

	Found
}

/// Validate one compiled output directory.
fn ValidateDir(
	Root:&Path,

	Out:&Path,

	Locale:Option<&Path>,

	Report:&mut crate::Validate::Report::Report,
) {

	let Label = RelativePosix(Root, Out);

	let MessagesFile = Out.join("nls.messages.json");

	let ScriptFile = Out.join("nls.messages.js");

	let KeysFile = Out.join("nls.keys.json");

	let MetadataFile = Out.join("nls.metadata.json");

	let MessagesValue = match ReadJSONFile(&MessagesFile) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report
				.Error(&format!("{Label}: nls.messages.json readable"), &Cause);

			return;
		},
	};

	let Some(Messages) = MessagesValue.as_array() else {
		Report.Check(
			&format!("{Label}: nls.messages.json is an array"),

			false,

			"",
		);

		return;
	};

	Report.Check(&format!("{Label}: nls.messages.json is an array"), true, "");

	Report.Check(
		&format!("{Label}: nls.messages.json is non-empty"),

		!Messages.is_empty(),

		&format!("{} entries", Messages.len()),
	);

	let mut EmptyMessages = 0usize;

	let mut NonStringMessages = 0usize;

	for (Index, Message) in Messages.iter().enumerate() {
		match Message.as_str() {
			Some(Text) => {
				if Text.is_empty() {
					EmptyMessages += 1;
				}
			},

			None => {
				NonStringMessages += 1;

				Report.Check(
					&format!("{Label}: message[{Index}] is a string"),

					false,

					JsTypeof(Message),
				);
			},
		}
	}

	Report.Check(
		&format!("{Label}: every message is non-empty"),

		EmptyMessages == 0,

		&format!("{EmptyMessages} empty default message(s)"),
	);

	Report.Check(
		&format!("{Label}: every message is a string"),

		NonStringMessages == 0,

		&format!("{NonStringMessages} non-string entry(ies)"),
	);

	if ScriptFile.exists() {
		let ScriptResult = std::fs::read_to_string(&ScriptFile)
			.map_err(|Cause| Cause.to_string())
			.and_then(|Source| ParseScriptMessages(&Source));

		match ScriptResult {
			Err(Cause) => {
				Report.Check(
					&format!("{Label}: nls.messages.js runs"),

					false,

					&Cause,
				);

				Report.Check(
					&format!(
						"{Label}: nls.messages.js defines _VSCODE_NLS_MESSAGES"
					),

					false,

					"",
				);
			},

			Ok(None) => {
				Report.Check(
					&format!("{Label}: nls.messages.js runs"),

					true,

					"",
				);

				Report.Check(
					&format!(
						"{Label}: nls.messages.js defines _VSCODE_NLS_MESSAGES"
					),

					false,

					"",
				);
			},

			Ok(Some(ScriptMessages)) => {
				Report.Check(
					&format!("{Label}: nls.messages.js runs"),

					true,

					"",
				);

				Report.Check(
					&format!(
						"{Label}: nls.messages.js defines _VSCODE_NLS_MESSAGES"
					),

					true,

					"",
				);

				let Equal = ScriptMessages.len() == Messages.len()

					&& ScriptMessages.iter().zip(Messages.iter()).all(
						|(Left, Right)| Right.as_str() == Some(Left.as_str()),
					);

				Report.Check(
					&format!(
						"{Label}: nls.messages.js equals nls.messages.json"
					),

					Equal,

					&format!(
						"js={} json={}",

						ScriptMessages.len(),

						Messages.len()
					),
				);
			},
		}
	} else {
		Report.Check(&format!("{Label}: nls.messages.js exists"), false, "");
	}

	if !KeysFile.exists() || !MetadataFile.exists() {
		Report.Check(
			&format!("{Label}: nls.keys.json exists"),

			KeysFile.exists(),

			"",
		);

		Report.Check(
			&format!("{Label}: nls.metadata.json exists"),

			MetadataFile.exists(),

			"",
		);

		return;
	}

	let Rows = match ReadJSONFile(&KeysFile) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report.Error(&format!("{Label}: nls.keys.json readable"), &Cause);

			return;
		},
	};

	let Metadata = match ReadJSONFile(&MetadataFile) {
		Ok(Value) => Value,

		Err(Cause) => {
			Report
				.Error(&format!("{Label}: nls.metadata.json readable"), &Cause);

			return;
		},
	};

	Report.Check(
		&format!("{Label}: nls.keys.json is an array"),

		Rows.is_array(),

		"",
	);

	let MetadataValid = Metadata.is_object()

		&& Metadata.get("keys").map(|Each| Each.is_object()).unwrap_or(false)

		&& Metadata
			.get("messages")
			.map(|Each| Each.is_object())
			.unwrap_or(false);

	Report.Check(
		&format!("{Label}: nls.metadata.json has keys and messages objects"),

		MetadataValid,

		"",
	);

	let MetadataKeys = Metadata.get("keys").and_then(|Each| Each.as_object());

	let MetadataMessages =
		Metadata.get("messages").and_then(|Each| Each.as_object());

	let mut SeenModules:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	let mut KeysCount = 0usize;

	let mut DuplicateKeys = 0usize;

	let mut FlatIndex = 0usize;

	let mut FirstMismatch:Option<usize> = None;

	let mut MissingModules = 0usize;

	let mut KeyOrderMismatches = 0usize;

	let mut MessageCountMismatches = 0usize;

	let RowItems = Rows.as_array().map(|Each| Each.as_slice()).unwrap_or(&[]);

	for Row in RowItems {
		let ModuleIDValue =
			Row.get(0).cloned().unwrap_or(serde_json::Value::Null);

		let Keys = Row.get(1).and_then(|Each| Each.as_array());

		let ValidRow = ModuleIDValue
			.as_str()
			.map(|Each| !Each.is_empty())
			.unwrap_or(false)

			&& Keys.is_some();

		Report.Check(
			&format!("{Label}: keys row is [moduleId, keys[]]"),

			ValidRow,

			&JsDisplay(&ModuleIDValue),
		);

		if !ValidRow {
			continue;
		}

		let ModuleID = ModuleIDValue.as_str().unwrap_or("").to_string();

		Report.Check(
			&format!(
				"{Label}: module {ModuleID} appears once in nls.keys.json"
			),

			!SeenModules.contains(&ModuleID),

			"",
		);

		SeenModules.insert(ModuleID.clone());

		let KeysText = Keys
			.map(|Each| Each.as_slice())
			.unwrap_or(&[])
			.iter()
			.map(KeyText)
			.collect::<Vec<_>>();

		let AllKeysValid = KeysText.iter().all(|Each| {
			Each.as_deref().map(|Text| !Text.is_empty()).unwrap_or(false)
		});

		Report.Check(
			&format!(
				"{Label}: module {ModuleID} has only non-empty string keys"
			),

			AllKeysValid,

			"",
		);

		let Unique =
			KeysText.iter().cloned().collect::<std::collections::BTreeSet<_>>();

		DuplicateKeys += KeysText.len().saturating_sub(Unique.len());

		KeysCount += KeysText.len();

		let MetaKeys = MetadataKeys
			.and_then(|Each| Each.get(&ModuleID))
			.and_then(|Each| Each.as_array());

		let MetaMessages = MetadataMessages
			.and_then(|Each| Each.get(&ModuleID))
			.and_then(|Each| Each.as_array());

		let HasMetaKeys = MetaKeys.is_some();

		let HasMetaMessages = MetaMessages.is_some();

		let (Some(MetaKeys), Some(MetaMessages)) = (MetaKeys, MetaMessages)

		else {
			MissingModules += 1;

			Report.Check(
				&format!("{Label}: metadata has module {ModuleID}"),

				false,

				&format!("keys={} messages={}", HasMetaKeys, HasMetaMessages),
			);

			continue;
		};

		let MetaKeysText = MetaKeys.iter().map(KeyText).collect::<Vec<_>>();

		let SameKeys = MetaKeysText.len() == KeysText.len()

			&& MetaKeysText
				.iter()
				.zip(KeysText.iter())
				.all(|(Left, Right)| Left == Right);

		if !SameKeys {
			KeyOrderMismatches += 1;

			Report.Check(
				&format!(
					"{Label}: metadata keys match nls.keys.json for {ModuleID}"
				),

				false,

				&format!(
					"keys={} metadata={}",

					KeysText.len(),

					MetaKeysText.len()
				),
			);
		}

		let SameCount = MetaMessages.len() == KeysText.len();

		if !SameCount {
			MessageCountMismatches += 1;

			Report.Check(
				&format!("{Label}: one default message per key for {ModuleID}"),

				false,

				&format!(
					"keys={} messages={}",

					KeysText.len(),

					MetaMessages.len()
				),
			);
		}

		for Index in 0..MetaMessages.len() {
			if FlatIndex >= Messages.len() {
				Report.Check(
					&format!(
						"{Label}: metadata message {ModuleID}[{Index}] has a slot in nls.messages.json"
					),

					false,

					&format!("flat index {FlatIndex} beyond {}", Messages.len()),
				);
			} else if FirstMismatch.is_none()

				&& MetaMessages[Index] != Messages[FlatIndex]
			{
				FirstMismatch = Some(FlatIndex);

				let KeyLabel = KeysText
					.get(Index)
					.cloned()
					.flatten()
					.unwrap_or_else(|| "undefined".to_string());

				Report.Check(
					&format!(
						"{Label}: nls.messages.json matches metadata at flat index {FlatIndex}"
					),

					false,

					&format!(
						"module={ModuleID} key={KeyLabel} metadata={} flat={}",

						serde_json::to_string(&MetaMessages[Index])
							.unwrap_or_default(),

						serde_json::to_string(&Messages[FlatIndex])
							.unwrap_or_default()
					),
				);
			}

			FlatIndex += 1;
		}
	}

	let ExtraMetadataModules = MetadataKeys
		.map(|Each| {
			Each.keys()
				.filter(|ModuleID| !SeenModules.contains(*ModuleID))
				.cloned()
				.collect::<Vec<_>>()
		})
		.unwrap_or_default();

	let ExtraMessageModules = MetadataMessages
		.map(|Each| {
			Each.keys()
				.filter(|ModuleID| !SeenModules.contains(*ModuleID))
				.cloned()
				.collect::<Vec<_>>()
		})
		.unwrap_or_default();

	Report.Check(
		&format!("{Label}: no metadata module is missing from nls.keys.json"),

		ExtraMetadataModules.is_empty(),

		&ExtraMetadataModules
			.iter()
			.take(5)
			.cloned()
			.collect::<Vec<_>>()
			.join(", "),
	);

	Report.Check(
		&format!("{Label}: no message module is missing from nls.keys.json"),

		ExtraMessageModules.is_empty(),

		&ExtraMessageModules
			.iter()
			.take(5)
			.cloned()
			.collect::<Vec<_>>()
			.join(", "),
	);

	if FirstMismatch.is_none() {
		Report.Check(
			&format!(
				"{Label}: nls.messages.json is exactly the concatenated metadata messages"
			),

			FlatIndex == Messages.len(),

			&format!("flat={} metadata={FlatIndex}", Messages.len()),
		);
	}

	// Flat index -> [moduleId, key], in the same order as the message array.
	let mut Slots:Vec<(String, Option<String>)> = Vec::new();

	for Row in RowItems {
		let ModuleID = Row
			.get(0)
			.map(JsDisplay)
			.unwrap_or_else(|| "undefined".to_string());

		let KeysText = Row
			.get(1)
			.and_then(|Each| Each.as_array())
			.map(|Each| Each.iter().map(KeyText).collect::<Vec<_>>())
			.unwrap_or_default();

		for Key in KeysText {
			Slots.push((ModuleID.clone(), Key));
		}
	}

	if let Some(LocaleFile) = Locale {
		let LocaleLabel = RelativePosix(Root, LocaleFile);

		match ReadJSONFile(LocaleFile) {
			Err(Cause) => {
				Report.Error(
					&format!("{Label}: locale {LocaleLabel} readable"),

					&Cause,
				);
			},

			Ok(TranslatedValue) => {
				let Translated = TranslatedValue.as_array();

				Report.Check(
					&format!("{Label}: locale {LocaleLabel} is an array"),

					Translated.is_some(),

					"",
				);

				if let Some(Translated) = Translated {
					let mut Missing = Vec::new();

					for Index in 0..Messages.len() {
						let Value = Translated.get(Index);

						let Present = Value
							.and_then(|Each| Each.as_str())
							.map(|Each| !Each.is_empty())
							.unwrap_or(false);

						if !Present {
							let (ModuleID, Key) = match Slots.get(Index) {
								Some((ModuleID, Key)) => {
									(
										ModuleID.clone(),

										Key.clone().unwrap_or_else(|| {
											"undefined".to_string()
										}),
									)
								},

								None => ("?".to_string(), "?".to_string()),
							};

							Missing.push(format!("{Index} {ModuleID}#{Key}"));
						}
					}

					let Unused =
						Translated.len().saturating_sub(Messages.len());

					Report.Check(
						&format!(
							"{Label}: locale {LocaleLabel} has no missing translations"
						),

						Missing.is_empty(),

						&format!(
							"{} missing: {}",

							Missing.len(),

							Missing
								.iter()
								.take(8)
								.cloned()
								.collect::<Vec<_>>()
								.join("; ")
						),
					);

					Report.Check(
						&format!(
							"{Label}: locale {LocaleLabel} has no unused translations"
						),

						Unused == 0,

						&format!(
							"{Unused} extra entries beyond {}",

							Messages.len()
						),
					);
				}
			},
		}
	}

	Report.Info(
		&format!(
			"validated\t{Label}\t{} message(s), {} module(s), {KeysCount} key(s), {DuplicateKeys} repeated key(s)",

			Messages.len(),

			SeenModules.len()
		),

		"",
	);

	if MissingModules > 0
		|| KeyOrderMismatches > 0
		|| MessageCountMismatches > 0
	{
		Report.Info(
			&format!(
				"\tmodules missing from metadata={MissingModules}, key order mismatches={KeyOrderMismatches}, message count mismatches={MessageCountMismatches}"
			),

			"",
		);
	}
}

/// Parse `nls.messages.js` without executing it: the top-level
/// `globalThis._VSCODE_NLS_MESSAGES = [...]` assignment must hold an array of
/// string literals.
///
/// # Errors
///
/// Returns the OXC diagnostic projection when the script does not parse, or a
/// message when the assignment carries a non-string entry.
pub fn ParseScriptMessages(Source:&str) -> Result<Option<Vec<String>>, String> {

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Returned = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Source,

		"nls.messages.js",
	);

	let Diagnostics = Syntactic::TypeScript::Parse::Report::Fn(&Returned);

	if !Diagnostics.is_empty() {
		return Err(Diagnostics
			.iter()
			.map(|Each| {
				format!("{}:{}: {}", Each.Start, Each.End, Each.Message)
			})
			.collect::<Vec<_>>()
			.join("; "));
	}

	use Syntactic::TypeScript::Oxc::Ast::ast::{
		ArrayExpressionElement,
		AssignmentTarget,
		Expression,
		Statement,
	};

	for Node in &Returned.program.body {
		let Statement::ExpressionStatement(ExpressionStatement) = Node else {
			continue;
		};

		let Expression::AssignmentExpression(Assign) =
			&ExpressionStatement.expression
		else {
			continue;
		};

		let AssignmentTarget::StaticMemberExpression(Member) = &Assign.left
		else {
			continue;
		};

		let IsGlobal = matches!(
			&Member.object,

			Expression::Identifier(Identifier)
				if Identifier.name.as_str() == "globalThis"
		);

		if !IsGlobal || Member.property.name.as_str() != "_VSCODE_NLS_MESSAGES"
		{
			continue;
		}

		let Expression::ArrayExpression(Array) = &Assign.right else {
			return Ok(None);
		};

		let mut Messages = Vec::new();

		for Element in &Array.elements {
			let ArrayExpressionElement::StringLiteral(Literal) = Element else {
				return Err(
					"nls.messages.js _VSCODE_NLS_MESSAGES contains a non-string entry"
						.to_string(),
				);
			};

			let Some(Text) = Literal.value.as_str() else {
				return Err(
					"nls.messages.js contains a string literal that is not valid UTF-8"
						.to_string(),
				);
			};

			Messages.push(Text.to_string());
		}

		return Ok(Some(Messages));
	}

	Ok(None)
}

/// The key text of a `nls.keys.json` / `nls.metadata.json` key entry.
fn KeyText(Value:&serde_json::Value) -> Option<String> {

	match Value {
		serde_json::Value::String(Text) => Some(Text.clone()),

		serde_json::Value::Object(Object) => {
			Object.get("key").and_then(|Each| Each.as_str()).map(String::from)
		},

		_ => None,
	}
}

/// JavaScript `typeof` for the JSON values used in diagnostics.
fn JsTypeof(Value:&serde_json::Value) -> &'static str {

	match Value {
		serde_json::Value::Null => "object",

		serde_json::Value::Bool(_) => "boolean",

		serde_json::Value::Number(_) => "number",

		serde_json::Value::String(_) => "string",

		serde_json::Value::Array(_) | serde_json::Value::Object(_) => "object",
	}
}

/// JavaScript `String(value)` rendering for diagnostics.
fn JsDisplay(Value:&serde_json::Value) -> String {

	match Value {
		serde_json::Value::String(Text) => Text.clone(),

		serde_json::Value::Null => "null".to_string(),

		serde_json::Value::Bool(Flag) => Flag.to_string(),

		serde_json::Value::Number(Number) => Number.to_string(),

		Other => Other.to_string(),
	}
}

/// Read and parse one JSON file.
fn ReadJSONFile(Path:&Path) -> Result<serde_json::Value, String> {

	let Text = std::fs::read_to_string(Path)
		.map_err(|Cause| format!("{}: {Cause}", Path.display()))?;

	serde_json::from_str(&Text)
		.map_err(|Cause| format!("{}: invalid JSON ({Cause})", Path.display()))
}

/// Render a repo-relative posix path for diagnostics.
fn RelativePosix(Root:&Path, Path:&Path) -> String {

	Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy().replace('\\', "/")
}

/// Validate explicit or discovered output directories and return the shared
/// report. Reusable by the shared Deriver/gates without the CLI exit path.
pub fn ValidateDirectories(
	Root:&Path,

	Locale:Option<&Path>,

	Directories:&[PathBuf],
) -> crate::Validate::Report::Report {

	ValidateTargets(Root, Locale, Directories).0
}

/// Run the `NLS` operation; returns the process exit code.
pub fn Run(
	Root:&Path,

	Locale:Option<PathBuf>,

	Directories:Vec<PathBuf>,
) -> i32 {

	let (mut Report, Targets) =
		ValidateTargets(Root, Locale.as_deref(), &Directories);

	if Directories.is_empty() {
		Check_Projection(Root, &mut Report);
	}

	if Targets == 0 {
		eprintln!(
			"ValidateNLS: no compiled NLS output directory found; build a bundle first or pass <out-dir>"
		);

		return 1;
	}

	for Result in &Report.Results {
		if Result.Level == crate::Validate::Report::Level::Info {
			println!("{}", Result.Check);
		}
	}

	let Passed = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == crate::Validate::Report::Level::Pass)
		.count();

	let FailedResults = Report
		.Results
		.iter()
		.filter(|Each| Each.Level == crate::Validate::Report::Level::Error)
		.collect::<Vec<_>>();

	println!("\n{Passed} check(s) passed, {} failed", FailedResults.len());

	for Result in &FailedResults {
		if Result.Detail.is_empty() {
			println!("FAIL\t{}", Result.Check);
		} else {
			println!("FAIL\t{} :: {}", Result.Check, Result.Detail);
		}
	}

	match FailedResults.is_empty() {
		true => 0,

		false => 1,
	}
}

#[cfg(test)]
#[path = "NLS/Tests.rs"]
mod Tests;
