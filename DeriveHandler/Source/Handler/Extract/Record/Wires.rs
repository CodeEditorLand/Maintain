//! # DeriveHandler::Handler::Extract::Record::Wires: The vocabulary and channel wire strings an ARRT handler can resolve to.
//!
//! ## Contract
//!
//! - `RecordWires`: The vocabulary and channel wire strings an ARRT handler can
//!   resolve to, plus the dispatcher-derived `Pins` (module path -> exact wire)
//!   and the derived helper classification (a module exporting `Fn`/`Route`
//!   that is neither pinned nor resolvable is a helper leaf, not an ARRT
//!   handler).
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Record`; the parent module
//!   owns the shared contract.

/// The vocabulary and channel wire strings an ARRT handler can resolve to.
///
/// Keys are the alphanumeric lower-case spelling of a
/// `Store::Foundation::Vocabulary::IPC` constant name or a `Channel::Enum`
/// variant name, so acronym runs and underscore spellings meet
/// (`LocalPTYCreateProcess` and `Local_PTY_Create_Process` both key as
/// `localptycreateprocess`). A key claimed by two different wires is dropped as
/// ambiguous.
#[derive(Debug, Default, Clone)]
pub struct RecordWires {
	/// Normalised name to exact wire string.
	pub Map: BBTreeMap<String, String>,

	/// Dispatcher-derived module path to exact wire pins (one source fact per
	/// `Compositional::Trigger!` arm; replaces the removed hand override
	/// table).
	pub Pins: BBTreeMap<String, String>,
}

#[path = "Wires/Resolve.rs"]
pub mod Resolve;

// Canonical DeriveHandlerRecordWires Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordWiresKind,
	"DeriveHandlerRecordWires",
	RecordWires,
	Columns = ["Map", "Pins"]
);

/// Canonical Container row for one RecordWires.
pub type RecordWiresContainer = Carrier::Row<RecordWiresKind>;

impl RecordWires {
	/// Wraps this RecordWires row as one canonical Container row.
	pub fn As_Container(&self) -> RecordWiresContainer {
		RecordWiresContainer::From_Body(
			String::from("DeriveHandlerRecordWires"),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
