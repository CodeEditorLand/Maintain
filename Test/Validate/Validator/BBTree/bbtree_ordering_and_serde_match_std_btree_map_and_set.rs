//! # Test::Validate::Validator::BBTree::bbtree_ordering_and_serde_match_std_btree_map_and_set: BBTree ordering and serde match std btree map and set.

/// BBTree ordering and serde match std btree map and set.
#[test]
fn bbtree_ordering_and_serde_match_std_btree_map_and_set() {

	let Pairs = [
		("b".to_string(), 2u32),

		("a".to_string(), 1),

		("b".to_string(), 3),
	];

	let Ours:BBTreeMap<String, u32> = Pairs.iter().cloned().collect();

	assert_eq!(
		Ours.iter()
			.map(|(Key, Value)| (Key.as_str(), *Value))
			.collect::<Vec<_>>(),

		vec![("a", 1), ("b", 3)]
	);

	assert_eq!(
		serde_json::to_string(&Ours).expect("ours json"),

		"{\"a\":1,\"b\":3}"
	);

	let Round:BBTreeMap<String, u32> =
		serde_json::from_str("{\"b\":3,\"a\":1}").expect("round trip map");

	assert!(Round.iter().eq(Ours.iter()));

	let Set_Pairs = ["b".to_string(), "a".to_string(), "b".to_string()];

	let Ours_Set:BBTreeSet<String> = Set_Pairs.iter().cloned().collect();

	assert_eq!(
		Ours_Set.iter().map(String::as_str).collect::<Vec<_>>(),

		vec!["a", "b"]
	);

	assert_eq!(
		serde_json::to_string(&Ours_Set).expect("ours set json"),

		"[\"a\",\"b\"]"
	);

	let Round_Set:BBTreeSet<String> =
		serde_json::from_str("[\"b\",\"a\",\"b\"]").expect("round trip set");

	assert!(Round_Set.iter().eq(Ours_Set.iter()));

	let mut Ours = Ours;

	assert_eq!(*Ours.entry("c".to_string()).or_insert(4), 4);

	assert_eq!(Ours.remove("a"), Some(1));

	assert_eq!(
		Ours.range("b".to_string()..)
			.map(|(Key, Value)| (Key.clone(), *Value))
			.collect::<Vec<_>>(),

		vec![("b".to_string(), 3), ("c".to_string(), 4)]
	);

	assert_eq!(Ours.pop_first(), Some(("b".to_string(), 3)));

	assert_eq!(Ours.pop_last(), Some(("c".to_string(), 4)));

	assert!(Ours.is_empty());
}

use bbtree::unsync::{
	BBTreeMap,
	BBTreeSet,
};
