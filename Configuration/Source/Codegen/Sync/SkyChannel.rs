//! # Codegen::Sync::SkyChannel: the Sky channel mirror from Derive::SkyChannel
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Output>`: read the `DefineSkyEvents!` table
//!   for the variant-to-wire map, scan the Mountain and Vine Rust call sites
//!   through `Derive::SkyChannel::Extract::Rust` with that table, scan the Sky
//!   TypeScript uses through `Derive::SkyChannel::Extract::TypeScript`, join
//!   them with `Derive::SkyChannel::Extract::Join`, and render
//!   `SkyChannels.ts`.
//! - `Warn(Found:&[Channel::Struct])`: print every channel with an emitter and
//!   no listener, or a listener and no emitter, without dropping it.
//! - `MUST` every channel name come from parsed syntax or the event table,
//!   never from a regex over the file text (mechanism: the two extract calls).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Does not prove a call site runs in the selected entry; a syntactic use is
//!   the evidence it records.
//! - Does not validate the TypeScript beyond `Codegen::Table::Validate`.
//!
//! Because: both sides of a channel are derived from their own syntax, so the
//! build can render the mirror without a human running a generator.

use std::path::{Path, PathBuf};

use crate::{
	Derive::SkyChannel::Project::{Channel, Emit, Listen},
	Runtime::Error::{Enum, Result::Type},
};

/// The Mountain source tree the channel scan reads.
const Mountain:&str = "Element/Mountain/Configuration/Source";

/// The Vine source tree the channel scan reads.
const Vine:&str = "Element/Vine/Configuration/Source";

/// The Sky source tree the channel scan reads.
const Sky:&str = "Element/Sky/Source";

/// The generated Sky channel mirror.
const Destination:&str = "Element/Sky/Source/Function/Generated/SkyChannels.ts";

/// The rendered mirror and the channel rows the warning pass prints.
pub struct Output {
	/// The rendered `SkyChannels.ts` artefact.
	pub Plan:super::Artefact,

	/// The joined channel rows, in wire-name order.
	pub Channels:Vec<Channel::Struct>,
}

/// Render the Sky channel mirror and return the channel rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a source cannot be read or parsed, the event
/// table is empty, or the rendered TypeScript does not parse.
pub fn Fn(LandRoot:&Path) -> Type<Output> {
	// The listener scan matches the TypeScript property the code writes, so
	// resolve `SkyEvent.<Variant>` through the mirror's spelling; the Rust
	// scan resolves `SkyEvent::Enum::<Variant>` through the raw variant names.
	let Spelled = super::SkyEvent::Spelled(LandRoot)?;

	let Raw = super::SkyEvent::Raw(LandRoot)?;

	let MountainPaths = {
		let mut Paths = super::Walk::Fn(&LandRoot.join(Mountain));

		Paths.extend(super::Walk::Fn(&LandRoot.join(Vine)));

		Paths
	};

	// Each file is read and scanned on the pool; the per-file captures are
	// merged below in walk order, so each channel's emitter list keeps the
	// order the sequential scan produced.
	let MountainFound:Vec<Vec<Emit::Struct>> = crate::Runtime::Pool::Fn(
		&MountainPaths,
		|At:&PathBuf| -> Type<Vec<Emit::Struct>> {
			if !matches!(
				Eliminate::Language::Of(At),
				Some(Eliminate::Language::Enum::Rust)
			) {
				return Ok(Vec::new());
			}

			crate::Derive::SkyChannel::Extract::Rust(
				&super::Read::Fn(At)?,
				&super::Relative::Fn(LandRoot, At),
				&Raw,
			)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))
		},
	)?;

	let SkyPaths = super::Walk::Fn(&LandRoot.join(Sky));

	let SkyFound:Vec<Vec<Listen::Struct>> = crate::Runtime::Pool::Fn(
		&SkyPaths,
		move |At:&PathBuf| -> Type<Vec<Listen::Struct>> {
			match At.extension().and_then(|Each| Each.to_str()) {
				Some("ts") | Some("tsx") => {},

				_ => return Ok(Vec::new()),
			}

			crate::Derive::SkyChannel::Extract::TypeScript(
				&super::Read::Fn(At)?,
				&super::Relative::Fn(LandRoot, At),
				&Spelled,
			)
			.map_err(|Each| Enum::Manifest(Each.join("; ")))
		},
	)?;

	let Emits:Vec<Emit::Struct> = MountainFound.into_iter().flatten().collect();

	let Listens:Vec<Listen::Struct> = SkyFound.into_iter().flatten().collect();

	let Channels = crate::Derive::SkyChannel::Extract::Join(&Emits, &Listens);

	let Rendered = Render(&Channels)?;

	Ok(Output {
		Plan:super::Artefact { Path:LandRoot.join(Destination), Text:Rendered },

		Channels,
	})
}

/// Render the Sky channel mirror as TypeScript.
fn Render(Found:&[Channel::Struct]) -> Type<String> {
	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Comment(
		"Mirror of every `Mountain.emit(\"sky://...\")` call site, plus",
	));

	Out.Line(&Hosted::TS::Comment(
		"whether Sky has a listener installed for it.",
	));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export("type SkyChannelName ="));

	match Found.is_empty() {
		true => {
			Out.Line("\t| string;");
		},

		false => {
			for Each in Found {
				Out.Line(&format!("\t| {}", Hosted::TS::Quote(&Each.Name)));
			}

			Out.Line(";");
		},
	}

	Out.Line(&Hosted::TS::Blank());

	let RowType = Hosted::TS::TypeLiteral(&[
		Hosted::TS::Field("Name", "SkyChannelName", false),
		Hosted::TS::Field("EmittedFrom", "ReadonlyArray<string>", false),
		Hosted::TS::Field("ListenedFromSky", "boolean", false),
	]);

	let Text =
		Tabular::JSON::Tabbed(Found).map_err(|Cause| Enum::Manifest(Cause))?;

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"SkyChannels",
		Some(&format!("ReadonlyArray<{RowType}>")),
		&format!("{Text} as const"),
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"SkyChannelCount",
		None,
		&Found.len().to_string(),
	)));

	let Rendered = Out.Finish();

	super::super::Table::Validate("SkyChannels", &Rendered)
}

/// Print the channels one side uses without the other.
pub fn Warn(Found:&[Channel::Struct]) {
	let EmitterOnly:Vec<&Channel::Struct> = Found
		.iter()
		.filter(|Each| !Each.EmittedFrom.is_empty() && !Each.ListenedFromSky)
		.collect();

	let ListenerOnly:Vec<&Channel::Struct> = Found
		.iter()
		.filter(|Each| Each.EmittedFrom.is_empty() && Each.ListenedFromSky)
		.collect();

	if !EmitterOnly.is_empty() {
		println!(
			"codegen\twarn\t{} sky:// channels have emitters but no Sky \
			 listener:",
			EmitterOnly.len()
		);

		for Each in EmitterOnly {
			println!(
				"  - {} (emitted from {} site(s))",
				Each.Name,
				Each.EmittedFrom.len()
			);
		}
	}

	if !ListenerOnly.is_empty() {
		println!(
			concat!(
				"codegen\twarn\t{} sky:// channels have Sky listeners ",
				"but no Mountain emitter:"
			),
			ListenerOnly.len()
		);

		for Each in ListenerOnly {
			println!("  - {}", Each.Name);
		}
	}
}
