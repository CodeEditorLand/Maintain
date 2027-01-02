//! # Gate::Stage: content-addressed stage cache for gate outcome rows
//!
//! ## Contract
//!
//! - `Schema` / `Namespace` / `Version` / `Generator()`: the semantic gate
//!   stage identity (`land.gate-stage/1`, `maintain-gate`,
//!   `Maintain.Gate@<stage version>:<schema>`). `Version` is bumped only when
//!   gate outcome semantics change, never on an unrelated package-version bump.
//!   `Name` is the stage slot (`gate` for the full harness, one check name for
//!   an independently cached check).
//! - `Outcome_At(Name)`: the recorded outcome row selector
//!   `gate:<Name>#Outcome`, classified by `Hosted::Stage::Cache` as an outcome
//!   section so `Record_With` stores its canonical bytes through the section
//!   reader, `Collect` references the object and only this module's checker
//!   verifies it.
//! - `Encode_Outcomes` / `Decode_Outcomes` / `Digest_Outcomes`: one canonical
//!   length-prefixed encoding of every `Gate::Outcome::Struct` row in order
//!   (schema line, count, then name, passed flag and detail per row); decoding
//!   refuses any non-canonical or trailing bytes and the digest is the SHA-256
//!   of the encoded bytes.
//! - `Identity(Name, Input_Digest, Configuration_Digest)`: the stage identity
//!   built through `Hosted::Stage::Cache::Identity`; `Configuration_Digest`
//!   folds the relevant configuration through the shared provenance digest
//!   owner.
//! - `Probe(Manager, Name, Input_Digest, Configuration_Digest) -> Decision`:
//!   reads the marker through `Hosted::Stage::Cache::Probe`; a hit requires
//!   exactly one recorded `gate:<Name>#Outcome` row whose content-addressed
//!   object verifies, decodes and re-digests to the recorded digest, and then
//!   returns the decoded outcome rows and the recorded output digest. A missing
//!   or corrupt object is an `Output_Missing`/`Output_Changed` miss; a disabled
//!   cache, stale key or invalid identity keeps the `Probe` decision.
//! - `Record(Manager, Root, Name, Input_Digest, Configuration_Digest, Outcomes)
//!   -> bool`: encodes the non-empty outcome rows, records the
//!   `gate:<Name>#Outcome` row with its verified content-addressed object
//!   through `Hosted::Stage::Cache::Record_With` and returns whether the marker
//!   was written; a cache failure never fails the gate.
//! - `Run(Root, Name, Input_Digest, Configuration_Digest, Body)`: probe, run
//!   `Body` only on a miss, and record the outcome rows only when every row
//!   passed; returns the outcome rows, cache status, rebuild reason, input
//!   digest and recorded output digest for `Hosted::Stage::Detail`.
//! - `Input_Digest(Root)`: semantic digest of the full gate's declared inputs:
//!   every `Gate::Checks::All` row, `Registry::Validators::Fn` row,
//!   `Registry::Derivation::Gates::Fn` row and
//!   `VerificationMatrix::Registry::Gate_Inputs` declaration, each expanded
//!   through `Validate::Incremental::Declared_Inputs_With_Outputs` so related
//!   generation-ledger outputs enter the identity too, plus every plain ledger
//!   output from `Validate::Incremental::All_Ledger_Outputs` (owners resolved
//!   to their root, files/directories/globs/sections digested through
//!   `Provenance::Digest::Declared::Inputs_Digest::Fn`), the gate, validate,
//!   registry, verification-matrix and provenance implementation trees, the
//!   provenance manifest digest, the current canonical digests of every
//!   `Rest::Fact::FactTable::Product::Store_Tables` fact family and the
//!   `Facts::Check` freshness report digest. No binary size, modification time
//!   or host path enters the identity.
//!
//! ## Limits
//!
//! - Mechanism-only exception: `Stage` is the content-addressed cache codec and
//!   `Decision` is its probe result, not a parallel row type. Every cached row
//!   is the canonical `Gate::Outcome::GateOutcome` Container
//!   (`Container<GateOutcomeKind>`); `Outcome_Containers`/`Validate_Outcomes`
//!   project and validate those Containers, and encoding/decoding/recording
//!   refuse an invalid outcome body.
//! - The marker and outcome object are advisory; a missing or corrupt object
//!   always misses and reruns the body. Failed outcomes are never recorded, so
//!   a failing gate reruns instead of replaying a failure.
//! - `Input_Digest` is the conservative full-harness input set; the
//!   change-impact selection and per-check declarations own narrower identity.
//!
//! Because: a gate that already passed on unchanged semantic inputs can
//! return its recorded outcome rows without re-executing every check, while
//! any input, configuration, generator or output change reruns the body.

/// Schema tag of one gate outcome cache payload.
pub const Schema: &str = "land.gate-stage/1";

/// Stage-cache namespace of gate outcome rows.
pub const Namespace: &str = "maintain-gate";

/// Semantic version of the gate stage; bump when gate outcome semantics
/// change (never on an unrelated package-version bump).
pub const Version: &str = "1";

/// Generator identity of the gate stage.
pub fn Generator() -> String { format!("Maintain.Gate@{}:{}", Version, Schema) }

/// Canonical outcome row selector of one gate stage slot.
pub fn Outcome_At(Name: &str) -> String { format!("gate:{Name}#Outcome") }

/// Canonical GateOutcome Container rows for one ordered outcome list.
pub fn Outcome_Containers(
	Outcomes: &[crate::Gate::Outcome::GateOutcomeRow],
) -> Vec<crate::Gate::Outcome::GateOutcome> {
	Outcomes.iter().map(|Each| Each.As_Container(&Each.Name)).collect()
}

/// Validates every outcome row through its canonical GateOutcome Container.
pub fn Validate_Outcomes(
	Outcomes: &[crate::Gate::Outcome::GateOutcomeRow],
) -> Result<(), String> {
	for Container in Outcome_Containers(Outcomes) {
		Container.Validate()?;
	}

	Ok(())
}

/// Append one length-prefixed text field (`<len>:<text>\n`).
fn Push_Field(Out: &mut Vec<u8>, Value: &str) {
	Out.extend_from_slice(Value.len().to_string().as_bytes());

	Out.push(b':');

	Out.extend_from_slice(Value.as_bytes());

	Out.push(b'\n');
}

/// Canonical bytes of one ordered outcome row list.
pub fn Encode_Outcomes(
	Outcomes: &[crate::Gate::Outcome::GateOutcomeRow],
) -> Vec<u8> {
	let mut Out: Vec<u8> = Vec::new();

	Out.extend_from_slice(Schema.as_bytes());

	Out.push(b'\n');

	Out.extend_from_slice(Outcomes.len().to_string().as_bytes());

	Out.push(b'\n');

	for Each in Outcomes {
		Push_Field(&mut Out, &Each.Name);

		Out.push(match Each.Passed {
			true => b'1',

			false => b'0',
		});

		Out.push(b'\n');

		Push_Field(&mut Out, &Each.Detail);
	}

	Out
}

fn Take_Line<'a>(Bytes: &'a [u8], At: &mut usize) -> Option<&'a str> {
	let Rest = Bytes.get(*At..)?;

	let End = Rest.iter().position(|Each| *Each == b'\n')?;

	let Line = std::str::from_utf8(&Rest[..End]).ok()?;

	*At += End + 1;

	Some(Line)
}

fn Take_Field<'a>(Bytes: &'a [u8], At: &mut usize) -> Option<&'a str> {
	let Rest = Bytes.get(*At..)?;

	let Colon = Rest.iter().position(|Each| *Each == b':')?;

	let Len: usize = std::str::from_utf8(&Rest[..Colon]).ok()?.parse().ok()?;

	let Start = At.checked_add(Colon + 1)?;

	let End = Start.checked_add(Len)?;

	let Value = std::str::from_utf8(Bytes.get(Start..End)?).ok()?;

	if Bytes.get(End) != Some(&b'\n') {
		return None;
	}

	*At = End + 1;

	Some(Value)
}

/// Decode one canonical outcome row list; `None` for any malformed, truncated
/// or trailing-byte payload.
pub fn Decode_Outcomes(
	Bytes: &[u8],
) -> Option<Vec<crate::Gate::Outcome::GateOutcomeRow>> {
	let mut At = 0usize;

	if Take_Line(Bytes, &mut At)? != Schema {
		return None;
	}

	let Count: usize = Take_Line(Bytes, &mut At)?.parse().ok()?;

	let mut Out = Vec::with_capacity(Count);

	for _ in 0..Count {
		let Name = Take_Field(Bytes, &mut At)?.to_string();

		let Passed = match Take_Line(Bytes, &mut At)? {
			"1" => true,

			"0" => false,

			_ => return None,
		};

		let Detail = Take_Field(Bytes, &mut At)?.to_string();

		Out.push(crate::Gate::Outcome::GateOutcomeRow { Name, Passed, Detail });
	}

	(At == Bytes.len() && Validate_Outcomes(&Out).is_ok()).then_some(Out)
}

/// SHA-256 of the canonical encoded outcome rows.
pub fn Digest_Outcomes(
	Outcomes: &[crate::Gate::Outcome::GateOutcomeRow],
) -> String {
	Hosted::Digest::Bytes::Fn(&Encode_Outcomes(Outcomes))
}

/// Configuration digest for one gate stage slot.
pub fn Configuration_Digest(Configuration: &[(&str, &str)]) -> String {
	::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(Configuration)
}

/// Stage identity of one gate slot.
pub fn Identity(
	Name: &str,

	Input_Digest: &str,

	Configuration_Digest: &str,
) -> Hosted::Stage::Cache::Identity {
	Hosted::Stage::Cache::Identity::New(Namespace, Name, &Generator())
		.With_Input(Input_Digest)
		.With_Configuration(Configuration_Digest)
}

/// Result of one gate outcome cache probe.
pub enum Decision {
	/// Recorded outcomes were verified from the content-addressed object.
	Hit {
		Outcomes: Vec<crate::Gate::Outcome::GateOutcomeRow>,

		Output_Digest: String,
	},

	/// The gate body must run; `Cache` and `Why` describe the decision.
	Miss { Cache: Hosted::Stage::Cache_Status, Why: Hosted::Stage::Why_Rebuilt },
}

fn Outcomes_Current(
	Manager: &Hosted::Cache::Manager::Manager,

	Name: &str,

	Outputs: &[Hosted::Stage::Cache::Output],
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.len() != 1 {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	let Each = &Outputs[0];

	if Each.At != Outcome_At(Name) {
		return Hosted::Stage::Cache::Output_State::Changed;
	}

	match Hosted::Stage::Cache::Read_Object(Manager, &Each.Digest) {
		Some(Bytes) => {
			match Decode_Outcomes(&Bytes) {
				Some(Outcomes) if Digest_Outcomes(&Outcomes) == Each.Digest => {
					Hosted::Stage::Cache::Output_State::Current
				},

				_ => Hosted::Stage::Cache::Output_State::Changed,
			}
		},

		None => {
			match Hosted::Stage::Cache::Object_Path(Manager, &Each.Digest) {
				Some(At) if At.is_file() => {
					Hosted::Stage::Cache::Output_State::Changed
				},

				_ => Hosted::Stage::Cache::Output_State::Missing,
			}
		},
	}
}

/// Probe one gate outcome slot without writing.
pub fn Probe(
	Manager: &Hosted::Cache::Manager::Manager,

	Name: &str,

	Input_Digest: &str,

	Configuration_Digest: &str,
) -> Decision {
	if crate::Validate::Incremental::Bypass_Active() {
		return Decision::Miss {
			Cache: Hosted::Stage::Cache_Status::Uncached,

			Why: Hosted::Stage::Why_Rebuilt::Cache_Disabled,
		};
	}

	let Identity = Identity(Name, Input_Digest, Configuration_Digest);

	let Probed = Hosted::Stage::Cache::Probe(Manager, &Identity, |Outputs| {
		Outcomes_Current(Manager, Name, Outputs)
	});

	match Probed {
		Hosted::Stage::Cache::Probe::Hit(Marker) => {
			let Some(Each) = Marker.Outputs.first() else {
				return Decision::Miss {
					Cache: Hosted::Stage::Cache_Status::Miss,

					Why: Hosted::Stage::Why_Rebuilt::Output_Missing,
				};
			};

			let Some(Bytes) =
				Hosted::Stage::Cache::Read_Object(Manager, &Each.Digest)
			else {
				return Decision::Miss {
					Cache: Hosted::Stage::Cache_Status::Miss,

					Why: Hosted::Stage::Why_Rebuilt::Output_Missing,
				};
			};

			let Some(Outcomes) = Decode_Outcomes(&Bytes) else {
				return Decision::Miss {
					Cache: Hosted::Stage::Cache_Status::Miss,

					Why: Hosted::Stage::Why_Rebuilt::Output_Changed,
				};
			};

			Decision::Hit {
				Outcomes,

				Output_Digest: Marker.Output_Digest.clone(),
			}
		},

		Hosted::Stage::Cache::Probe::Miss { Cache, Why } => {
			Decision::Miss { Cache, Why }
		},
	}
}

/// Record one successful gate outcome list in the shared stage cache.
pub fn Record(
	Manager: &Hosted::Cache::Manager::Manager,

	Root: &std::path::Path,

	Name: &str,

	Input_Digest: &str,

	Configuration_Digest: &str,

	Outcomes: &[crate::Gate::Outcome::GateOutcomeRow],
) -> bool {
	if crate::Validate::Incremental::Bypass_Active() {
		return false;
	}

	if Outcomes.is_empty() || Validate_Outcomes(Outcomes).is_err() {
		return false;
	}

	let Identity = Identity(Name, Input_Digest, Configuration_Digest);

	let Bytes = Encode_Outcomes(Outcomes);

	let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

	let Outputs =
		vec![Hosted::Stage::Cache::Output { At: Outcome_At(Name), Digest }];

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Gate",
		&Identity,
		&Output_Digest,
		Outputs,
	);

	Hosted::Stage::Cache::Record_With(
		Manager,
		Root,
		&Identity,
		&Marker,
		|Output| {
			if Output.At == Outcome_At(Name) {
				Some(Bytes.clone())
			} else {
				None
			}
		},
	)
}

/// Probe, run `Body` on a miss and record passing outcomes.
pub fn Run<F>(
	Root: &std::path::Path,

	Name: &str,

	Input_Digest: &str,

	Configuration_Digest: &str,

	Body: F,
) -> (
	Vec<crate::Gate::Outcome::GateOutcomeRow>,
	Hosted::Stage::Cache_Status,
	Hosted::Stage::Why_Rebuilt,
	Option<String>,
	Option<String>,
)
where
	F: FnOnce() -> Vec<crate::Gate::Outcome::GateOutcomeRow>, {
	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	match Probe(&Manager, Name, Input_Digest, Configuration_Digest) {
		Decision::Hit { Outcomes, Output_Digest } => {
			(
				Outcomes,
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				Some(Input_Digest.to_string()),
				Some(Output_Digest),
			)
		},

		Decision::Miss { Cache, Why } => {
			let Outcomes = Body();

			let mut Output_Digest = None;

			if !Outcomes.is_empty()
				&& Outcomes.iter().all(|Each| Each.Passed)
				&& Record(
					&Manager,
					Root,
					Name,
					Input_Digest,
					Configuration_Digest,
					&Outcomes,
				) {
				let Outputs = vec![Hosted::Stage::Cache::Output {
					At: Outcome_At(Name),

					Digest: Digest_Outcomes(&Outcomes),
				}];

				Output_Digest =
					Some(Hosted::Stage::Cache::Digest_Outputs(&Outputs));
			}

			(
				Outcomes,
				Cache,
				Why,
				Some(Input_Digest.to_string()),
				Output_Digest,
			)
		},
	}
}

/// Semantic input digest of the full gate harness on `Root`.
pub fn Input_Digest(Root: &std::path::Path) -> String {
	let mut Declared: Vec<String> = [
		"Element/Maintain/Configuration/Source/Gate",
		"Element/Maintain/Configuration/Source/Gate.rs",
		"Element/Maintain/Configuration/Source/Gate/Checks.rs",
		"Element/Maintain/Configuration/Source/Gate/Incremental.rs",
		"Element/Maintain/Configuration/Source/Validate",
		"Element/Maintain/ValidateModel/Source",
		"Element/Maintain/Configuration/Source/Registry.rs",
		"Element/Maintain/Configuration/Source/Registry",
		"Element/Maintain/Configuration/Source/VerificationMatrix",
		"Element/Maintain/VerificationMatrix/Source",
		"Element/Maintain/Configuration/Source/Provenance",
		"Element/Maintain/Generator/Source/Provenance",
		"Element/Maintain/GeneratorRegistry/Source",
	]
	.iter()
	.map(|Each| (*Each).to_string())
	.collect();

	let mut Push = |Inputs: &[::GeneratorRegistry::Input::Input_Declaration::Struct]| {
		for Each in Inputs {
			match Each.Kind {
				::GeneratorRegistry::Input::Input_Kind::Enum::Owner => {
					if let Some(Row) = ::GeneratorRegistry::Owner::Owners::Fn()
						.iter()
						.find(|Row| Row.Name == Each.Value)
					{
						Declared.push(Row.Root.to_string());
					}
				},

				_ => Declared.push(Each.Value.to_string()),
			}
		}
	};

	for Check in crate::Gate::Checks::All() {
		let Expanded =
			crate::Validate::Incremental::Declared_Inputs_With_Outputs(
				Check.Name,
				crate::Gate::Checks::Inputs(Check.Name),
			);

		Push(&Expanded);
	}

	for Row in crate::Registry::Validators::Fn() {
		let Expanded =
			crate::Validate::Incremental::Declared_Inputs_With_Outputs(
				Row.Name, Row.Inputs,
			);

		Push(&Expanded);
	}

	for Row in crate::Registry::Derivation::Gates::Fn() {
		let Expanded =
			crate::Validate::Incremental::Declared_Inputs_With_Outputs(
				Row.Name, Row.Inputs,
			);

		Push(&Expanded);
	}

	for Row in ::VerificationMatrix::Registry::Gate_Inputs() {
		Push(Row.Inputs);
	}

	for Output in crate::Validate::Incremental::All_Ledger_Outputs() {
		Declared.push(Output.to_string());
	}

	let Refs: Vec<&str> = Declared.iter().map(String::as_str).collect();

	let Declared_Digest =
		::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(Root, &Refs);

	let Manifest_Digest = crate::Provenance::Manifest::Build(Root)
		.ok()
		.and_then(|Each| crate::Provenance::Manifest::JSON(&Each).ok())
		.map(|Text| Hosted::Stage::Digest_Text(&Text))
		.unwrap_or_default();

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Store_Digest =
		match Store::Foundation::Family::Snapshot::Fn(&Store_Path) {
			Ok(Snapshot) => {
				let mut Family_Parts: Vec<String> = Vec::new();

				for Family in
				Rest::CLI::Run::Inspect::Fact::FactTable::Product::Store_Tables()

			{
				if let Ok(Digest) = Snapshot.Digest(Family) {
					Family_Parts.push(format!("{Family}={Digest}"));
				}
			}

				drop(Snapshot);

				let Family_Refs: Vec<&str> =
					Family_Parts.iter().map(String::as_str).collect();

				Hosted::Stage::Digest_Parts(&Family_Refs)
			},

			Err(_) => String::new(),
		};

	::Facts::Check::Invalidate();

	let Facts = ::Facts::Check::Fn(Root, false);

	let mut Fact_Parts: Vec<String> = vec![
		Facts.Fresh.to_string(),
		Facts.Tables.to_string(),
		Facts.Rows.to_string(),
		Facts.Files.to_string(),
	];

	for Problem in &Facts.Problems {
		Fact_Parts.push(format!("{}:{}", Problem.Code, Problem.Detail));
	}

	let Fact_Refs: Vec<&str> = Fact_Parts.iter().map(String::as_str).collect();

	let Facts_Digest = Hosted::Stage::Digest_Parts(&Fact_Refs);

	Hosted::Stage::Digest_Parts(&[
		Declared_Digest.as_str(),
		Manifest_Digest.as_str(),
		Store_Digest.as_str(),
		Facts_Digest.as_str(),
	])
}
