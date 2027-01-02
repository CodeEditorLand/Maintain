//! # CodegenServices::Services::Record::Manifest::Row::Notebook::CelNotebookEditorModelResolverServiceLike: the authored `CelNotebookEditorModelResolverServiceLike` interface row
//!
//! ## Contract
//!
//! - `Fn(): Row` returns the authored
//!   `CelNotebookEditorModelResolverServiceLike` interface row verbatim from
//!   `Services.d.ts`: its name, kind, doc, fact reference, derivation, members
//!   and bag keys.
//!
//! ## Limits
//!
//! - Authored source, not a derivation; `Check::Validate::Fn` resolves its fact
//!   references against the Rest `services` and `schemas` facts; the TypeScript
//!   member text and derived shape stay authored here.

/// Return the authored `CelNotebookEditorModelResolverServiceLike` interface manifest row.
pub fn Fn() -> Row {
	Row {
		Name:"CelNotebookEditorModelResolverServiceLike".to_string(),

		Kind:"Interface".to_string(),

		Doc:"/**\n * Minimal `INotebookEditorModelResolverService` shape: resolves (or creates)\n * the notebook editor model for a URI; the resolved reference exposes\n * `object.notebook` (uri, cells, metadata) and `dispose()`.\n */".to_string(),

		Fact:Some(FactRef {
			Table:"schemas".to_string(),
			ID:"vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.ts#INotebookEditorModelResolverService".to_string(),
			Symbol:"".to_string(),
			Module:"vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.ts".to_string(),
			Line:Some(43),
			SourceSHA256:"fa24dfa66fc188dcc19a12017f1c841f316a4705c7cc2aafbecf86a9e82e0797".to_string(),
		}),

		Derived:None,

		Members:vec![
			Member {
				TS:"\tresolve?: (\n\t\tUri: unknown,\n\n\t\tViewType?: unknown,\n\n\t\tOptions?: unknown,\n\t) => Promise<{\n\t\tobject?: { notebook?: { uri?: unknown; cells?: unknown[] } };\n\n\t\tdispose?: () => void;\n\t}>;".to_string(),

				FactMember:Some("resolve".to_string()),
			},
		],

		BagKeys:Vec::new(),
	}
}

use crate::Services::Record::FactRef::RecordFactRef as FactRef;
use crate::Services::Record::Member::RecordMember as Member;
use crate::Services::Record::Row::RecordRowRow as Row;
