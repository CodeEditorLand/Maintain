//! # Build::Driver::CLI::Stage::Prepare: Ensure `Rest/Tree` is current before a build consumes it.
//!
//! ## Contract
//!
//! - `Fn(Environment) -> Type<()>`: resolve the Land root, release flag and
//!   explicit test-build identity, then run the Wind compile stage and the
//!   Rest/Tree stage through the shared `Hosted::Stage::Cache` manager:
//!   - Wind: `Compile_Wind::Input_Digest` (Wind Source/Configuration, Source/**,
//!     generated protocol intake, tsconfig/package manifests) and
//!     `Rest_Rewrite_Digest` are computed without compiling; the stage identity
//!     (`maintain-wind-compile`, `Maintain.Wind.Compile@1`) is probed with
//!     `Probe_Restore` over the recorded `Element/Wind/Configuration` and
//!     `Element/Wind/Target` directory digests (`Compile_Wind::Outputs_Current`,
//!     which also refuses missing/empty `Target/IPC`). A verified hit skips
//!     `Compile_Wind`; a miss/repair runs it, records the semantic output
//!     marker and emits one `Maintain.Wind.Compile` stage record with cache
//!     status, why-rebuilt, input and output digests.
//!   - Rest tree: the marker key
//!     `Product|LandBundleMode|wind-input=<Wind input>|wind-output=<Wind
//!     output>|<Rest rewrite>|test=<identity>` is combined with the Wind
//!     input/output and rewrite digests into the
//!     `maintain-rest-tree`/`Maintain.Rest.Tree@1` identity; `Probe_Restore`
//!     verifies the marker file output row and that the Rest tree exists. A
//!     hit skips the Rest producer; a miss polls the store junction, runs
//!     `Rest_Producer`/`Close_Tree`, writes the marker and records the stage
//!     marker and one `Maintain.Rest.Tree` stage record.
//! - The test identity keeps product and test-staged trees distinct; Wind
//!   input/output digests and the Rest rewrite digest invalidate on real input
//!   changes and missing/stale Wind outputs are refused rather than reused.
//! - Closes the `Rest/Tree` junction through `Rest_Producer` with the same seam
//!   `Server()` uses, or runs the producer directly when no store exists.
//! - Refuses a producer that runs and leaves the need waiting when the store
//!   exists (mechanism: `Result` from `Store::Runtime::Junction::Close::Fn`);
//!   without a store the producer runs directly.
pub(crate) fn Fn(Environment:&BBTreeMap<String, String>) -> Type<()> {
	let Root = std::env::current_dir().map_err(|Cause| {
		Enum::Command(format!("current directory: {Cause}"))
	})?;

	let Stage_Root =
		std::fs::canonicalize(&Root).unwrap_or_else(|_| Root.clone());

	let Knowledge = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Release =
		crate::Build::Resolution::Profile_Descriptor::Environment_Is_Release(
			Environment,
		);

	// The explicit test-build identity is part of the tree's reuse key: a
	// product build must never reuse a test-staged tree and a test build must
	// not silently reuse a product tree.
	let TestIdentity =
		crate::Build::Driver::CLI::Environment::Test_Build::Identity(
			Environment,
		)
		.map_err(Enum::Refused)?;

	if TestIdentity
		!= crate::Build::Driver::CLI::Environment::Test_Build::PRODUCT_IDENTITY
		&& Release
	{
		return Err(Enum::Refused(String::from(
			"LandTestMode: refused for release/production build \
			 (NODE_ENV=production); upstream test staging is only available \
			 for debug/test profiles",
		)));
	}

	let Need = crate::Build::Driver::CLI::Producer::Tree_Need::Fn("");

	let Product = Environment.get("Product").cloned().unwrap_or_default();

	// A bundled and a modules tree compile the same modules differently
	// (`Strip::CSSInline` versus the runtime loader), so the mode is part of
	// the reuse key as well.
	let BundleMode =
		Environment.get("LandBundleMode").cloned().unwrap_or_default();

	let WindInputDigest = Wind_Input_Digest(&Root).map_err(Enum::Refused)?;

	let RewriteDigest = Rest_Rewrite_Digest(&Root).map_err(Enum::Refused)?;

	let Manager = Hosted::Stage::Cache::Manager_Of(&Stage_Root);

	let Wind_Identity = Wind_Stage_Identity(
		&Root,
		Environment,
		Release,
		&WindInputDigest,
		&RewriteDigest,
	)
	.map_err(Enum::Refused)?;

	// Wind compile stage: a verified cache hit skips Rest Compile and tsc; a
	// miss or verified restore runs the compiler and records its output rows.
	let (Wind_Result, Wind_Measured) = Hosted::Stage::Measure(
		|| -> Result<
			(
				Hosted::Stage::Cache_Status,
				Hosted::Stage::Why_Rebuilt,
				Wind_Fingerprint,
				bool,
			),
			String,
		> {
			let Captured:std::cell::RefCell<Option<Wind_Fingerprint>> =
				std::cell::RefCell::new(None);

			let Probe = Hosted::Stage::Cache::Probe_Restore(
				&Manager,
				&Stage_Root,
				&Wind_Identity,
				|Outputs| {
					Wind_Outputs_Current(&Stage_Root, Outputs, &Captured)
				},
			);

			if let Hosted::Stage::Cache::Probe::Hit(_) = &Probe {
				if let Some(Fingerprint) = Captured.borrow().clone() {
					return Ok((
						Hosted::Stage::Cache_Status::Hit,
						Hosted::Stage::Why_Rebuilt::Current,
						Fingerprint,
						false,
					));
				}
			}

			let (Cache, Why) = (Probe.Cache(), Probe.Why());

			Compile_Wind(&Root, Environment, Release)?;

			let Fingerprint = Wind_Fingerprint_Of(&Root)?;

			let Outputs = Fingerprint.Rows();

			let Output_Digest =
				Hosted::Stage::Cache::Digest_Outputs(&Outputs);

			let Marker = Hosted::Stage::Cache::Marker::New(
				"Maintain.Wind.Compile",
				&Wind_Identity,
				&Output_Digest,
				Outputs,
			);

			let _ = Hosted::Stage::Cache::Record(
				&Manager, &Stage_Root, &Wind_Identity, &Marker,
			);

			Ok((Cache, Why, Fingerprint, true))
		},
	);

	let Wind_Detail = match &Wind_Result {
		Ok((Cache, Why, Fingerprint, Changed)) => Hosted::Stage::Detail::New(
			*Cache,
			*Why,
		)
		.With_Input(Wind_Identity.Input_Digest.clone())
		.With_Output(Fingerprint.Combined.clone())
		.With_Changed(*Changed),

		Err(_) => Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Unknown,
		)
		.With_Input(Wind_Identity.Input_Digest.clone())
		.With_Success(false),
	};

	::Generator::Stage::Record(
		"Maintain.Wind.Compile",
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Compile/Compile_Wind.rs",
		Wind_Measured,
		Wind_Detail,
	);

	let (_, _, Wind_Output, _) = Wind_Result.map_err(Enum::Refused)?;

	let WindOutputDigest = Wind_Output.Combined.clone();

	let MarkerValue = Marker_Value(
		&Product,
		&BundleMode,
		&WindInputDigest,
		&WindOutputDigest,
		&RewriteDigest,
		&TestIdentity,
	);

	let Marker = crate::Build::Driver::CLI::Producer::Tree_Marker::Fn(&Root);

	let Rest_Tree = Root.join("Element/Rest/Target/Microsoft/VSCode/out/vs");

	let Rest_Identity = Rest_Stage_Identity(
		&Root,
		&Product,
		&BundleMode,
		&TestIdentity,
		&WindInputDigest,
		&WindOutputDigest,
		&RewriteDigest,
		Environment,
	)
	.map_err(Enum::Refused)?;

	let Marker_Digest = Hosted::Digest::Bytes::Fn(MarkerValue.as_bytes());

	// Rest/Tree stage: a verified cache hit skips the Rest producer; a miss
	// polls the store junction, runs the producer and records the marker row.
	let (Rest_Result, Rest_Measured) = Hosted::Stage::Measure(
		|| -> Result<
			(
				Hosted::Stage::Cache_Status,
				Hosted::Stage::Why_Rebuilt,
				bool,
				String,
			),
			String,
		> {
			let Probe = Hosted::Stage::Cache::Probe_Restore(
				&Manager,
				&Stage_Root,
				&Rest_Identity,
				|Outputs| {
					Rest_Outputs_Current(
						Outputs,
						&Rest_Tree,
						&Marker,
						&MarkerValue,
					)
				},
			);

			if let Hosted::Stage::Cache::Probe::Hit(_) = &Probe {
				return Ok((
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					false,
					Marker_Digest.clone(),
				));
			}

			let (Cache, Why) = (Probe.Cache(), Probe.Why());

			if !crate::Build::Driver::Export::Store::Absent::Fn(&Knowledge) {
				let One = Store::Runtime::Junction::Fn(&Knowledge, &Need)
					.map_err(|Cause| {
						Enum::Refused(format!("poll Rest/Tree: {Cause}"))
					})?;

				if One.State == Store::Runtime::Junction::State::Enum::Closed {
					return Ok((
						Hosted::Stage::Cache_Status::Skip,
						Hosted::Stage::Why_Rebuilt::Current,
						false,
						Marker_Digest.clone(),
					));
				}

				println!("\n{} {}", "Preparing:".bold(), One.Sentence());
			}

			let Engine = Rest_Producer {
				Directory:Root.join("Element/Rest"),

				// The resolved build environment is the producer's input: `Product`
				// (and `LandPreset`, `Clean`, `Disable`, `DisableUIFixes`,
				// `SourceMaps`) must reach `Rest server`, or the tree is built for
				// the default product instead of the profile's.
				Environment:Environment
					.iter()
					.map(|(Key, Value)| (Key.clone(), Value.clone()))
					.collect(),

				Program:Constructive::Requirement::Binary::Fn(
					"Rest", &Root, Release,
				),
			};

			let Outcome = crate::Build::Driver::CLI::Producer::Close_Tree::Fn(
				&Knowledge, &Need, &Engine,
			)
			.map_err(Enum::Refused)?;

			if let Err(Cause) =
				Hosted::File::WriteChanged::Fn(&Marker, &MarkerValue)
			{
				eprintln!(
					"warn: [Prepare] could not write Rest/Tree marker {}: {Cause}",
					Marker.display()
				);
			} else {
				let _ = Hosted::Scan::Cache::Invalidate_Any(&Marker);
			}

			let Outputs = vec![Rest_Stage_Output(&MarkerValue)];

			let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

			let MarkerEntry = Hosted::Stage::Cache::Marker::New(
				"Maintain.Rest.Tree",
				&Rest_Identity,
				&Output_Digest,
				Outputs,
			);

			let _ = Hosted::Stage::Cache::Record(
				&Manager, &Stage_Root, &Rest_Identity, &MarkerEntry,
			);

			Ok((Cache, Why, true, Marker_Digest.clone()))
		},
	);

	let Rest_Detail = match &Rest_Result {
		Ok((Cache, Why, Changed, Output)) => Hosted::Stage::Detail::New(
			*Cache,
			*Why,
		)
		.With_Input(Rest_Identity.Input_Digest.clone())
		.With_Output(Output.clone())
		.With_Changed(*Changed),

		Err(_) => Hosted::Stage::Detail::New(
			Hosted::Stage::Cache_Status::Miss,
			Hosted::Stage::Why_Rebuilt::Unknown,
		)
		.With_Input(Rest_Identity.Input_Digest.clone())
		.With_Success(false),
	};

	::Generator::Stage::Record(
		"Maintain.Rest.Tree",
		"Element/Maintain/Configuration/Source/Build/Driver/CLI/Stage/Prepare.rs",
		Rest_Measured,
		Rest_Detail,
	);

	let (Rest_Cache, _, _, _) = Rest_Result.map_err(Enum::Refused)?;

	if Rest_Cache == Hosted::Stage::Cache_Status::Hit {
		Print_Reuse(
			&Product,
			&BundleMode,
			&WindInputDigest,
			&WindOutputDigest,
			&RewriteDigest,
			&TestIdentity,
			&Marker,
		);
	}

	Ok(())
}

/// The `Hosted::Stage::Cache` identity of one Rest/Tree run.
fn Rest_Stage_Identity(
	Root:&Path,

	Product:&str,

	BundleMode:&str,

	TestIdentity:&str,

	WindInputDigest:&str,

	WindOutputDigest:&str,

	RewriteDigest:&str,

	Environment:&BBTreeMap<String, String>,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Stage_Root =
		std::fs::canonicalize(Root).unwrap_or_else(|_| Root.to_path_buf());

	let Slot = format!(
		"rest-tree-{}",
		Hosted::Stage::Digest_Text(&Stage_Root.display().to_string())
	);

	let Input = Hosted::Stage::Digest_Parts(&[
		"land.rest-tree-input/1",
		WindInputDigest,
		WindOutputDigest,
		RewriteDigest,
	]);

	let Environment_Text = Environment
		.iter()
		.map(|(Key, Value)| format!("{Key}={Value}"))
		.collect::<Vec<String>>()
		.join("\n");

	let Configuration =
		::Generator::Provenance::Digest::Configuration_Digest(&[
			("stage", "maintain-rest-tree"),
			("product", Product),
			("bundleMode", BundleMode),
			("test", TestIdentity),
			("environment", Environment_Text.as_str()),
		]);

	let Identity = Hosted::Stage::Cache::Identity::New(
		"maintain-rest-tree",
		&Slot,
		"Maintain.Rest.Tree@1",
	)
	.With_Input(&Input)
	.With_Configuration(&Configuration);

	if !Identity.Valid() {
		return Err(String::from("invalid rest tree stage identity"));
	}

	Ok(Identity)
}

/// The single Rest/Tree marker file output row recorded in the stage cache.
fn Rest_Stage_Output(MarkerValue:&str) -> Hosted::Stage::Cache::Output {
	Hosted::Stage::Cache::Output {
		At:String::from(crate::Build::Driver::CLI::Producer::Tree_Marker::Relative),

		Digest:Hosted::Digest::Bytes::Fn(MarkerValue.as_bytes()),
	}
}

/// Verify the Rest/Tree marker row, marker content and Rest tree existence.
fn Rest_Outputs_Current(
	Outputs:&[Hosted::Stage::Cache::Output],

	Rest_Tree:&Path,

	Marker:&Path,

	MarkerValue:&str,
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	if !Rest_Tree.exists() {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	match std::fs::symlink_metadata(Marker) {
		Ok(Meta) if Meta.is_file() => {},

		Ok(_) => return Hosted::Stage::Cache::Output_State::Changed,

		Err(_) => return Hosted::Stage::Cache::Output_State::Missing,
	}

	match Hosted::Scan::File::Text(Marker) {
		Ok(Text) if &*Text == MarkerValue => {},

		Ok(_) => return Hosted::Stage::Cache::Output_State::Changed,

		Err(_) => return Hosted::Stage::Cache::Output_State::Missing,
	}

	let Expected = Rest_Stage_Output(MarkerValue);

	if Outputs.len() != 1 || Outputs[0].At != Expected.At || Outputs[0].Digest != Expected.Digest {
		return Hosted::Stage::Cache::Output_State::Changed;
	}

	Hosted::Stage::Cache::Output_State::Current
}

/// Decision before running the Rest producer for the marker state.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reuse {
	/// Wind outputs are current and the Rest tree exists: skip both.
	Skip,

	/// Wind outputs are current but the Rest tree is missing: skip Compile_Wind
	/// and run only the Rest producer.
	Produce,

	/// Wind inputs/outputs or the marker changed: run Compile_Wind first.
	Compile,
}

/// Classify the current package state from the marker and Wind output state.
#[cfg(test)]
fn Decide(
	Marker:&Path,

	MarkerValue:&str,

	Wind_Output_Current:bool,

	Rest_Tree:&Path,
) -> Reuse {
	let Matched = Wind_Output_Current
		&& Hosted::Scan::File::Text(Marker).ok().as_deref()
			== Some(MarkerValue);

	if !Matched {
		return Reuse::Compile;
	}

	if Rest_Tree.exists() {
		Reuse::Skip
	} else {
		Reuse::Produce
	}
}

/// Print the Rest/Tree reuse line with both Wind digests.
fn Print_Reuse(
	Product:&str,

	BundleMode:&str,

	WindInputDigest:&str,

	WindOutputDigest:&str,

	RewriteDigest:&str,

	TestIdentity:&str,

	Marker:&Path,
) {
	println!(
		"\nReusing: Rest/Tree for Product={} mode={} wind-input={} wind-output={} rewrite={} test={} (marker {})",
		Product,
		BundleMode,
		WindInputDigest,
		WindOutputDigest,
		RewriteDigest,
		TestIdentity,
		Marker.display()
	);
}

/// The `Rest/Tree` reuse key: product, bundle mode, Wind input and output
/// digests, the Rest rewrite digest and the explicit test-build identity.
fn Marker_Value(
	Product:&str,

	BundleMode:&str,

	WindInputDigest:&str,

	WindOutputDigest:&str,

	RewriteDigest:&str,

	TestIdentity:&str,
) -> String {
	format!(
		"{Product}|{BundleMode}|wind-input={WindInputDigest}|wind-output={WindOutputDigest}|{RewriteDigest}|test={TestIdentity}"
	)
}

#[cfg(test)]
mod Tests {
	use std::{
		path::{Path, PathBuf},
		time::{SystemTime, UNIX_EPOCH},
	};

	use super::{Decide, Marker_Value, Reuse, Rest_Stage_Identity, Rest_Stage_Output, Rest_Outputs_Current};

	struct Temp {
		Path:PathBuf,
	}

	impl Temp {
		fn New(Name:&str) -> Self {
			let Unique = SystemTime::now()
				.duration_since(UNIX_EPOCH)
				.map(|Each| Each.as_nanos())
				.unwrap_or(0);

			let Path = std::env::temp_dir().join(format!(
				"land-wind-reuse-{Name}-{}-{Unique}",
				std::process::id()
			));

			std::fs::create_dir_all(&Path).expect("create temp root");

			Self { Path }
		}

		fn Write(&self, Relative:&str, Bytes:&[u8]) {
			let Full = self.Path.join(Relative);

			if let Some(Parent) = Full.parent() {
				std::fs::create_dir_all(Parent).expect("create fixture parent");
			}

			std::fs::write(&Full, Bytes).expect("write fixture");
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Path); }
	}

	fn Fixture(Name:&str) -> (Temp, PathBuf, PathBuf) {
		let Temp = Temp::New(Name);

		Temp.Write(
			"Element/Wind/Source/Configuration/Route.ts",
			b"export const route = 1;\n",
		);

		Temp.Write(
			"Element/Wind/Source/Service/Generated/IPCStat.ts",
			b"export const ipc = 1;\n",
		);

		Temp.Write("Element/Wind/tsconfig.json", b"{\"compilerOptions\":{}}\n");

		Temp.Write(
			"Element/Wind/package.json",
			b"{\"name\":\"@codeeditorland/wind\"}\n",
		);

		Temp.Write(
			"Element/Wind/Configuration/Route.js",
			b"export const route = 1;\n",
		);

		Temp.Write(
			"Element/Wind/Target/Export.js",
			b"export const wind = 1;\n",
		);

		Temp.Write(
			"Element/Wind/Target/IPC/Channel.js",
			b"export const channel = 1;\n",
		);

		Temp.Write(
			"Element/Wind/Target/IPC/Generated/ChannelEvent.js",
			b"export const event = 1;\n",
		);

		Temp.Write(
			"Element/Rest/Target/Microsoft/VSCode/out/vs/placeholder.js",
			b"workbench();\n",
		);

		let Marker =
			crate::Build::Driver::CLI::Producer::Tree_Marker::Fn(&Temp.Path);

		let Rest_Tree =
			Temp.Path.join("Element/Rest/Target/Microsoft/VSCode/out/vs");

		(Temp, Marker, Rest_Tree)
	}

	fn Marker_For(Root:&Path, TestIdentity:&str) -> String {
		let WindInput =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Input_Digest(Root)
				.expect("wind input digest");

		let WindOutput =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Output_Digest(Root)
				.expect("wind output digest");

		Marker_Value(
			"Full",
			"bundled",
			&WindInput,
			&WindOutput,
			"rewrite",
			TestIdentity,
		)
	}

	#[test]
	fn Marker_Key_Tracks_Test_Identity() {
		let Product = Marker_Value(
			"Full",
			"bundled",
			"wind-input",
			"wind-output",
			"rewrite",
			"product",
		);

		let Test = Marker_Value(
			"Full",
			"bundled",
			"wind-input",
			"wind-output",
			"rewrite",
			"test-abc",
		);

		assert_ne!(Product, Test);

		assert_ne!(
			Test,
			Marker_Value(
				"Full",
				"bundled",
				"wind-input",
				"wind-output",
				"rewrite",
				"test-def",
			)
		);

		assert!(Product.contains("wind-input=wind-input"));

		assert!(Product.contains("wind-output=wind-output"));

		assert!(Product.ends_with("|test=product"));

		assert!(Test.ends_with("|test=test-abc"));
	}

	#[test]
	fn Changed_Wind_Source_Rebuilds_And_Unchanged_Tree_Skips_Compile_Wind() {
		let (Temp, Marker, Rest_Tree) = Fixture("decision");

		let MarkerValue = Marker_For(&Temp.Path, "product");

		std::fs::write(&Marker, &MarkerValue).expect("write marker");

		assert_eq!(
			Decide(&Marker, &MarkerValue, true, &Rest_Tree),
			Reuse::Skip
		);

		// A changed Wind source changes the input digest and forces Compile_Wind.
		Temp.Write(
			"Element/Wind/Source/Configuration/Route.ts",
			b"export const route = 2;\n",
		);

		let Changed_Source = Marker_For(&Temp.Path, "product");

		assert_ne!(Changed_Source, MarkerValue);

		assert_eq!(
			Decide(&Marker, &Changed_Source, true, &Rest_Tree),
			Reuse::Compile
		);

		// The generated IPC intake under Source is part of the input digest.
		let Input_Before =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Input_Digest(&Temp.Path)
				.expect("wind input digest");

		Temp.Write(
			"Element/Wind/Source/Service/Generated/IPCStat.ts",
			b"export const ipc = 2;\n",
		);

		let Input_After =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Input_Digest(&Temp.Path)
				.expect("wind input digest");

		assert_ne!(Input_Before, Input_After);

		// A missing Rest tree still skips Compile_Wind when Wind is current.
		std::fs::remove_dir_all(&Rest_Tree).expect("remove rest tree");

		let Current = Marker_For(&Temp.Path, "product");

		std::fs::write(&Marker, &Current).expect("write current marker");

		assert_eq!(
			Decide(&Marker, &Current, true, &Rest_Tree),
			Reuse::Produce
		);

		// The test identity changes the marker key.
		let Test = Marker_For(&Temp.Path, "test-abc");

		assert_ne!(Test, Current);

		assert_eq!(
			Decide(&Marker, &Test, true, &Rest_Tree),
			Reuse::Compile
		);
	}

	#[test]
	fn Missing_Wind_Outputs_Refuse_Reuse_And_Nested_Ipc_Is_Digested() {
		let (Temp, Marker, Rest_Tree) = Fixture("outputs");

		let MarkerValue = Marker_For(&Temp.Path, "product");

		std::fs::write(&Marker, &MarkerValue).expect("write marker");

		assert_eq!(
			Decide(&Marker, &MarkerValue, true, &Rest_Tree),
			Reuse::Skip
		);

		let Ipc_Before =
			crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn(&Temp.Path)
				.expect("wind IPC digest");

		let Output_Before =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Output_Digest(&Temp.Path)
				.expect("wind output digest");

		Temp.Write(
			"Element/Wind/Target/IPC/Generated/ChannelEvent.js",
			b"export const event = 2;\n",
		);

		let Ipc_After =
			crate::Build::Driver::CLI::Compile::Wind_IPC_Digest::Fn(&Temp.Path)
				.expect("wind IPC digest");

		let Output_After =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Output_Digest(&Temp.Path)
				.expect("wind output digest");

		assert_ne!(Ipc_Before, Ipc_After);

		assert_ne!(Output_Before, Output_After);

		let Changed_Output = Marker_For(&Temp.Path, "product");

		assert_ne!(Changed_Output, MarkerValue);

		assert_eq!(
			Decide(&Marker, &Changed_Output, true, &Rest_Tree),
			Reuse::Compile
		);

		std::fs::remove_dir_all(Temp.Path.join("Element/Wind/Target/IPC"))
			.expect("remove IPC output");

		assert!(
			crate::Build::Driver::CLI::Compile::Compile_Wind::Output_Digest(&Temp.Path)
				.is_err()
		);

		assert_eq!(
			Decide(&Marker, &MarkerValue, false, &Rest_Tree),
			Reuse::Compile
		);
	}

	#[test]
	fn Wind_Stage_Cache_Skips_Compile_And_Invalidates_On_Input_Output_Change() {
		if !Hosted::Cache::Enabled::Fn() {
			return;
		}

		let (Temp, _, _) = Fixture("wind-stage");

		let Root = &Temp.Path;

		let Environment:bbtree::unsync::BBTreeMap<String, String> =
			bbtree::unsync::BBTreeMap::new();

		let Input =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Input_Digest(Root)
				.expect("wind input digest");

		let Identity = crate::Build::Driver::CLI::Compile::Compile_Wind::Identity(
			Root, &Environment, false, &Input, "rewrite",
		)
		.expect("wind identity");

		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		let Fingerprint =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Fingerprint_Of(Root)
				.expect("wind fingerprint");

		let Outputs = Fingerprint.Rows();

		let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

		let Marker = Hosted::Stage::Cache::Marker::New(
			"Maintain.Wind.Compile",
			&Identity,
			&Output_Digest,
			Outputs,
		);

		assert!(Hosted::Stage::Cache::Record(
			&Manager, Root, &Identity, &Marker,
		));

		let Captured:std::cell::RefCell<Option<crate::Build::Driver::CLI::Compile::Compile_Wind::Fingerprint>> =
			std::cell::RefCell::new(None);

		let Hit = Hosted::Stage::Cache::Probe(
			&Manager,
			&Identity,
			|Rows| {
				crate::Build::Driver::CLI::Compile::Compile_Wind::Outputs_Current(Root, Rows, &Captured)
			},
		);

		assert!(Hit.Is_Hit());

		assert!(Captured.borrow().is_some());

		// Changed Wind output bytes are detected against the recorded rows.
		Temp.Write(
			"Element/Wind/Target/IPC/Generated/ChannelEvent.js",
			b"export const event = 2;\n",
		);

		let Changed = Hosted::Stage::Cache::Probe(
			&Manager,
			&Identity,
			|Rows| {
				crate::Build::Driver::CLI::Compile::Compile_Wind::Outputs_Current(Root, Rows, &Captured)
			},
		);

		assert_eq!(
			(Changed.Cache(), Changed.Why()),
			(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Output_Changed,
			)
		);

		// A verified restore repairs the changed output from the cache objects.
		let Restored = Hosted::Stage::Cache::Probe_Restore(
			&Manager,
			Root,
			&Identity,
			|Rows| {
				crate::Build::Driver::CLI::Compile::Compile_Wind::Outputs_Current(Root, Rows, &Captured)
			},
		);

		assert!(Restored.Is_Hit());

		assert_eq!(
			std::fs::read(
				Temp.Path.join("Element/Wind/Target/IPC/Generated/ChannelEvent.js")
			)
			.expect("restored wind output"),
			b"export const event = 1;\n"
		);

		// A changed Wind input changes the stage identity (Input_Changed).
		Temp.Write(
			"Element/Wind/Source/Configuration/Route.ts",
			b"export const route = 2;\n",
		);

		let Changed_Input =
			crate::Build::Driver::CLI::Compile::Compile_Wind::Input_Digest(Root)
				.expect("wind input digest");

		let Changed_Identity = crate::Build::Driver::CLI::Compile::Compile_Wind::Identity(
			Root, &Environment, false, &Changed_Input, "rewrite",
		)
		.expect("wind identity");

		let Stale = Hosted::Stage::Cache::Probe(
			&Manager,
			&Changed_Identity,
			|Rows| {
				crate::Build::Driver::CLI::Compile::Compile_Wind::Outputs_Current(Root, Rows, &Captured)
			},
		);

		assert_eq!(
			(Stale.Cache(), Stale.Why()),
			(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
			)
		);
	}

	#[test]
	fn Rest_Stage_Cache_Skips_Producer_And_Invalidates_On_Marker_Or_Tree() {
		if !Hosted::Cache::Enabled::Fn() {
			return;
		}

		let (Temp, Marker, Rest_Tree) = Fixture("rest-stage");

		let Root = &Temp.Path;

		let Environment:bbtree::unsync::BBTreeMap<String, String> =
			bbtree::unsync::BBTreeMap::new();

		let MarkerValue = Marker_For(Root, "product");

		std::fs::write(&Marker, &MarkerValue).expect("write marker");

		let Identity = Rest_Stage_Identity(
			Root,
			"Full",
			"bundled",
			"product",
			"wind-input",
			"wind-output",
			"rewrite",
			&Environment,
		)
		.expect("rest identity");

		let Manager = Hosted::Stage::Cache::Manager_Of(Root);

		let Outputs = vec![Rest_Stage_Output(&MarkerValue)];

		let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

		let Entry = Hosted::Stage::Cache::Marker::New(
			"Maintain.Rest.Tree",
			&Identity,
			&Output_Digest,
			Outputs,
		);

		assert!(Hosted::Stage::Cache::Record(
			&Manager, Root, &Identity, &Entry,
		));

		let Hit = Hosted::Stage::Cache::Probe(
			&Manager,
			&Identity,
			|Rows| {
				super::Rest_Outputs_Current(Rows, &Rest_Tree, &Marker, &MarkerValue)
			},
		);

		assert!(Hit.Is_Hit());

		// A missing Rest tree is refused (Output_Missing).
		std::fs::remove_dir_all(&Rest_Tree).expect("remove rest tree");

		let Missing = Hosted::Stage::Cache::Probe(
			&Manager,
			&Identity,
			|Rows| {
				super::Rest_Outputs_Current(Rows, &Rest_Tree, &Marker, &MarkerValue)
			},
		);

		assert_eq!(
			(Missing.Cache(), Missing.Why()),
			(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Output_Missing,
			)
		);

		// A changed marker value changes the stage identity (Input_Changed).
		let Changed_Identity = Rest_Stage_Identity(
			Root,
			"Full",
			"bundled",
			"product",
			"wind-input",
			"wind-output-changed",
			"rewrite",
			&Environment,
		)
		.expect("rest identity");

		let Stale = Hosted::Stage::Cache::Probe(
			&Manager,
			&Changed_Identity,
			|Rows| {
				super::Rest_Outputs_Current(Rows, &Rest_Tree, &Marker, &MarkerValue)
			},
		);

		assert_eq!(
			(Stale.Cache(), Stale.Why()),
			(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Input_Changed,
			)
		);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;
use colored::Colorize;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Command::Stream;

use crate::{
	Build::Driver::CLI::{
		Compile::{
			Collect_Rewrite_Sources::Fn as Collect_Rewrite_Sources,
			Compile_Cocoon::Fn as Compile_Cocoon,
			Compile_Wind::{
				Fingerprint as Wind_Fingerprint,
				Fingerprint_Of as Wind_Fingerprint_Of,
				Fn as Compile_Wind,
				Identity as Wind_Stage_Identity,
				Input_Digest as Wind_Input_Digest,
				Outputs_Current as Wind_Outputs_Current,
			},
			Rest_Rewrite_Digest::Fn as Rest_Rewrite_Digest,
			Wind_IPC_Digest::Fn as Wind_IPC_Digest,
		},
		Environment::{
			Featureless_Defaults::Fn as Featureless_Defaults,
			Prepare_Embedded_Frontend::Fn as Prepare_Embedded_Frontend,
			Publish_Environment::Fn as Publish_Environment,
			Relevant::Fn as Relevant,
			Web::Fn as Web,
		},
		Producer::Rest_Producer::Struct as Rest_Producer,
		Resolve::{
			Build::Fn as Build,
			Dispatch::Fn as Dispatch,
			Route_Profiles::Fn as Route_Profiles,
			Route_Show::Fn as Route_Show,
			VariantBuild::Fn as VariantBuild,
		},
		Size::{Dir_Bytes::Fn as Dir_Bytes, Size::Fn as Size},
		Stage::{
			Execute::Fn as Execute,
			Server::Fn as Server,
			Stage_Sidecar::Fn as Stage_Sidecar,
			TauriConfigOverride::Fn as TauriConfigOverride,
		},
	},
	CLI::Build::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use self::Fn as Prepare;
