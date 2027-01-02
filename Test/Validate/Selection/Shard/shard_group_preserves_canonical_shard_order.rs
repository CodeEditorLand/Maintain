//! # Test::Validate::Selection::Shard::shard_group_preserves_canonical_shard_order: Shard group preserves canonical shard order.

/// Shard group preserves canonical shard order.
#[test]
fn shard_group_preserves_canonical_shard_order() {

	let Names:Vec<String> = LibraryMaintain::Registry::Validators::Fn()
		.iter()
		.map(|Each| Each.Name.to_string())
		.collect();

	let Groups = LibraryMaintain::Validate::Shard::Group(&Names, |Name| {
		LibraryMaintain::Validate::Shard::Of_Validator(Name)
	});

	let Order = LibraryMaintain::Validate::Shard::Names();

	let mut Last:Option<usize> = None;

	for (Shard, Members) in &Groups {
		assert!(!Members.is_empty());

		if Shard.is_empty() {
			assert_eq!(
				Groups.last().map(|(Key, _)| Key.as_str()),

				Some(""),

				"the unsharded group must be last"
			);

			continue;
		}

		let At = Order
			.iter()
			.position(|Each| Each == Shard)
			.expect("group shard must be a Store::Shard name");

		if let Some(Previous) = Last {
			assert!(At > Previous, "groups must follow Store::Shard order");
		}

		Last = Some(At);
	}

	let Total:usize = Groups.iter().map(|(_, Members)| Members.len()).sum();

	assert_eq!(Total, Names.len(), "every validator appears exactly once");
}

use crate::Support::Selection::Names::Fn as Names;
