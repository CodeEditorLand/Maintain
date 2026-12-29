//! # Test::Boundary::Support::Emit_State: Publish typed emit-state rows into a synthetic Land root.

/// Publish the given `(Tree, File)` typed emit-state rows into the synthetic
/// Land root's `Target/Knowledge.redb`, replacing the whole kind.
pub(crate) fn Fn(Root:&Path, Entries:&[(&str, &str)]) {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	if let Some(Parent) = Store_Path.parent() {
		std::fs::create_dir_all(Parent).expect("create Target");
	}

	Store::Derived::Publish::Fn(&Store_Path, &{
		let Eliminated:Vec<Store::Derived::Row::Type> = Entries
			.iter()
			.map(|(Tree, File)| {
				Store::Derived::Row::Type {
					Kind:Store::Derived::Kind::Enum::WaterEmitState,

					Key:format!("{Tree}/{File}"),

					Values:vec![
						Store::Derived::Column::Type {
							Name:String::from("File"),

							Value:Store::Derived::Value::Enum::Text(
								(*File).to_string(),
							),
						},
						Store::Derived::Column::Type {
							Name:String::from("Tree"),

							Value:Store::Derived::Value::Enum::Text(
								(*Tree).to_string(),
							),
						},
					],

					Provenance:String::from("Water.Emit.Emit"),

					Source_Digest:String::new(),
				}
			})
			.collect();

		Eliminated
	})
	.expect("publish typed emit state");
}

use std::path::Path;
