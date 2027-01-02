//! # CodegenSync::Sync::Registry::Carrier::Fn: render the twelve Rust carrier projections
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Output::CarrierOutputRow>`: read the canonical
//!   `Common::IPC::Descriptor::Table::{Channels,Events,Routes,Commands}` rows
//!   once, splice them into the checked-in carrier shells (`Channel.rs` 597,
//!   `SkyEvent.rs` 172, `Priority.rs` High/Low arms, seven
//!   `Channel/Route/*.rs` const arrays and the Mountain
//!   `CommandDescriptor/{FileRows,DomainRows}.rs` 12/158 whole projections in
//!   ascending wire order), stamp the producer banner once and return the
//!   twelve `Artefact`s.
//! - `MUST` keep every authored byte outside the generated rows and every
//!   generated row's byte shape and order unchanged (mechanism: `Text::Splice`
//!   and the per-leaf renderers).
//! - `MUST` refuse an empty Descriptor view, naming the destination.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.
//!
//! ## Limits
//!
//! - Carries no Descriptor facts of its own; it only assembles the rendered
//!   rows into the carrier shells.

/// Render all twelve carrier artefacts from the Descriptor rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a carrier shell cannot be read, its generated
/// marker or rows end is missing, a Descriptor view is empty, or a command row
/// carries no `CommandSpec`.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<super::Output::CarrierOutputRow> {
	let Channels = Common::IPC::Descriptor::Table::Channels();

	let Events = Common::IPC::Descriptor::Table::Events();

	let Routes = Common::IPC::Descriptor::Table::Routes();

	let Commands = Common::IPC::Descriptor::Table::Commands();

	if Channels.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"{}: no channel rows found",
			super::Constants::Channel_Destination
		)));
	}

	if Events.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"{}: no sky event rows found",
			super::Constants::SkyEvent_Destination
		)));
	}

	if Routes.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"{}: no route rows found",
			super::Constants::Alias_Destination
		)));
	}

	if Commands.is_empty() {
		return Err(RuntimeErrorEnum::Manifest(format!(
			"{}: no command rows found",
			super::Constants::FileRows_Destination
		)));
	}

	let Channel_Rows = super::Channel::Fn(&Channels);

	let SkyEvent_Rows = super::SkyEvent::Fn(&Events);

	let Priority_Rows = super::Priority::Fn(&Channels);

	let Alias_Rows = super::Route::Fn(&Routes, "Alias")?;

	let Predicate_Rows = super::Route::Fn(&Routes, "Predicate")?;

	let Tier_Rows = super::Route::Fn(&Routes, "Tier")?;

	let Swallow_Rows = super::Route::Fn(&Routes, "Swallow")?;

	let StockChannel_Rows = super::Route::Fn(&Routes, "StockChannel")?;

	let DisabledWire_Rows = super::Route::Fn(&Routes, "DisabledWire")?;

	let Pinned_Rows = super::Route::Fn(&Routes, "Pinned")?;

	let FileRows_Rows = super::Commands::Fn(&Commands, true)?;

	let DomainRows_Rows = super::Commands::Fn(&Commands, false)?;

	Ok(super::Output::CarrierOutputRow {
		Channel: Render(
			LandRoot,
			super::Constants::Channel_Destination,
			super::Constants::Channel_Marker,
			"",
			"}",
			&Channel_Rows,
		)?,

		SkyEvent: Render(
			LandRoot,
			super::Constants::SkyEvent_Destination,
			super::Constants::SkyEvent_Marker,
			"",
			"}",
			&SkyEvent_Rows,
		)?,

		Priority: Render(
			LandRoot,
			super::Constants::Priority_Destination,
			super::Constants::Priority_Marker,
			"",
			"\t\t_ => Lane::Normal,",
			&Priority_Rows,
		)?,

		Alias: Render(
			LandRoot,
			super::Constants::Alias_Destination,
			super::Constants::Route_Marker,
			"= &[\n",
			"];",
			&Alias_Rows,
		)?,

		Predicate: Render(
			LandRoot,
			super::Constants::Predicate_Destination,
			super::Constants::Route_Marker,
			"= &[\n",
			"];",
			&Predicate_Rows,
		)?,

		Tier: Render(
			LandRoot,
			super::Constants::Tier_Destination,
			super::Constants::Route_Marker,
			"= &[\n",
			"];",
			&Tier_Rows,
		)?,

		Swallow: Render(
			LandRoot,
			super::Constants::Swallow_Destination,
			super::Constants::Route_Marker,
			"= &[\n",
			"];",
			&Swallow_Rows,
		)?,

		StockChannel: Render(
			LandRoot,
			super::Constants::StockChannel_Destination,
			super::Constants::Route_Marker,
			"= &[\n",
			"];",
			&StockChannel_Rows,
		)?,

		DisabledWire: Render(
			LandRoot,
			super::Constants::DisabledWire_Destination,
			super::Constants::Route_Marker,
			"= &[\n",
			"];",
			&DisabledWire_Rows,
		)?,

		Pinned: Render(
			LandRoot,
			super::Constants::Pinned_Destination,
			super::Constants::Route_Marker,
			"= &[\n",
			"];",
			&Pinned_Rows,
		)?,

		FileRows: Render(
			LandRoot,
			super::Constants::FileRows_Destination,
			super::Constants::Commands_Marker,
			"",
			"];",
			&FileRows_Rows,
		)?,

		DomainRows: Render(
			LandRoot,
			super::Constants::DomainRows_Destination,
			super::Constants::Commands_Marker,
			"",
			"];",
			&DomainRows_Rows,
		)?,
	})
}

/// Splice `Rows` into one carrier shell, stamp the producer banner and return
/// the artefact without writing.
fn Render(
	LandRoot: &Path,

	Relative: &str,

	Marker: &str,

	Head: &str,

	End: &str,

	Rows: &str,
) -> ErrorResultType<Artefact::SyncArtefact> {
	let At = LandRoot.join(Relative);

	let Shell = crate::Sync::Read::Fn(&At)?;

	let Spliced =
		super::Text::Splice(Relative, &Shell, Marker, Head, End, Rows)?;

	let Text = super::Text::Stamp(&Spliced, super::Constants::Producer);

	Ok(Artefact::SyncArtefact { Path: At, Text })
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	Result::ErrorResultType, RuntimeErrorEnum,
};

use crate::Sync::Artefact;
