//! # DeriveChannel::Channel::Route: render the channel route metadata mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<Artefact>`: read the `Route::Alias`,
//!   `Route::Predicate`, `Route::Tier` and `Route::Swallow` rows from
//!   `Common::IPC::Descriptor::Table::Routes()` (the one canonical owner),
//!   render `ChannelRouteMap.ts` and return its path and text.
//! - `MUST` sort the alias rows by channel, the predicate rows by prefix, the
//!   tier rows by prefix and the swallow rows by channel, so the mirror is
//!   independent of declaration order.
//! - `MUST` render through the sibling `ChannelRouteMap.ts` skeleton and the
//!   `Syntactic::TypeScript::Machine`; the alias and tier declarations are
//!   `Model::Value::Enum::Object_Spaced`, the predicate list and swallow rows
//!   are `Model::Value::Enum::Array_Inline` of `InlineArray`, patched at their
//!   OXC spans.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.
//!
//! ## Limits
//!
//! - Does not resolve a channel prefix to a wire; Wind's `ChannelRoute.ts` owns
//!   that.
//! - Does not type-check the rendered TypeScript; the shared write stage gates
//!   each changed `.ts` output once at its real path.

/// One rendered channel route mirror before the write decision.
#[derive(Debug, Clone)]
pub struct Artefact {
	/// The destination the generator would write.
	pub Path: PathBuf,

	/// The rendered text, before inlining and provenance stamping.
	pub Text: String,
}

/// Source, destination and template constants of the channel route mirror.
pub mod Constants {
	/// The single source of truth for the Wind <-> Mountain IPC channel
	/// registry.
	pub mod Source {
		/// The single source of truth for the Wind <-> Mountain IPC channel
		/// registry.
		pub const Const:&str = ::DeriveImplementation::Implementation::Path::Common::Channel::Const;
	}

	/// The generated TypeScript mirror of the channel route metadata.
	pub mod Destination {
		/// The generated TypeScript mirror of the channel route metadata.
		pub const Const: &str = "Element/Wind/Source/IPC/ChannelRouteMap.ts";
	}

	/// The compiled `ChannelRouteMap.ts` template.
	pub mod Template {
		/// Compiled `ChannelRouteMap.ts` template (build time).
		pub const Const: &str =
			Compile::Template!("Source/Sync/ChannelRouteMap.ts");
	}

	/// Tracks the TypeScript template so cargo rebuilds when it changes.
	pub mod TemplateSource {
		/// Tracks the TypeScript template so cargo rebuilds when it changes.
		pub const Const: &str = include_str!("../Sync/ChannelRouteMap.ts");
	}
}

/// Render the channel route metadata mirror as TypeScript.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the Descriptor route view is missing a row
/// family or the rendered TypeScript does not parse.
pub fn Fn(LandRoot: &Path) -> ErrorResultType<Artefact> {
	let mut Aliases: Vec<crate::Channel::Project::Alias::ProjectAlias> =
		Vec::new();

	let mut Predicates: Vec<
		crate::Channel::Project::Predicate::ProjectPredicateRow,
	> = Vec::new();

	let mut Tiers: Vec<crate::Channel::Project::Tier::ProjectTier> =
		Vec::new();

	let mut Swallows: Vec<crate::Channel::Project::Swallow::ProjectSwallow> =
		Vec::new();

	for Each in Common::IPC::Descriptor::Table::Routes() {
		match Each.Route {
			Some(Common::IPC::Descriptor::Route::Alias {
				Channel,
				Prefix,
			}) => {
				Aliases.push(crate::Channel::Project::Alias::ProjectAlias {
					Channel: Channel.to_string(),

					Prefix: Prefix.to_string(),
				});
			},

			Some(Common::IPC::Descriptor::Route::Predicate { Prefix }) => {
				Predicates.push(
					crate::Channel::Project::Predicate::ProjectPredicateRow {
						Prefix: Prefix.to_string(),
					},
				);
			},

			Some(Common::IPC::Descriptor::Route::Tier {
				Prefix,
				Capability,
			}) => {
				Tiers.push(crate::Channel::Project::Tier::ProjectTier {
					Prefix: Prefix.to_string(),

					Capability: Capability.to_string(),
				});
			},

			Some(Common::IPC::Descriptor::Route::Swallow {
				Channel,
				Kind,
				Owner,
			}) => {
				Swallows.push(
					crate::Channel::Project::Swallow::ProjectSwallow {
						Channel: Channel.to_string(),

						Kind: Kind.to_string(),

						Owner: Owner.to_string(),
					},
				);
			},

			_ => {},
		}
	}

	if Aliases.is_empty()
		|| Predicates.is_empty()
		|| Tiers.is_empty()
		|| Swallows.is_empty()
	{
		return Err(RuntimeErrorEnum::Manifest(format!(
			"Common::IPC::Descriptor::Table::Routes(): no route metadata rows found"
		)));
	}

	Ok(Artefact {
		Path: LandRoot.join(Constants::Destination::Const),
		Text: Render(&Aliases, &Predicates, &Tiers, &Swallows)?,
	})
}

fn Render(
	Aliases: &[crate::Channel::Project::Alias::ProjectAlias],

	Predicates: &[crate::Channel::Project::Predicate::ProjectPredicateRow],

	Tiers: &[crate::Channel::Project::Tier::ProjectTier],

	Swallows: &[crate::Channel::Project::Swallow::ProjectSwallow],
) -> ErrorResultType<String> {
	let mut Sorted_Aliases: Vec<&crate::Channel::Project::Alias::ProjectAlias> =
		Aliases.iter().collect();

	Sorted_Aliases.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let Alias_Members: Vec<(String, Value)> = Sorted_Aliases
		.iter()
		.map(|Each| (Each.Channel.clone(), Value::String(Each.Prefix.clone())))
		.collect();

	let mut Sorted_Predicates: Vec<
		&crate::Channel::Project::Predicate::ProjectPredicateRow,
	> = Predicates.iter().collect();

	Sorted_Predicates.sort_by(|Left, Right| Left.Prefix.cmp(&Right.Prefix));

	let Prefix_Items: Vec<Value> = Sorted_Predicates
		.iter()
		.map(|Each| Value::String(Each.Prefix.clone()))
		.collect();

	let mut Sorted_Tiers: Vec<&crate::Channel::Project::Tier::ProjectTier> =
		Tiers.iter().collect();

	Sorted_Tiers.sort_by(|Left, Right| Left.Prefix.cmp(&Right.Prefix));

	let Tier_Members: Vec<(String, Value)> = Sorted_Tiers
		.iter()
		.map(|Each| {
			(Each.Prefix.clone(), Value::String(Each.Capability.clone()))
		})
		.collect();

	let mut Sorted_Swallows: Vec<
		&crate::Channel::Project::Swallow::ProjectSwallow,
	> = Swallows.iter().collect();

	Sorted_Swallows.sort_by(|Left, Right| Left.Channel.cmp(&Right.Channel));

	let Swallow_Items: Vec<Value> = Sorted_Swallows
		.iter()
		.map(|Each| {
			Value::InlineArray(vec![
				Value::String(Each.Channel.clone()),
				Value::String(Each.Kind.clone()),
				Value::String(Each.Owner.clone()),
			])
		})
		.collect();

	let Patches: Vec<(String, Value)> = vec![
		("ChannelRouteAlias".to_string(), Value::Object_Spaced(Alias_Members)),
		(
			"RoutePredicatePrefixes".to_string(),
			Value::Array_Inline(Prefix_Items),
		),
		("ChannelRouteTier".to_string(), Value::Object_Spaced(Tier_Members)),
		("ChannelRouteSwallow".to_string(), Value::Array_Inline(Swallow_Items)),
	];

	let Skeleton = Constants::Template::Const
		.replace("__SOURCE__", Constants::Source::Const);

	let Rendered = Render::Fn(&Skeleton, &Patches).map_err(|Each| {
		RuntimeErrorEnum::Manifest(format!("ChannelRouteMap: {Each}"))
	})?;

	Ok(Rendered)
}

/// Validates one Artefact row: Text is required.
pub fn Validate_Artefact(Body: &Artefact) -> Result<(), String> {
	if Body.Text.trim().is_empty() {
		return Err(String::from("DeriveChannelArtefact: Text is required"));
	}

	Ok(())
}

// Canonical DeriveChannelArtefact Container kind (`Body = Artefact`).
Carrier::Define_Container_Kind!(
	ArtefactKind,
	"DeriveChannelArtefact",
	Artefact,
	Columns = ["Path", "Text"],
	Validate = Validate_Artefact
);

/// Canonical Container row for one Artefact.
pub type ArtefactContainer = Carrier::Row<ArtefactKind>;

impl Artefact {
	/// Wraps this Artefact row as one canonical Container row.
	pub fn As_Container(&self) -> ArtefactContainer {
		ArtefactContainer::From_Body(
			format!("DeriveChannelArtefact:{}", self.Text),
			self.clone(),
		)
	}
}

use std::path::{Path, PathBuf};

use Syntactic::TypeScript::{
	Machine::Entry::Render,
	Model::Value::ModelValueEnum as Value,
};
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
