//! # Test::Validate::Validator::Store::connective_match_arms_refuses_duplicate_and_accepts_declared_rows: Connective match arms refuses duplicate and accepts declared rows.

/// Connective match arms refuses duplicate and accepts declared rows.
#[test]
fn connective_match_arms_refuses_duplicate_and_accepts_declared_rows() {

	use Check::Connective_Match_Arms::Find_Duplicates;

	let Duplicates = Find_Duplicates(
		r#"
fn Route(k: &str) -> i32 {
    Compositional::Lookup! {
        Match: k,
        Rows: { "x" => 1, "y" => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "x" => 1,
        "z" | "y" => 3,
        _ => 0,
    }
}
"#,
	)
	.expect("tokenize duplicate fixture");

	assert_eq!(Duplicates.len(), 2, "{Duplicates:?}");

	assert!(Duplicates.iter().any(|Each| Each.Literal == "x"));

	assert!(Duplicates.iter().any(|Each| Each.Literal == "y"));

	let Clean = Find_Duplicates(
		r#"
fn Route(k: &str) -> i32 {
    Compositional::Trigger! {
        Match: k,
        Rows: { "x" => 1, "y" if k.len() > 1 => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "z" => 1,
        _ => 0,
    }
}
"#,
	)
	.expect("tokenize clean fixture");

	assert!(Clean.is_empty(), "{Clean:?}");

	let Doc_Only = Find_Duplicates(
		r#"
/// `"x" => 1` is only documentation.
fn Hand(k: &str) -> i32 {
    match k {
        "z" => 1,
        _ => 0,
    }
}
"#,
	)
	.expect("tokenize doc fixture");

	assert!(Doc_Only.is_empty(), "{Doc_Only:?}");
}

use LibraryMaintain::Validate::Check;
