//! # Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Changed: the paths that differ between two snapshots
//!
//! ## Contract
//!
//! - `Fn(Previous, Next) -> Vec<String>`: returns every path added, removed or
//!   re-stamped between two snapshots, sorted.
//!
//! ## Limits
//!
//! - Does not debounce or coalesce events; the watch loop takes one snapshot
//!   per period and reports the whole difference at once.

/// The sorted paths that differ between two snapshots.
pub fn Fn(Previous:&Map, Next:&Map) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	for (Path, Stamp) in Next {
		match Previous.get(Path) {
			Some(Before) if Before == Stamp => {},

			_ => Out.push(Path.clone()),
		}
	}

	for Path in Previous.keys() {
		match Next.contains_key(Path) {
			true => {},

			false => Out.push(Path.clone()),
		}
	}

	Out.sort();

	Out.dedup();

	Out
}

use super::Snapshot::Map;
