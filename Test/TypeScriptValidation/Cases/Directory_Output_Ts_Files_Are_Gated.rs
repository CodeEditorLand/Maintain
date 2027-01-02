//! # Test::TypeScriptValidation::Cases::Directory_Output_Ts_Files_Are_Gated: `Gate::Generation::At::TypeScript_Validity_Check_At::Check` walks a directory output from the generation-ledger view and Gates each `.ts`/`.d.ts` file at its real path; a valid DTO directory passes and an invalid file is refused with its structured tsrs diagnostic.

#[test]
fn Directory_Output_Ts_Files_Are_Gated() {
	let Root = TestSupport::Scratch::Dir::Fn("land-tsrs-directory", "tree");

	let DTO = Root.join("Element/Test/Generated/DTO");

	std::fs::create_dir_all(&DTO).expect("DTO directory");

	let Ledger = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Schema: String::from("Land.Generation/1"),

		Generators: vec![
			LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
				ID: String::from("Test.DTO"),

				Owner: String::from("Test"),

				Producer: String::from("Test"),

				Source: String::from("Element/Test/Source.rs"),

				Status: String::from("Registered"),

				Model: String::from("test DTO directory"),

				Inputs: Vec::new(),

				Outputs: vec![String::from("Element/Test/Generated/DTO")],

				Renderer: String::from("tsrs"),

				Effect: String::from("test"),

				Gate: String::from("CodegenCheck"),

				..Default::default()
			},
		],

		..Default::default()
	};

	std::fs::write(
		DTO.join("Good.d.ts"),
		"export interface Row { readonly Value: string; }\n",
	)
	.expect("write valid DTO");

	LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
		&Root, &Ledger,
	)
	.expect("a valid directory output passes");

	std::fs::write(
		DTO.join("Bad.ts"),
		"export const Value: number = \"not a number\";\n",
	)
	.expect("write invalid DTO");

	let Error =
		LibraryMaintain::Gate::Generation::At::TypeScript_Validity_Check_At::Check(
			&Root,

			&Ledger,
		)
		.expect_err("an invalid directory output is refused");

	assert!(
		Error.contains("TS2322"),
		"the directory output Gate reports the tsrs diagnostic: {Error}"
	);

	let _ = std::fs::remove_dir_all(&Root);
}
