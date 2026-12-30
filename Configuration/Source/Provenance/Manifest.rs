//! # Provenance::Manifest: build, read and render the computed provenance manifest
//!
//! ## Contract
//!
//! - `Build::Fn(Root) -> Manifest`: read the typed generation-ledger view
//!   (`Registry::Ledger::Fn()`) and compute every entry from the current bytes
//!   on disk; retired generator rows are skipped.
//! - `Build_From(Root, &Ledger) -> Manifest`: the same over an explicit ledger
//!   view. Every ledger entry hashes its own declared inputs, outputs and
//!   certificate independently, so the entries run concurrently on the shared
//!   Maintain rayon pool through `Runtime::Pool::Ordered::Each::Fn` (bounded by
//!   the memory-aware Maintain topology) and are collected in ledger order; the
//!   manifest bytes are identical to a sequential pass. One `Digest::Session`
//!   is shared by every entry, so a declared input, output, section, file,
//!   directory or glob repeated across rows is hashed once per build; file,
//!   directory and glob digests still delegate to `Hosted::Digest::Tree` (and
//!   its `Hosted::Scan` subtree reuse), so the recorded manifest bytes and
//!   digests are unchanged.
//! - `JSON::Fn(&Manifest) -> String`: deterministic pretty JSON with a trailing
//!   newline, field order owned by the model structs.
//! - `Rows(&Manifest) -> Vec<Row::Type>` projects the manifest header and every
//!   entry into typed `Derived::ProvenanceLedger` rows.
//! - `Read::Fn(Root) -> Manifest`: read and rebuild the manifest from the typed
//!   rows in `Target/Knowledge.redb`, naming the regeneration command when the
//!   rows are missing or malformed. `Read_With(Root, Snapshot)` does the same
//!   through a caller-owned derived read snapshot.
//! - `Write::Fn(Root, &Manifest) -> bool`: publish the typed rows through
//!   `Store::Derived::Publish::Fn` and answer whether they changed.
//! - `Publish::Fn(Root) -> usize`: build the manifest and publish its rows.
//!
//! ## Limits
//!
//! - Computes digests only; semantic re-derivation stays with each generator's
//!   own check and certificate.

use std::path::Path;

use bbtree::unsync::BBTreeSet;
use ::Generator::Provenance::Model::Manifest::Struct as Manifest;

fn Entry(
	Root:&Path,

	ID:&str,

	Producer:&str,

	Version:&str,

	Schema:&str,

	Certificate:&str,

	Regen:&str,

	Policy:&str,

	Inputs:&[String],

	Outputs:&[String],

	Session:&::Generator::Provenance::Digest::Session<'_>,
) -> ::Generator::Provenance::Model::Entry::Struct {
	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	let mut Recorded_Inputs:Vec<
		::Generator::Provenance::Model::Digest_Row::Struct,
	> = Vec::new();

	for Input in Inputs {
		if !Seen.insert(Input.as_str()) {
			continue;
		}

		Recorded_Inputs.push(Session.Input(Input));
	}

	let mut Recorded_Outputs:Vec<
		::Generator::Provenance::Model::Digest_Row::Struct,
	> = Vec::new();

	let mut Seen_Outputs:BBTreeSet<&str> = BBTreeSet::new();

	for Output in Outputs {
		if !Seen_Outputs.insert(Output.as_str()) {
			continue;
		}

		// The provenance manifest cannot digest itself: the
		// `Target/Knowledge.redb#DerivedProvenanceLedger` rows are the manifest
		// being built, so a recorded digest would be stale the moment the
		// manifest is published. The `Maintain.Provenance` row still declares
		// the output (and its `BuildOnly` policy); `Provenance::Check` accepts
		// the manifest as its own output and the Derivation catalog `Check`
		// owns its freshness.
		if Output.as_str()
			== ::Generator::Provenance::Contract::Manifest_Relative
		{
			continue;
		}

		Recorded_Outputs.push(Session.Output(Output));
	}

	// A canonical `Land.Certificate/1` certificate carries the Deriver identity
	// (machine, domain, base input key, final key); project it into the entry
	// so the manifest records the Deriver model without a second certificate
	// shape.
	let (mut Machine, mut Domain, mut Input, mut Key) =
		(String::new(), String::new(), String::new(), String::new());

	if !Certificate.is_empty() {
		if let Ok(Cert) = Hosted::Certificate::Read(Root, Certificate) {
			if Cert.Schema == Hosted::Certificate::Schema {
				Machine = Cert.Machine;

				Domain = Cert.Domain;

				Input = Cert.Input.0;

				Key = Cert.Key.0;
			}
		}
	}

	::Generator::Provenance::Model::Entry::Struct {
		ID:ID.to_string(),

		Producer:Producer.to_string(),

		Version:Version.to_string(),

		Schema:Schema.to_string(),

		Machine,

		Domain,

		Input,

		Key,

		Certificate:Certificate.to_string(),

		Regen:Regen.to_string(),

		Policy:Policy.to_string(),

		Inputs:Recorded_Inputs,

		Outputs:Recorded_Outputs,
	}
}

/// Compute the manifest from the ledger and the current bytes on disk.
pub fn Build(Root:&Path) -> Result<Manifest, String> {
	Build_From(Root, &crate::Registry::Ledger::Fn())
}

/// Compute the manifest from an explicit ledger view and the current bytes on
/// disk.
pub fn Build_From(
	Root:&Path,

	Ledger:&crate::Registry::Ledger::Struct,
) -> Result<Manifest, String> {
	let Snapshot = match Uses_Derived(Ledger) {
		true => ::Generator::Provenance::Digest::Open_Derived_Snapshot(Root),

		false => None,
	};

	// One digest session shared by every entry: repeated declared inputs,
	// outputs, directories, globs and derived sections are hashed once and the
	// session is `Sync` for the parallel entry executor below.
	let Session =
		::Generator::Provenance::Digest::Session::New(Root, Snapshot.as_ref());

	// Each entry's digests are independent file and read-only store reads, so
	// the entries hash concurrently; the ordered executor returns them in
	// ledger order, keeping the manifest field order and bytes deterministic.
	let Active:Vec<&_> = Ledger
		.Generators
		.iter()
		.filter(|Row| Row.Status != "Retired")
		.collect();

	let Generators:Vec<::Generator::Provenance::Model::Entry::Struct> =
		::Runtime::Pool::Ordered::Each::Fn(&Active, |Row| {
			Ok::<_, String>(Entry(
				Root,
				&Row.ID,
				&Row.Producer,
				&Row.Version,
				&Row.Schema,
				&Row.Certificate,
				&Row.Regen,
				&Row.Policy,
				&Row.Inputs,
				&Row.Outputs,
				&Session,
			))
		})?;

	let Artifacts:Vec<::Generator::Provenance::Model::Entry::Struct> =
		::Runtime::Pool::Ordered::Each::Fn(&Ledger.Artifacts, |Row| {
			Ok::<_, String>(Entry(
				Root,
				&Row.ID,
				&Row.Producer,
				&Row.Version,
				&Row.Schema,
				&Row.Certificate,
				&Row.Regen,
				&Row.Policy,
				&Row.Inputs,
				&Row.Outputs,
				&Session,
			))
		})?;

	Ok(Manifest {
		Schema:Contract::Manifest_Schema.to_string(),
		Digest:Contract::Digest_Algorithm.to_string(),
		Generator:Contract::Generator.to_string(),
		Machine:Hosted::Derivation::MachineVersion.to_string(),
		Ledger:Contract::Ledger_Relative.to_string(),
		Generators,
		Artifacts,
	})
}

fn Uses_Derived(Ledger:&crate::Registry::Ledger::Struct) -> bool {
	Ledger
		.Generators
		.iter()
		.map(|Row| (&Row.Inputs, &Row.Outputs))
		.chain(
			Ledger
				.Artifacts
				.iter()
				.map(|Artifact| (&Artifact.Inputs, &Artifact.Outputs)),
		)
		.any(|(Inputs, Outputs)| {
			Inputs.iter().chain(Outputs.iter()).any(|Path| {
				::Generator::Provenance::Digest::Derived_Section_Path(Path)
			})
		})
}

/// Render the manifest as deterministic pretty text for in-memory digests.
pub fn JSON(Manifest:&Manifest) -> Result<String, String> {
	let mut Text = serde_json::to_string_pretty(Manifest)
		.map_err(|Why| format!("provenance manifest: {Why}"))?;

	Text.push('\n');

	Ok(Text)
}

fn Column(
	Name:&str,

	Value:Store::Derived::Value::Enum,
) -> Store::Derived::Column::Type {
	Store::Derived::Column::Type { Name:Name.to_string(), Value }
}

fn Text_Column(Name:&str, Value:&str) -> Store::Derived::Column::Type {
	Column(Name, Store::Derived::Value::Enum::Text(Value.to_string()))
}

fn Unsigned_Column(Name:&str, Value:usize) -> Store::Derived::Column::Type {
	Column(Name, Store::Derived::Value::Enum::Unsigned(Value as u64))
}

fn Encode_Digest_Row(
	Row:&::Generator::Provenance::Model::Digest_Row::Struct,
) -> String {
	format!(
		"{}\t{}\t{}\t{}\t{}",
		Row.Path, Row.Kind, Row.SHA256, Row.Bytes, Row.Policy
	)
}

fn Decode_Digest_Row(
	Text:&str,
) -> Option<::Generator::Provenance::Model::Digest_Row::Struct> {
	let Parts:Vec<&str> = Text.split('\t').collect();

	if Parts.len() != 5 {
		return None;
	}

	Some(::Generator::Provenance::Model::Digest_Row::Struct {
		Path:Parts[0].to_string(),
		Kind:Parts[1].to_string(),
		SHA256:Parts[2].to_string(),
		Bytes:Parts[3].parse().ok()?,
		Policy:Parts[4].to_string(),
	})
}

fn Entry_Row(
	Section:&str,

	Order:usize,

	Entry:&::Generator::Provenance::Model::Entry::Struct,
) -> Store::Derived::Row::Type {
	Store::Derived::Row::Type {
		Kind:Store::Derived::Kind::Enum::ProvenanceLedger,

		Key:format!("{Section}/{}", Entry.ID),

		Values:vec![
			Text_Column("Kind", Section),
			Unsigned_Column("Order", Order),
			Text_Column("ID", &Entry.ID),
			Text_Column("Producer", &Entry.Producer),
			Text_Column("Version", &Entry.Version),
			Text_Column("Schema", &Entry.Schema),
			Text_Column("Machine", &Entry.Machine),
			Text_Column("Domain", &Entry.Domain),
			Text_Column("Input", &Entry.Input),
			Text_Column("Key", &Entry.Key),
			Text_Column("Certificate", &Entry.Certificate),
			Text_Column("Regen", &Entry.Regen),
			Text_Column("Policy", &Entry.Policy),
			Column(
				"Inputs",
				Store::Derived::Value::Enum::TextList(
					Entry.Inputs.iter().map(Encode_Digest_Row).collect(),
				),
			),
			Column(
				"Outputs",
				Store::Derived::Value::Enum::TextList(
					Entry.Outputs.iter().map(Encode_Digest_Row).collect(),
				),
			),
		],

		Provenance:String::from("Maintain.Provenance@Land.Provenance/1"),

		Source_Digest:String::new(),
	}
}

/// Build the typed `Derived::ProvenanceLedger` rows for one manifest.
pub fn Rows(Manifest:&Manifest) -> Vec<Store::Derived::Row::Type> {
	let mut Out:Vec<Store::Derived::Row::Type> =
		vec![Store::Derived::Row::Type {
			Kind:Store::Derived::Kind::Enum::ProvenanceLedger,

			Key:String::from("Manifest"),

			Values:vec![
				Text_Column("Kind", "Manifest"),
				Text_Column("Schema", &Manifest.Schema),
				Text_Column("Digest", &Manifest.Digest),
				Text_Column("Generator", &Manifest.Generator),
				Text_Column("Machine", &Manifest.Machine),
				Text_Column("Ledger", &Manifest.Ledger),
			],

			Provenance:String::from("Maintain.Provenance@Land.Provenance/1"),

			Source_Digest:String::new(),
		}];

	for (Order, Entry) in Manifest.Generators.iter().enumerate() {
		Out.push(Entry_Row("Generator", Order, Entry));
	}

	for (Order, Entry) in Manifest.Artifacts.iter().enumerate() {
		Out.push(Entry_Row("Artifact", Order, Entry));
	}

	Out
}

fn Column_Text(Row:&Store::Derived::Row::Type, Name:&str) -> String {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::Enum::Text(Text) => Some(Text.clone()),

				_ => None,
			}
		})
		.unwrap_or_default()
}

fn Column_Unsigned(Row:&Store::Derived::Row::Type, Name:&str) -> usize {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::Enum::Unsigned(Number) => {
					Some(*Number as usize)
				},

				_ => None,
			}
		})
		.unwrap_or_default()
}

fn Column_List(Row:&Store::Derived::Row::Type, Name:&str) -> Vec<String> {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.and_then(|Each| {
			match &Each.Value {
				Store::Derived::Value::Enum::TextList(Items) => {
					Some(Items.clone())
				},

				_ => None,
			}
		})
		.unwrap_or_default()
}

fn Entry_From_Row(
	Row:&Store::Derived::Row::Type,
) -> Option<::Generator::Provenance::Model::Entry::Struct> {
	let Decode = |Name:&str| -> Option<
		Vec<::Generator::Provenance::Model::Digest_Row::Struct>,
	> {
		Column_List(Row, Name)
			.iter()
			.map(|Each| Decode_Digest_Row(Each))
			.collect()
	};

	Some(::Generator::Provenance::Model::Entry::Struct {
		ID:Column_Text(Row, "ID"),
		Producer:Column_Text(Row, "Producer"),
		Version:Column_Text(Row, "Version"),
		Schema:Column_Text(Row, "Schema"),
		Machine:Column_Text(Row, "Machine"),
		Domain:Column_Text(Row, "Domain"),
		Input:Column_Text(Row, "Input"),
		Key:Column_Text(Row, "Key"),
		Certificate:Column_Text(Row, "Certificate"),
		Regen:Column_Text(Row, "Regen"),
		Policy:Column_Text(Row, "Policy"),
		Inputs:Decode("Inputs")?,
		Outputs:Decode("Outputs")?,
	})
}

/// Rebuild a manifest from its typed rows.
pub fn From_Rows(Rows:&[Store::Derived::Row::Type]) -> Option<Manifest> {
	let mut Header:Option<Store::Derived::Row::Type> = None;

	let mut Generators:Vec<(
		usize,
		::Generator::Provenance::Model::Entry::Struct,
	)> = Vec::new();

	let mut Artifacts:Vec<(
		usize,
		::Generator::Provenance::Model::Entry::Struct,
	)> = Vec::new();

	for Row in Rows {
		match Column_Text(Row, "Kind").as_str() {
			"Manifest" => Header = Some(Row.clone()),

			"Generator" => {
				Generators
					.push((Column_Unsigned(Row, "Order"), Entry_From_Row(Row)?))
			},

			"Artifact" => {
				Artifacts
					.push((Column_Unsigned(Row, "Order"), Entry_From_Row(Row)?))
			},

			_ => {},
		}
	}

	let Header = Header?;

	Generators.sort_by_key(|(Order, _)| *Order);

	Artifacts.sort_by_key(|(Order, _)| *Order);

	Some(Manifest {
		Schema:Column_Text(&Header, "Schema"),
		Digest:Column_Text(&Header, "Digest"),
		Generator:Column_Text(&Header, "Generator"),
		Machine:Column_Text(&Header, "Machine"),
		Ledger:Column_Text(&Header, "Ledger"),
		Generators:Generators.into_iter().map(|(_, Each)| Each).collect(),
		Artifacts:Artifacts.into_iter().map(|(_, Each)| Each).collect(),
	})
}

/// Read the typed manifest rows from `Target/Knowledge.redb`.
pub fn Read(Root:&Path) -> Result<Manifest, String> { Read_With(Root, None) }

/// Read the typed manifest rows from `Target/Knowledge.redb`, using a
/// caller-owned derived read snapshot when present.
pub fn Read_With(
	Root:&Path,

	Snapshot:Option<&Store::Derived::Read::Snapshot::Type>,
) -> Result<Manifest, String> {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Rows = match Snapshot {
		Some(Snapshot) => {
			Snapshot
				.Read(Store::Derived::Kind::Enum::ProvenanceLedger)
				.map_err(|Why| {
					format!(
						"provenance manifest {}: {Why}; regenerate with: {}",
						::Generator::Provenance::Contract::Manifest_Relative,
						::Generator::Provenance::Contract::Regen_Command
					)
				})?
		},

		None => {
			match Store_Path.is_file() {
				true => {
					Store::Derived::Read::Fn(
						&Store_Path,
						Store::Derived::Kind::Enum::ProvenanceLedger,
					)
					.map_err(|Why| {
						format!(
						"provenance manifest {}: {Why}; regenerate with: {}",

						::Generator::Provenance::Contract::Manifest_Relative,

						::Generator::Provenance::Contract::Regen_Command
					)
					})?
				},

				false => Vec::new(),
			}
		},
	};

	if Rows.is_empty() {
		return Err(format!(
			"provenance manifest {} is missing; regenerate with: {}",
			::Generator::Provenance::Contract::Manifest_Relative,
			::Generator::Provenance::Contract::Regen_Command
		));
	}

	From_Rows(&Rows).ok_or_else(|| {
		format!(
			"provenance manifest {}: malformed derived rows; regenerate with: {}",
			::Generator::Provenance::Contract::Manifest_Relative,
			::Generator::Provenance::Contract::Regen_Command
		)
	})
}

/// Publish the typed manifest rows to `Target/Knowledge.redb`; answer whether
/// they changed.
pub fn Write(Root:&Path, Manifest:&Manifest) -> Result<bool, String> {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let mut New = Rows(Manifest);

	// `Derived::Read` returns rows sorted by key; sort the fresh rows the same
	// way so the changed answer compares equal on an unchanged manifest.
	New.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	let Previous = match Store_Path.is_file() {
		true => {
			Store::Derived::Read::Fn(
				&Store_Path,
				Store::Derived::Kind::Enum::ProvenanceLedger,
			)
			.ok()
		},

		false => None,
	};

	let Changed = Previous.as_deref() != Some(New.as_slice());

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"create derived store directory {}: {Why}",
				Parent.display()
			)
		})?;
	}

	Store::Derived::Publish::Fn(&Store_Path, &New)?;

	Ok(Changed)
}

/// Build the fresh manifest and publish its typed rows.
pub fn Publish(Root:&Path) -> Result<usize, String> {
	let Manifest = Build(Root)?;

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).map_err(|Why| {
			format!(
				"create derived store directory {}: {Why}",
				Parent.display()
			)
		})?;
	}

	let Rows = Store::Derived::Publish::Fn(&Store_Path, &Rows(&Manifest))?;

	let _ = Hosted::Scan::Cache::Collect_After_Write(Root);

	Ok(Rows)
}

use ::Generator::Provenance::Contract;
