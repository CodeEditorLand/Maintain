//! # CodegenServices::Services::Record::Manifest::Fn: the ONE authored Services manifest table
//!
//! ## Contract
//!
//! - `Fn() -> Struct`: the ONE authored manifest table, held as typed Rust rows
//!   in the `Row` leaves; `Run`, the parity gate, `StateAuthority` and the tests
//!   read these rows directly, so no JSON copy exists to parse or drift.
//!
//! ## Limits
//!
//! - The manifest is authored source, not a derivation: only its fact
//!   references are checked against the fact tree; the TypeScript member text
//!   and derived shapes stay authored in the row leaves.

/// The authored Services manifest rows.
pub fn Fn() -> Struct {
	Struct {
		Schema:"Land.Sky.Services/1".to_string(),

		Source:"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts".to_string(),

		Header:"// Shared service-bag and UI-request shapes for the Sky bridge modules.\n//\n// One global declaration so every `Install*.ts` file reads the same\n// `__CEL_SERVICES__` bag without each redeclaring it.".to_string(),

		Declare:"declare var __CEL_SERVICES__: CelServicesProbe | undefined;".to_string(),

		DeclareAfter:"CelNotebookKernelServiceLike".to_string(),

		Interfaces:vec![
			super::Row::CelServicesProbe::Fn(),

			super::Row::CelTextFileServiceLike::Fn(),

			super::Row::Dialog::CelFileDialogServiceLike::Fn(),

			super::Row::Dialog::CelDialogServiceLike::Fn(),

			super::Row::Statusbar::CelStatusbarEntryAccessor::Fn(),

			super::Row::Statusbar::CelStatusbarServiceLike::Fn(),

			super::Row::Command::CelCommandServiceLike::Fn(),

			super::Row::Command::CelCommandRegistryLike::Fn(),

			super::Row::QuickDiff::CelQuickDiffServiceLike::Fn(),

			super::Row::QuickDiff::CelQuickDiffRegistration::Fn(),

			super::Row::QuickDiff::CelQuickDiffProviderRegistration::Fn(),

			super::Row::CelSearchServiceLike::Fn(),

			super::Row::Output::CelOutputChannelLike::Fn(),

			super::Row::Output::CelOutputServiceLike::Fn(),

			super::Row::Output::CelOutputChannelRegistryLike::Fn(),

			super::Row::View::CelViewsServiceLike::Fn(),

			super::Row::View::CelDecorationsServiceLike::Fn(),

			super::Row::Editor::CelEditorServiceLike::Fn(),

			super::Row::Editor::CelEditorGroupsServiceLike::Fn(),

			super::Row::Editor::CelEditorGroupLike::Fn(),

			super::Row::Language::CelLanguageFeatureRegistryLike::Fn(),

			super::Row::Language::CelWorkspaceSymbolProviderRegistryLike::Fn(),

			super::Row::Language::CelLanguageFeaturesServiceLike::Fn(),

			super::Row::View::CelTreeViewDragAndDropControllerLike::Fn(),

			super::Row::View::CelTreeViewLike::Fn(),

			super::Row::CelURICtorLike::Fn(),

			super::Row::QuickInput::InputBoxLike::Fn(),

			super::Row::QuickInput::QuickPickItemLike::Fn(),

			super::Row::QuickInput::QuickPickLike::Fn(),

			super::Row::QuickInput::QuickInputButtonLike::Fn(),

			super::Row::QuickInput::InputBoxOptions::Fn(),

			super::Row::QuickInput::QuickPickOptions::Fn(),

			super::Row::Message::MessageActionPayload::Fn(),

			super::Row::Message::ShowMessageRequest::Fn(),

			super::Row::Terminal::CelTerminalLinkProviderServiceLike::Fn(),

			super::Row::Terminal::CelTerminalCompletionServiceLike::Fn(),

			super::Row::Terminal::CelTerminalQuickFixServiceLike::Fn(),

			super::Row::Terminal::CelTerminalProfileServiceLike::Fn(),

			super::Row::Notebook::CelNotebookServiceLike::Fn(),

			super::Row::Notebook::CelNotebookEditorServiceLike::Fn(),

			super::Row::Notebook::CelNotebookEditorWidgetLike::Fn(),

			super::Row::Notebook::CelNotebookEditorModelResolverServiceLike::Fn(),

			super::Row::Notebook::CelNotebookRendererMessagingServiceLike::Fn(),

			super::Row::Notebook::CelNotebookKernelLike::Fn(),

			super::Row::Notebook::CelNotebookKernelServiceLike::Fn(),

			super::Row::Webview::CelWebviewServiceLike::Fn(),

			super::Row::Webview::CelWebviewElementLike::Fn(),

			super::Row::CelCommentServiceLike::Fn(),
		],
	}
}

use super::Model::Struct;
