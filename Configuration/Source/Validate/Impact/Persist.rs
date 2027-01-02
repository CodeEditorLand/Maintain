//! # Validate::Impact::Persist: compact typed impact-graph rows in the shared stage cache
//!
//! ## Contract
//!
//! - `Encode(<Graph>) -> Vec<u8>` / `Decode(<Bytes>) -> Result<Graph, String>`:
//!   one canonical compact binary record of the typed graph rows: magic `LIG1`,
//!   schema tag, row count, then every row in `Row` order as `From_Kind`,
//!   length-prefixed `From`, `Relation`, `To_Kind`, length-prefixed `To`;
//!   decoding refuses a wrong magic, schema, count, kind/relation tag,
//!   truncated input, trailing bytes, duplicate or out-of-order rows.
//! - `Input_Digest()`: semantic digest over the metadata declarations the graph
//!   is derived from (`Registry` owners/generators/derivations/artifacts/
//!   validators/gates, `Gate::Checks`, `VerificationMatrix` rows and gate
//!   inputs, `Rest::Fact::Family` rows) through `Hosted::Digest::Rows`; never a
//!   binary size, modification time or package version.
//! - `Identity(<Input_Digest>)`: the `Hosted::Stage::Cache::Identity` for the
//!   `maintain-impact` namespace, `graph` slot and semantic generator
//!   `Maintain.Impact@Land.ImpactGraph/1`, with the configuration digest
//!   folding the schema and slot.
//! - `Persist(<Root>)`: builds the graph, encodes it, stores the bytes as the
//!   verified content-addressed object of the single `impact:Graph#Outcome`
//!   section row and records the marker through
//!   `Hosted::Stage::Cache::Record_With`; an existing verified hit is returned
//!   without a rewrite.
//! - `Load(<Root>)`: probes the shared stage cache; a verified hit decodes the
//!   persisted rows without rebuilding, a miss builds the graph, records it
//!   best effort and returns the fresh graph.
//! - `MUST NOT` add a second cache, store kind or JSON artifact; the shared
//!   `Hosted::Stage::Cache` owns storage, verification and collection.
//!
//! ## Limits
//!
//! - Cache failures are advisory: `Load` still returns the freshly built graph
//!   and `Persist` reports `Recorded: false`; a corrupt or missing object is a
//!   miss that rebuilds.
//! - The metadata digest walks the typed metadata tables on every call; the
//!   graph rows themselves are persisted and verified.

/// Schema tag of the persisted impact graph rows.
pub const Schema: &str = "Land.ImpactGraph/1";

/// Stage-cache namespace of the impact graph.
pub const Namespace: &str = "maintain-impact";

/// Stage-cache slot of the impact graph.
pub const Slot: &str = "graph";

/// Stage-cache virtual output row of the persisted graph rows.
pub const Output_At: &str = "impact:Graph#Outcome";

/// Semantic generator identity of the impact graph owner.
pub fn Generator() -> String { format!("Maintain.Impact@{Schema}") }

/// One persistence outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
	/// Semantic input digest of the metadata declarations.
	pub Input_Digest: String,

	/// SHA-256 of the canonical graph rows.
	pub Graph_Digest: String,

	/// Number of persisted edge rows.
	pub Rows: usize,

	/// Whether a verified cached object was already current.
	pub Hit: bool,

	/// Whether the marker and object were written on this call.
	pub Recorded: bool,
}

/// Canonical compact encoding of the graph rows.
pub fn Encode(Graph: &Graph::Graph) -> Vec<u8> {
	let mut Out: Vec<u8> = Vec::with_capacity(64 + Graph.Len() * 32);

	Out.extend_from_slice(b"LIG1");

	Put_Text(&mut Out, Schema);

	Put_Count(&mut Out, Graph.Rows().len());

	for Row in Graph.Rows() {
		Out.push(Row.From_Kind.Code());

		Put_Text(&mut Out, &Row.From);

		Out.push(Row.Relation.Code());

		Out.push(Row.To_Kind.Code());

		Put_Text(&mut Out, &Row.To);
	}

	Out
}

/// Decode one canonical compact graph record.
pub fn Decode(Bytes: &[u8]) -> Result<Graph::Graph, String> {
	let mut Cursor = Cursor::New(Bytes);

	if Cursor.Take(4)? != b"LIG1".as_slice() {
		return Err(String::from("impact graph: bad magic, expected LIG1"));
	}

	let Tag = Cursor.Text()?;

	if Tag != Schema {
		return Err(format!("impact graph: schema `{Tag}` is not `{Schema}`"));
	}

	let Count = Cursor.Count()?;

	let mut Rows: Vec<Graph::Row> = Vec::with_capacity(Count.min(4096));

	for _ in 0..Count {
		let From_Kind =
			Graph::Node_Kind::Of_Code(Cursor.Byte()?).ok_or_else(|| {
				String::from("impact graph: unknown from-node tag")
			})?;

		let From = Cursor.Text()?;

		let Relation =
			Graph::Relation::Of_Code(Cursor.Byte()?).ok_or_else(|| {
				String::from("impact graph: unknown relation tag")
			})?;

		let To_Kind = Graph::Node_Kind::Of_Code(Cursor.Byte()?)
			.ok_or_else(|| String::from("impact graph: unknown to-node tag"))?;

		let To = Cursor.Text()?;

		let Row = Graph::Row { From_Kind, From, Relation, To_Kind, To };

		if let Some(Previous) = Rows.last() {
			if Previous >= &Row {
				return Err(String::from(
					"impact graph: rows are not strictly ordered",
				));
			}
		}

		Rows.push(Row);
	}

	if Cursor.Remaining() != 0 {
		return Err(format!(
			"impact graph: {} trailing byte(s)",
			Cursor.Remaining()
		));
	}

	Ok(Graph::Graph::From_Rows(Rows))
}

/// Semantic digest over the metadata declarations the graph derives from.
pub fn Input_Digest() -> String {
	let mut Rows: Vec<(String, Vec<u8>)> = Vec::new();

	Rows.push((String::from("schema/impact"), Schema.as_bytes().to_vec()));

	Rows.push((
		String::from("schema/family"),
		Rest::Fact::Family::Schema.as_bytes().to_vec(),
	));

	for Owner in ::GeneratorRegistry::Owner::Owners::Fn() {
		Rows.push((
			format!("owner/{}", Owner.Name),
			format!(
				"{}\0{}\0{}",
				Owner.Name,
				Owner.Root,
				Owner.Provides.join(",")
			)
			.into_bytes(),
		));
	}

	for Each in ::GeneratorRegistry::Generator::Generators::Fn() {
		Rows.push((
			format!("generator/{}", Each.ID),
			format!(
				"{}\0{}\0{}\0{}\0{}\0{}\0{}\0{}\0{}\0{}\0{}",
				Each.ID,
				Each.Owner,
				Each.Source,
				Each.Inputs.join(","),
				Each.Outputs.join(","),
				Each.Gate,
				Each.Version,
				Each.Schema,
				Each.Regen,
				Each.Policy,
				Each.Status
			)
			.into_bytes(),
		));
	}

	for Each in ::GeneratorRegistry::Derivation::Derivations::Fn() {
		Rows.push((
			format!("derivation/{}", Each.ID),
			format!(
				"{}\0{}\0{}\0{}\0{}\0{}\0{}\0{}",
				Each.ID,
				Each.Ledger.ID,
				Each.Ledger.Source,
				Each.Ledger.Inputs.join(","),
				Each.Ledger.Outputs.join(","),
				Each.Ledger.Gate,
				Each.Ledger.Policy,
				Each.Verb
			)
			.into_bytes(),
		));
	}

	for Each in ::GeneratorRegistry::Artifact::Other_Artifacts::Fn() {
		Rows.push((
			format!("artifact/{}", Each.Ledger.ID),
			format!(
				"{}\0{}\0{}\0{}\0{}\0{}",
				Each.Ledger.ID,
				Each.Ledger.Source,
				Each.Ledger.Inputs.join(","),
				Each.Ledger.Outputs.join(","),
				Each.Ledger.Gate,
				Each.Ledger.Policy
			)
			.into_bytes(),
		));
	}

	for Validator in crate::Registry::Validators::Fn() {
		Rows.push((
			format!("validator/{}", Validator.Name),
			Inputs_Text(Validator.Inputs).into_bytes(),
		));
	}

	for Gate in crate::Registry::Derivation::Gates::Fn() {
		Rows.push((
			format!("gate/{}", Gate.Name),
			Inputs_Text(Gate.Inputs).into_bytes(),
		));
	}

	for Gate in ::VerificationMatrix::Registry::Gate_Inputs() {
		Rows.push((
			format!("matrix-gate/{}", Gate.Name),
			Inputs_Text(Gate.Inputs).into_bytes(),
		));
	}

	for Check in crate::Gate::Checks::All() {
		Rows.push((
			format!("check/{}", Check.Name),
			format!(
				"{}\0{}\0{}",
				Check.Name,
				Check.Cache,
				Inputs_Text(crate::Gate::Checks::Inputs(Check.Name))
			)
			.into_bytes(),
		));
	}

	for Matrix in ::VerificationMatrix::Registry::Rows() {
		let Mutations: Vec<String> = Matrix
			.Structural_Gates
			.iter()
			.map(|Each| format!("{}:{}", Each.Kind.Label(), Each.Name))
			.collect();

		let Unit: Vec<String> = Matrix
			.Unit_Tests
			.iter()
			.map(|Each| format!("{}#{}", Each.Path, Each.Name))
			.collect();

		let Vitest: Vec<String> = Matrix
			.Vitest_Tests
			.iter()
			.map(|Each| format!("{}#{}", Each.Path, Each.Name))
			.collect();

		let Probes: Vec<String> = Matrix
			.Packaged_Probes
			.iter()
			.map(|Each| format!("{}#{}", Each.Scenario, Each.Token))
			.collect();

		let Controls: Vec<String> = Matrix
			.Negative_Controls
			.iter()
			.map(|Each| format!("{}:{}", Each.Kind.Label(), Each.Reference))
			.collect();

		Rows.push((
			format!("row/{}", Matrix.ID),
			format!(
				"{}\0{}\0{}\0{}\0{}\0{}\0{}",
				Matrix.ID,
				Matrix.Source,
				Mutations.join(","),
				Unit.join(","),
				Vitest.join(","),
				Probes.join(","),
				Controls.join(",")
			)
			.into_bytes(),
		));
	}

	for Family in Rest::Fact::Family::Families() {
		let Sources: Vec<String> = Family
			.Sources
			.iter()
			.map(|Each| format!("{:?}:{}", Each.Kind, Each.Value))
			.collect();

		Rows.push((
			format!("family/{}", Family.Name),
			format!(
				"{}\0{}\0{}\0{}\0{}",
				Family.Name,
				Family.Sections.join(","),
				Family.Outputs.join(","),
				Sources.join(","),
				Family.Code.join(",")
			)
			.into_bytes(),
		));
	}

	Hosted::Digest::Rows::Fn(&Rows)
}

/// Configuration digest of the impact graph stage.
pub fn Configuration_Digest() -> String {
	Hosted::Stage::Digest_Parts(&[
		"stage=maintain-impact",
		"schema=Land.ImpactGraph/1",
		"slot=graph",
		"generator=Maintain.Impact@Land.ImpactGraph/1",
	])
}

/// Build the stage-cache identity for one semantic input digest.
pub fn Identity(Input: &str) -> Hosted::Stage::Cache::Identity {
	Hosted::Stage::Cache::Identity::New(Namespace, Slot, &Generator())
		.With_Input(Input)
		.With_Configuration(&Configuration_Digest())
}

/// Persist the graph rows through the shared stage cache.
///
/// # Errors
///
/// Returns a message when the graph cannot be built.
pub fn Persist(Root: &std::path::Path) -> Result<Outcome, String> {
	let Graph = Graph::Graph::Build()?;

	let Bytes = Encode(&Graph);

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Input = Input_Digest();

	let Identity = Identity(&Input);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Outputs = vec![Hosted::Stage::Cache::Output {
		At: Output_At.to_string(),

		Digest: Digest.clone(),
	}];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Namespace,
		&Identity,
		&Output_Digest,
		Outputs.clone(),
	);

	let Probe = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Current| {
		Output_State(&Manager, Current, &Digest)
	});

	if Probe.Is_Hit() {
		return Ok(Outcome {
			Input_Digest: Input,

			Graph_Digest: Digest,

			Rows: Graph.Len(),

			Hit: true,

			Recorded: false,
		});
	}

	let Recorded = Hosted::Stage::Cache::Record_With(
		&Manager,
		Root,
		&Identity,
		&Marker,
		|Output| {
			match Output.At.as_str() == Output_At {
				true => Some(Bytes.clone()),

				false => None,
			}
		},
	);

	Ok(Outcome {
		Input_Digest: Input,

		Graph_Digest: Digest,

		Rows: Graph.Len(),

		Hit: false,

		Recorded,
	})
}

/// Load the persisted graph rows when the semantic identity hits; rebuild,
/// record best effort and return the fresh graph on a miss.
///
/// # Errors
///
/// Returns a message when the graph cannot be built on a miss.
pub fn Load(Root: &std::path::Path) -> Result<Graph::Graph, String> {
	let Input = Input_Digest();

	let Identity = Identity(&Input);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Probe = Hosted::Stage::Cache::Probe(&Manager, &Identity, |Current| {
		match Current.len() == 1 && Current[0].At == Output_At {
			true => {
				match Hosted::Stage::Cache::Read_Object(
					&Manager,
					&Current[0].Digest,
				) {
					Some(Bytes)
						if Hosted::Digest::Bytes::Fn(&Bytes)
							== Current[0].Digest =>
					{
						Hosted::Stage::Cache::Output_State::Current
					},

					_ => Hosted::Stage::Cache::Output_State::Missing,
				}
			},

			false => {
				match Current.is_empty() {
					true => Hosted::Stage::Cache::Output_State::Missing,

					false => Hosted::Stage::Cache::Output_State::Changed,
				}
			},
		}
	});

	if let Some(Marker) = Probe.Marker() {
		if let Some(Each) = Marker.Outputs.first() {
			if let Some(Bytes) =
				Hosted::Stage::Cache::Read_Object(&Manager, &Each.Digest)
			{
				if let Ok(Graph) = Decode(&Bytes) {
					return Ok(Graph);
				}
			}
		}
	}

	let Graph = Graph::Graph::Build()?;

	let Bytes = Encode(&Graph);

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Outputs = vec![Hosted::Stage::Cache::Output {
		At: Output_At.to_string(),

		Digest,
	}];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		Namespace,
		&Identity,
		&Output_Digest,
		Outputs,
	);

	let _ = Hosted::Stage::Cache::Record_With(
		&Manager,
		Root,
		&Identity,
		&Marker,
		|Output| {
			match Output.At.as_str() == Output_At {
				true => Some(Bytes.clone()),

				false => None,
			}
		},
	);

	Ok(Graph)
}

fn Output_State(
	Manager: &Hosted::Cache::Manager::Manager,

	Current: &[Hosted::Stage::Cache::Output],

	Digest: &str,
) -> Hosted::Stage::Cache::Output_State {
	if Current.len() != 1
		|| Current[0].At != Output_At
		|| Current[0].Digest != Digest
	{
		return match Current.is_empty() {
			true => Hosted::Stage::Cache::Output_State::Missing,

			false => Hosted::Stage::Cache::Output_State::Changed,
		};
	}

	match Hosted::Stage::Cache::Read_Object(Manager, Digest) {
		Some(Bytes) if Hosted::Digest::Bytes::Fn(&Bytes) == Digest => {
			Hosted::Stage::Cache::Output_State::Current
		},

		_ => Hosted::Stage::Cache::Output_State::Missing,
	}
}

fn Inputs_Text(Inputs: &[::GeneratorRegistry::Input::Input_Declaration::Struct]) -> String {
	Inputs
		.iter()
		.map(|Each| format!("{}:{}", Each.Kind.Label(), Each.Value))
		.collect::<Vec<_>>()
		.join(",")
}

fn Put_Count(Out: &mut Vec<u8>, Count: usize) {
	Out.extend_from_slice(&(Count as u32).to_le_bytes());
}

fn Put_Text(Out: &mut Vec<u8>, Text: &str) {
	let Bytes = Text.as_bytes();

	Out.extend_from_slice(&(Bytes.len() as u32).to_le_bytes());

	Out.extend_from_slice(Bytes);
}

struct Cursor<'a> {
	Bytes: &'a [u8],

	At: usize,
}

impl<'a> Cursor<'a> {
	fn New(Bytes: &'a [u8]) -> Self { Cursor { Bytes, At: 0 } }

	fn Remaining(&self) -> usize { self.Bytes.len().saturating_sub(self.At) }

	fn Take(&mut self, Count: usize) -> Result<&'a [u8], String> {
		let End = self
			.At
			.checked_add(Count)
			.ok_or_else(|| String::from("impact graph: cursor overflow"))?;

		if End > self.Bytes.len() {
			return Err(String::from("impact graph: truncated input"));
		}

		let Slice = &self.Bytes[self.At..End];

		self.At = End;

		Ok(Slice)
	}

	fn Byte(&mut self) -> Result<u8, String> { Ok(self.Take(1)?[0]) }

	fn Count(&mut self) -> Result<usize, String> {
		let Slice = self.Take(4)?;

		Ok(u32::from_le_bytes([Slice[0], Slice[1], Slice[2], Slice[3]])
			as usize)
	}

	fn Text(&mut self) -> Result<String, String> {
		let Count = self.Count()?;

		let Slice = self.Take(Count)?;

		String::from_utf8(Slice.to_vec())
			.map_err(|Why| format!("impact graph: invalid UTF-8: {Why}"))
	}
}

use crate::Validate::Impact::Graph;
