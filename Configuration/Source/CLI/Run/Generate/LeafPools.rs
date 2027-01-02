//! # CLI::Run::Generate::LeafPools: derive or check embed/install leaf lists from SourceInventory facts
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `LeafPools` verb. Derives one fresh
//!   SourceInventory snapshot through
//!   `Derivation::SourceInventory::Query::Snapshot`, selects the sorted leaf
//!   paths with `Query::Leaves_Under(Source_Prefix, Source_Extensions)`, and
//!   renders them through `Render::Fn`.
//! - With `--Check`, compares the rendered text byte-for-byte with the
//!   generated file and refuses a stale or unreadable output naming the
//!   regeneration command; writes nothing.
//! - Otherwise writes only when bytes differ through
//!   `Hosted::File::Writes::WriteChangedBytes` and prints the changed-artifact count.
//! - `MUST` keep leaf selection in the SourceInventory query and Rust emission in
//!   `Render::Fn` / `Render::Inline`; this handler only maps the verb, check and
//!   write stage across the Gallery and Inline generated outputs.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the generator row is `Maintain.LeafPools`
//!   in `GeneratorRegistry`.

pub mod Render;

/// Derive or check the generated embed/install leaf lists.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let _Read_Only = Check.then(::Facts::Read_Only::Enter);

	let Snapshot = crate::Derivation::SourceInventory::Query::Snapshot(&LandRoot)
		.map_err(|Why| Refused(format!("leaf pools: {Why}")))?;

	let Leaves = crate::Derivation::SourceInventory::Query::Leaves_Under(
		&Snapshot,
		Render::Source_Prefix,
		Render::Source_Extensions,
	);

	let Text = Render::Fn(&Leaves).map_err(Refused)?;

	let Inline_Leaves = crate::Derivation::SourceInventory::Query::Leaves_Under(&Snapshot, Render::Inline_Source_Prefix, Render::Inline_Source_Extensions);

	let mut Outputs: Vec<(&'static str, String)> = vec![(Render::Output, Text)];

	Outputs.extend(Render::Inline(&Inline_Leaves).map_err(Refused)?);

	if Check {
		for (Path, Text) in &Outputs {
			let At = LandRoot.join(*Path);

			let Existing = std::fs::read_to_string(&At).map_err(|Why| Refused(format!("leaf pools: {Path}: {Why}")))?;

			if Existing != Text.as_str() {
				return Err(Refused(format!("leaf pools: {Path} is stale; regenerate with `cargo run -q -p Maintain -- LeafPools`")));
			}
		}

		println!("leaf pools: current");

		return Ok(());
	}

	let mut Count = 0usize;

	for (Path, Text) in &Outputs {
		let At = LandRoot.join(Path);

		let Changed = Hosted::File::Writes::WriteChangedBytes::Fn(&At, Text.as_bytes()).map_err(|Why| Refused(format!("leaf pools: {Path}: {Why}")))?;

		if Changed {
			Count += 1;
		}
	}

	println!("leaf pools: {Count} artifact(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Generator::Runtime::Error::RuntimeErrorEnum::Refused;
use ::Runtime::Root;
