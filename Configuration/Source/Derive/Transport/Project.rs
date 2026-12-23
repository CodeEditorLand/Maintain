//! # Derive::Transport::Project: the derived transport manifest rows
//!
//! ## Contract
//!
//! - `Model`: the derived manifest (`Entries`, `Channels`) and the classified
//!   source rows (`Classified`) that are not manifest rows; every row reuses
//!   the `Common::Transport::Manifest::Entry` types, never a parallel row type.
//! - `Classified`: one source row that is not a manifest row, carrying its
//!   source table (`EffectClaim`, `WaterRPC`, `WaterRoute`, `ChannelServer`,
//!   `RestChannel`, `Proxy`, `Surface`, `Command`, `MainContext`,
//!   `ChannelStub`), its source id and why it is not a manifest row.
//! - `ClaimNames(Entries, Channels) -> BTreeSet<String>`: the transport-name
//!   index an effect claim resolves against: handler wires, shape names,
//!   channel ids, channel methods, channel events and handler functions,
//!   normalised (leading `$` dropped, lowercased) with the last `:`/`.` segment
//!   and the `$` tail also indexed.
//! - `ClaimMatches(Method, Names) -> bool`: whether one claim method resolves
//!   against the index; `ClaimFor(Entry, Claims)` picks the first sorted claim
//!   that matches the entry's handler wire or shape name.
//! - `MUST` keep every derived row owned: the model holds no borrow from a
//!   parsed source or the fact tree (mechanism: owned `String`/`Vec` rows).
//!
//! ## Limits
//!
//! - A claim is a routing pattern, not a transport row: a `Prefix`, `Suffix` or
//!   `Gate` claim cannot name one wire and is classified by kind.
//! - `ClaimMatches` folds case, a leading `$` and the last segment only; it
//!   does not evaluate a claim's own predicate.

use std::collections::BTreeSet;

use Common::Transport::Manifest::Entry::{Channel, EffectClaimRef, Entry};

/// One source row that is not a manifest row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Classified {
	/// The source table that owns the row.
	pub Source:String,

	/// The source row identifier.
	pub ID:String,

	/// Why the row is not a manifest row.
	pub Reason:String,
}

/// The derived transport manifest.
#[derive(Debug, Clone)]
pub struct Model {
	/// Every manifest entry row, in declaration order.
	pub Entries:Vec<Entry>,

	/// Every manifest channel row, in declaration order.
	pub Channels:Vec<Channel>,

	/// Every source row that is not a manifest row, sorted by source then id.
	pub Classified:Vec<Classified>,
}

/// The normalised spelling of one transport name: a leading `$` dropped and
/// the value lowercased.
pub fn Normalise(Value:&str) -> String {
	Value.trim_start_matches('$').to_lowercase()
}

/// The last `:` or `.` segment of a normalised name.
fn LastSegment(Value:&str) -> &str {
	Value.rsplit([':', '.']).next().unwrap_or(Value)
}

/// Index one value under its full, last-segment and `$`-tail spellings.
fn Add(Names:&mut BTreeSet<String>, Value:&str) {
	let Normal = Normalise(Value);

	if Normal.is_empty() {
		return;
	}

	Names.insert(Normal.clone());

	let Segment = LastSegment(&Normal);

	if !Segment.is_empty() {
		Names.insert(Segment.to_string());
	}

	if let Some((_, Tail)) = Normal.rsplit_once('$') {
		if !Tail.is_empty() {
			Names.insert(Tail.to_string());
		}
	}
}

/// The transport-name index effect claims resolve against.
pub fn ClaimNames(Entries:&[Entry], Channels:&[Channel]) -> BTreeSet<String> {
	let mut Names:BTreeSet<String> = BTreeSet::new();

	for Entry in Entries {
		Add(&mut Names, &Entry.Handler.Wire);

		Add(&mut Names, &Entry.Handler.Function);

		Add(&mut Names, &Entry.Shape.Name);

		if let Some(Claim) = &Entry.EffectClaim {
			Add(&mut Names, &Claim.Method);
		}
	}

	for Channel in Channels {
		Add(&mut Names, Channel.ID.AsStr());

		for Method in &Channel.Methods {
			Add(&mut Names, Method);
		}

		for Event in &Channel.Events {
			Add(&mut Names, Event);
		}

		if let Some(Handler) = &Channel.Handler {
			Add(&mut Names, &Handler.Wire);

			Add(&mut Names, &Handler.Function);
		}
	}

	Names
}

/// Whether one claim method resolves against the transport-name index.
pub fn ClaimMatches(Method:&str, Names:&BTreeSet<String>) -> bool {
	let Normal = Normalise(Method);

	if Normal.is_empty() {
		return false;
	}

	if Names.contains(&Normal) {
		return true;
	}

	let Segment = LastSegment(&Normal);

	Names.contains(Segment)
}

/// Whether one claim method names one transport value.
fn Matches(Claim:&str, Value:&str) -> bool {
	let Claim = Normalise(Claim);

	let Value = Normalise(Value);

	if Claim.is_empty() || Value.is_empty() {
		return false;
	}

	Claim == Value
		|| Claim == LastSegment(&Value)
		|| LastSegment(&Claim) == Value
}

/// The first sorted claim that matches the entry's handler wire or shape name.
pub fn ClaimFor(
	Entry:&Entry,

	Claims:&[(String, String, String)],
) -> Option<EffectClaimRef> {
	for (Domain, Method, _) in Claims {
		if Matches(Method, &Entry.Handler.Wire)
			|| Matches(Method, &Entry.Shape.Name)
		{
			return Some(EffectClaimRef::New(Domain.clone(), Method.clone()));
		}
	}

	None
}
