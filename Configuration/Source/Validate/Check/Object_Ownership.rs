//! # Validate::Check::Object_Ownership: per-object ownership contract, runtime registries and command-id uniqueness
//!
//! ## Contract
//!
//! - Validates the authored per-object ownership family table
//!   (`Common::ObjectOwnership::Table::Rows`) through
//!   `Common::ObjectOwnership::Validate::Table`.
//! - Verifies every runtime registry path and symbol named by the table exists
//!   under the repository root through
//!   `CodegenObjectOwnership::ObjectOwnership::Verify_Runtime_Registries`.
//! - Verifies both generated projections
//!   (`Element/Common/Configuration/Source/Generated/ObjectOwnership.rs` and
//!   `Element/Common/TypeScript/Generated/ObjectOwnership.ts`) equal
//!   `Common::ObjectOwnership::Render::{Rust, TypeScript}`; the exact-fresh
//!   path accepts the derived SourceInventory `FileRow` digest/byte-length
//!   facts, and missing or stale files fall back to the canonical file read so
//!   the `Error` still names the regeneration command.
//! - Command-id uniqueness gate: the generated command catalogue
//!   `Element/Mountain/Configuration/Generated/Rest/Commands.rs` must carry
//!   unique `(ID, Side)` pairs (the emitter deduplicates by that pair, so one
//!   ID may appear for `both` and `browser`), its `COUNT` must equal the row
//!   count, and the generated command dispatch rows in
//!   `Element/Mountain/Configuration/Generated/ContributionRegistry.rs` must
//!   carry unique `ID` values decoded from its shared `STRINGS` pool plus the
//!   typed `COMMAND_DISPATCH`/`COMMAND_SOURCE`/`COMMAND_OWNER`/`COMMAND_REPLY`
//!   columns, the merged `COMMAND_SIDE`, and a non-empty `COMMAND_HANDLER_KEY`
//!   for `Native`/`Relay` rows and `COMMAND_REASON` for `Disabled`/`Discard`
//!   rows with a consistent reply shape.
//! - `MUST` report every fault; it is registered in `Validate/Check.rs` and
//!   `Registry::Validators::Fn` and covered by the validator count pin in
//!   `Test/Derivation/Registration.rs`.
//!
//! ## Limits
//!
//! - Static file reads only; it does not start Mountain, run the generator or
//!   inspect a live DOM. DOM handle orphan/duplicate detection at runtime is
//!   `Hosted::Object::Registry::Registry::Audit_Dom` and the generated
//!   TypeScript `AuditObjectOwnershipDomHandles`.
//! - The command catalogue and dispatch gates read the generated files as text;
//!   they do not read `Target/Knowledge.redb`.

/// Runs the per-object ownership validation checks.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("object-ownership");

	let Rows = Common::ObjectOwnership::Table::Rows;

	match Common::ObjectOwnership::Validate::Table(Rows) {
		Ok(()) => {
			Out.Pass(
				"contract-table",
				&format!(
					"{} per-object ownership family rows validate",
					Rows.len()
				),
			)
		},

		Err(Cause) => Out.Error("contract-table", &Cause),
	}

	match ::CodegenObjectOwnership::ObjectOwnership::Verify_Runtime_Registries(
		&Root, Rows,
	) {
		Ok(()) => {
			Out.Pass(
				"runtime-registries",
				"every runtime registry path and symbol named by the contract exists",
			)
		},

		Err(Cause) => Out.Error("runtime-registries", &format!("{Cause:?}")),
	}

	let Generated: &[(&str, String)] = &[
		(
			"Element/Common/Configuration/Source/Generated/ObjectOwnership.rs",
			Common::ObjectOwnership::Render::Rust(),
		),
		(
			"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
			Common::ObjectOwnership::Render::TypeScript(),
		),
	];

	let Snapshot = crate::Derivation::SourceInventory::Query::Snapshot(&Root).ok();

	for (Path, Expected) in Generated {
		let Fresh_From_Facts = match Snapshot.as_ref() {
			Some(Snapshot) => {
				crate::Derivation::SourceInventory::Query::File_Matches_Text(
					Snapshot,
					Path,
					Expected.as_str(),
				) == Some(true)
			},

			None => false,
		};

		let Committed = if Fresh_From_Facts {
			Ok(std::sync::Arc::<str>::from(Expected.as_str()))
		} else {
			Hosted::Scan::File::Text(&Root.join(Path))
		};

		match Committed {
			Ok(Actual) if Actual.as_ref() == Expected.as_str() => Out.Pass(
				"generated-fresh",

				&format!("{Path} matches the authored contract"),
			),

			Ok(_) => Out.Error(
				"generated-fresh",

				&format!(
					"{Path} is stale; run `cargo run -q -p Maintain -- Codegen ObjectOwnership`"
				),
			),

			Err(Error) => Out.Error(
				"generated-fresh",

				&format!("{Path}: {Error}"),
			),
		}
	}

	Command_Catalogue(&Root, &mut Out);

	Dispatch_Rows(&Root, &mut Out);

	Out
}

/// Checks the generated full command catalogue for unique `(ID, Side)` pairs.
fn Command_Catalogue(Root: &std::path::Path, Out: &mut Report::Report) {
	let Path = "Element/Mountain/Configuration/Generated/Rest/Commands.rs";

	let Text = match Hosted::Scan::File::Text(&Root.join(Path)) {
		Ok(Text) => Text,

		Err(Error) => {
			Out.Error("command-catalogue", &format!("{Path}: {Error}"));

			return;
		},
	};

	let Strings = Quoted_Strings(&All_Body(&Text).unwrap_or_default());

	if Strings.len() % 2 != 0 {
		Out.Error(
			"command-catalogue",
			&format!(
				"{Path}: command row strings do not pair into (ID, Side) rows"
			),
		);

		return;
	}

	let mut Pairs: BBTreeSet<(String, String)> = BBTreeSet::new();

	let mut Duplicates: Vec<String> = Vec::new();

	for Pair in Strings.chunks(2) {
		let Key = (Pair[0].clone(), Pair[1].clone());

		if !Pairs.insert(Key.clone()) {
			Duplicates.push(format!("{}/{}", Key.0, Key.1));
		}
	}

	if Duplicates.is_empty() {
		Out.Pass(
			"command-catalogue",
			&format!(
				"{Path}: {} command rows have unique (ID, Side) pairs",
				Strings.len() / 2
			),
		);
	} else {
		Out.Error(
			"command-catalogue",
			&format!(
				"{Path}: duplicate command rows: {}",
				Duplicates.join(", ")
			),
		);
	}

	if let Some(Count) = Constant_Usize(&Text, "pub const COUNT: usize = ") {
		if Count != Strings.len() / 2 {
			Out.Error(
				"command-catalogue",
				&format!(
					"{Path}: COUNT is {Count} but ALL carries {} rows",
					Strings.len() / 2
				),
			);
		}
	}
}

/// Read the body between a declaration marker and the following `];`.
fn Block<'a>(Text: &'a str, Marker: &str) -> Option<&'a str> {
	let Start = Text.find(Marker)?;

	let Rest = &Text[Start + Marker.len()..];

	let End = Rest.find("];")?;

	Some(&Rest[..End])
}

/// Decode one Rust string-literal line from a generated pool.
fn String_Literal(Line: &str) -> Option<String> {
	let Trimmed = Line.trim().trim_end_matches(',');

	let Inner = Trimmed.strip_prefix('"')?.strip_suffix('"')?;

	let mut Out = String::with_capacity(Inner.len());

	let mut Characters = Inner.chars();

	while let Some(Character) = Characters.next() {
		if Character != '\\' {
			Out.push(Character);

			continue;
		}

		match Characters.next()? {
			'\\' => Out.push('\\'),

			'"' => Out.push('"'),

			'n' => Out.push('\n'),

			'r' => Out.push('\r'),

			't' => Out.push('\t'),

			Other => Out.push(Other),
		}
	}

	Some(Out)
}

/// Checks the generated command dispatch rows for unique ids, complete typed
/// dispatch columns and handler/reply/disabled consistency (the generated
/// `ContributionCommand*` columns from the Rest contribution projection).
fn Dispatch_Rows(Root: &std::path::Path, Out: &mut Report::Report) {
	let Path =
		Rest::Fact::Upstream::Contribution::Projection::Constant::Rust_Artifact_Path::Const;

	let Text = match Hosted::Scan::File::Text(&Root.join(Path)) {
		Ok(Text) => Text,

		Err(Error) => {
			Out.Error("command-dispatch", &format!("{Path}: {Error}"));

			return;
		},
	};

	let Pool = match Block(&Text, "const STRINGS:&[&'static str] = &[") {
		Some(Body) => {
			Body.lines().filter_map(String_Literal).collect::<Vec<String>>()
		},

		None => {
			Out.Error(
				"command-dispatch",
				&format!("{Path}: missing shared STRINGS pool"),
			);

			return;
		},
	};

	let ID_Indices = match Column_U16(&Text, "const COMMAND_ID:&[u16] = &[") {
		Some(Values) => Values,

		None => {
			Out.Error(
				"command-dispatch",
				&format!("{Path}: missing COMMAND_ID column"),
			);

			return;
		},
	};

	let Side_Indices = match Column_U16(&Text, "const COMMAND_SIDE:&[u16] = &[")
	{
		Some(Values) => Values,

		None => {
			Out.Error(
				"command-dispatch",
				&format!("{Path}: missing COMMAND_SIDE column"),
			);

			return;
		},
	};

	let Handler_Indices =
		match Column_U16(&Text, "const COMMAND_HANDLER_KEY:&[u16] = &[") {
			Some(Values) => Values,

			None => {
				Out.Error(
					"command-dispatch",
					&format!("{Path}: missing COMMAND_HANDLER_KEY column"),
				);

				return;
			},
		};

	let Reason_Indices =
		match Column_U16(&Text, "const COMMAND_REASON:&[u16] = &[") {
			Some(Values) => Values,

			None => {
				Out.Error(
					"command-dispatch",
					&format!("{Path}: missing COMMAND_REASON column"),
				);

				return;
			},
		};

	let Dispatch_Column = match Token_Column(
		&Text,
		"const COMMAND_DISPATCH:&[ContributionCommandDispatch] = &[",
		"ContributionCommandDispatch::",
	) {
		Some(Values) => Values,

		None => {
			Out.Error(
				"command-dispatch",
				&format!("{Path}: missing COMMAND_DISPATCH column"),
			);

			return;
		},
	};

	let Source_Column = match Token_Column(
		&Text,
		"const COMMAND_SOURCE:&[ContributionCommandSource] = &[",
		"ContributionCommandSource::",
	) {
		Some(Values) => Values,

		None => {
			Out.Error(
				"command-dispatch",
				&format!("{Path}: missing COMMAND_SOURCE column"),
			);

			return;
		},
	};

	let Owner_Column = match Token_Column(
		&Text,
		"const COMMAND_OWNER:&[ContributionCommandOwner] = &[",
		"ContributionCommandOwner::",
	) {
		Some(Values) => Values,

		None => {
			Out.Error(
				"command-dispatch",
				&format!("{Path}: missing COMMAND_OWNER column"),
			);

			return;
		},
	};

	let Reply_Column = match Token_Column(
		&Text,
		"const COMMAND_REPLY:&[ContributionCommandReply] = &[",
		"ContributionCommandReply::",
	) {
		Some(Values) => Values,

		None => {
			Out.Error(
				"command-dispatch",
				&format!("{Path}: missing COMMAND_REPLY column"),
			);

			return;
		},
	};

	let Count = ID_Indices.len();

	for (Name, Len) in [
		("COMMAND_SIDE", Side_Indices.len()),
		("COMMAND_HANDLER_KEY", Handler_Indices.len()),
		("COMMAND_REASON", Reason_Indices.len()),
		("COMMAND_DISPATCH", Dispatch_Column.len()),
		("COMMAND_SOURCE", Source_Column.len()),
		("COMMAND_OWNER", Owner_Column.len()),
		("COMMAND_REPLY", Reply_Column.len()),
	] {
		if Len != Count {
			Out.Error(
				"command-dispatch",
				&format!(
					"{Path}: {Name} has {Len} entries but COMMAND_ID has {Count}"
				),
			);

			return;
		}
	}

	const Sources: &[&str] =
		&["Route", "Extension", "ExtHostAPI", "Workbench", "Reference"];

	const Owners: &[&str] =
		&["StockRenderer", "Mountain", "ExtHost", "Disabled"];

	const Dispatches: &[&str] = &[
		"Native",
		"Relay",
		"ForwardRenderer",
		"AwaitedRenderer",
		"ExtHostProxy",
		"Disabled",
		"Discard",
	];

	const Replies: &[&str] = &["Reply", "None"];

	const Sides: &[&str] = &["browser", "node", "both", "unknown"];

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	let mut Problems: Vec<String> = Vec::new();

	for Index in 0..Count {
		let ID = match Pool.get(ID_Indices[Index]) {
			Some(ID) => ID.clone(),

			None => {
				Problems.push(format!(
					"COMMAND_ID index {} is outside the STRINGS pool",
					ID_Indices[Index]
				));

				continue;
			},
		};

		if ID.is_empty() {
			Problems.push(String::from("empty command ID"));

			continue;
		}

		if !Seen.insert(ID.clone()) {
			Problems.push(format!("duplicate command dispatch ID {ID}"));
		}

		let Dispatch = Dispatch_Column[Index].as_str();

		let Source = Source_Column[Index].as_str();

		let Owner = Owner_Column[Index].as_str();

		let Reply = Reply_Column[Index].as_str();

		if !Dispatches.contains(&Dispatch) {
			Problems.push(format!("{ID}: unknown dispatch `{Dispatch}`"));
		}

		if !Sources.contains(&Source) {
			Problems.push(format!("{ID}: unknown source `{Source}`"));
		}

		if !Owners.contains(&Owner) {
			Problems.push(format!("{ID}: unknown owner `{Owner}`"));
		}

		if !Replies.contains(&Reply) {
			Problems.push(format!("{ID}: unknown reply `{Reply}`"));
		}

		let Side = Pool
			.get(Side_Indices[Index])
			.map(|Text| Text.as_str())
			.unwrap_or("");

		if !Sides.contains(&Side) {
			Problems.push(format!("{ID}: unknown merged side `{Side}`"));
		}

		let Handler = Pool
			.get(Handler_Indices[Index])
			.map(|Text| Text.as_str())
			.unwrap_or("");

		let Reason = Pool
			.get(Reason_Indices[Index])
			.map(|Text| Text.as_str())
			.unwrap_or("");

		let Reply_Expected = matches!(
			Dispatch,
			"Native" | "Relay" | "AwaitedRenderer" | "ExtHostProxy"
		);

		if (Reply == "Reply") != Reply_Expected {
			Problems.push(format!(
				"{ID}: dispatch `{Dispatch}` with reply `{Reply}`"
			));
		}

		if matches!(Dispatch, "Native" | "Relay") && Handler.is_empty() {
			Problems.push(format!("{ID}: {Dispatch} row has no handler key"));
		}

		if matches!(Dispatch, "Disabled" | "Discard") && Reason.is_empty() {
			Problems.push(format!("{ID}: {Dispatch} row has no typed reason"));
		}

		if Dispatch == "Disabled" && Owner != "Disabled" {
			Problems.push(format!("{ID}: disabled row owner `{Owner}`"));
		}
	}

	if Problems.is_empty() {
		Out.Pass(
			"command-dispatch",
			&format!(
				"{Path}: {Count} command dispatch rows have unique IDs, typed \
				 dispatch values and bound handler keys"
			),
		);
	} else {
		Out.Error(
			"command-dispatch",
			&format!("{Path}: {}", Problems.join("; ")),
		);
	}
}

/// Reads one generated packed numeric column as indices.
fn Column_U16(Text: &str, Marker: &str) -> Option<Vec<usize>> {
	let Body = Block(Text, Marker)?;

	Some(
		Body.split(',')
			.filter_map(|Each| Each.trim().parse::<usize>().ok())
			.collect(),
	)
}

/// Reads one generated typed enum-token column, stripping the enum prefix.
fn Token_Column(Text: &str, Marker: &str, Prefix: &str) -> Option<Vec<String>> {
	let Body = Block(Text, Marker)?;

	Some(
		Body.split(',')
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.map(|Each| String::from(Each.strip_prefix(Prefix).unwrap_or(Each)))
			.collect(),
	)
}

/// Returns the text between `pub const ALL` and the following `];`.
fn All_Body(Text: &str) -> Option<String> {
	let Start = Text.find("pub const ALL")?;

	let After = &Text[Start..];

	let Body_Start = Start + After.find("= &[")? + "= &[".len();

	let Close = Text[Body_Start..].find("];")?;

	Some(Text[Body_Start..Body_Start + Close].to_string())
}

/// Collects double-quoted string literals in order, handling backslash escapes.
fn Quoted_Strings(Text: &str) -> Vec<String> {
	let mut Output = Vec::new();

	let mut Chars = Text.chars().peekable();

	while let Some(Character) = Chars.next() {
		if Character != '"' {
			continue;
		}

		let mut Value = String::new();

		while let Some(Inner) = Chars.next() {
			match Inner {
				'\\' => {
					if let Some(Escaped) = Chars.next() {
						Value.push(Escaped);
					}
				},

				'"' => break,

				Other => Value.push(Other),
			}
		}

		Output.push(Value);
	}

	Output
}

/// Reads a `pub const NAME: usize = <N>` constant.
fn Constant_Usize(Text: &str, Prefix: &str) -> Option<usize> {
	let Start = Text.find(Prefix)? + Prefix.len();

	let Digits: String = Text[Start..]
		.chars()
		.take_while(|Character| Character.is_ascii_digit())
		.collect();

	Digits.parse().ok()
}

use bbtree::unsync::BBTreeSet;
use ::ValidateModel::{Options, Report};
