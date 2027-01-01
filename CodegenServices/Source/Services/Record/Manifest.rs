//! # CodegenServices::Services::Record::Manifest: the authored Services manifest
//!
//! ## Contract
//!
//! - `RecordManifest`: the authored Services manifest row set: the header, the
//!   `__CEL_SERVICES__` declaration, and one `Row` per `Services.d.ts`
//!   interface, bag key or derived shape.
//! - `Fn() -> Struct`: the ONE authored manifest table, held as typed Rust rows
//!   in this owner; `Run`, the parity gate, `StateAuthority` and the tests read
//!   these rows directly, so no JSON copy exists to parse or drift.
//! - `Check::Validate::Fn` resolves every fact reference in these rows against
//!   the Rest `services` and `schemas` facts and refuses any drift.
//!
//! ## Limits
//!
//! - The manifest is authored source, not a derivation: only its fact
//!   references are checked against the fact tree; the TypeScript member text
//!   and derived shapes stay authored here.

/// The authored Services manifest.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RecordManifest {
	/// The manifest schema tag.
	pub Schema: String,

	/// The tree-relative generated file this manifest renders.
	pub Source: String,

	/// The leading comment block of `Services.d.ts`.
	pub Header: String,

	/// The `__CEL_SERVICES__` declaration line.
	pub Declare: String,

	/// The interface after which the declaration is emitted.
	pub DeclareAfter: String,

	/// The interface rows, in source order.
	pub Interfaces: Vec<Row>,
}

/// The authored Services manifest rows.
pub fn Fn() -> RecordManifest {
	RecordManifest {
		Schema:"Land.Sky.Services/1".to_string(),

		Source:"Element/Sky/Source/Function/Sky/Bridge/Services.d.ts".to_string(),

		Header:"// Shared service-bag and UI-request shapes for the Sky bridge modules.\n//\n// One global declaration so every `Install*.ts` file reads the same\n// `__CEL_SERVICES__` bag without each redeclaring it.".to_string(),

		Declare:"declare var __CEL_SERVICES__: CelServicesProbe | undefined;".to_string(),

		DeclareAfter:"CelNotebookKernelServiceLike".to_string(),

		Interfaces:vec![
			Row {
				Name:"CelServicesProbe".to_string(),

				Kind:"Bag".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"services".to_string(),
					ID:"instantiationService".to_string(),
					Symbol:"IInstantiationService".to_string(),
					Module:"vs/platform/instantiation/common/instantiation.ts".to_string(),
					Line:Some(41),
					SourceSHA256:"86f18808c6d08c0c7cdf8b0cf3839ed5f214b1ead50b8b7f160b3b7755434e6b".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Any other exposed service. */\n\t[key: string]: unknown;".to_string(),

						FactMember:None,
					},
				],

				BagKeys:vec![
					BagKey {
						Name:"Notification".to_string(),

						TS:"\tNotification?: {\n\t\tnotify?: (Options: unknown) => void;\n\n\t\terror?: (Message: string) => void;\n\n\t\twarn?: (Message: string) => void;\n\n\t\tinfo?: (Message: string) => void;\n\t};".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"notificationService".to_string(),
							Symbol:"INotificationService".to_string(),
							Module:"vs/platform/notification/common/notification.ts".to_string(),
							Line:Some(17),
							SourceSHA256:"fd3e8400e55df3c5c1f5d741cf2694dcaa96393dd1758ab66fef91f2a21d63c8".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"QuickInput".to_string(),

						TS:"\tQuickInput?: {\n\t\tcreateInputBox?: () => InputBoxLike;\n\n\t\tcreateQuickPick?: () => QuickPickLike;\n\t};".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"quickInputService".to_string(),
							Symbol:"IQuickInputService".to_string(),
							Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
							Line:Some(962),
							SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"QuickInputService".to_string(),

						TS:"\tQuickInputService?: CelServicesProbe[\"QuickInput\"];".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"quickInputService".to_string(),
							Symbol:"IQuickInputService".to_string(),
							Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
							Line:Some(962),
							SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Progress".to_string(),

						TS:"\tProgress?: {\n\t\twithProgress?: (\n\t\t\tOptions: { location: number; title: string; cancellable?: boolean },\n\n\t\t\tTask: (Report: {\n\t\t\t\treport(Value: { message?: string; increment?: number }): void;\n\t\t\t}) => Promise<void>,\n\n\t\t\tOnCancel?: () => void,\n\t\t) => unknown;\n\t};".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"progressService".to_string(),
							Symbol:"IProgressService".to_string(),
							Module:"vs/platform/progress/common/progress.ts".to_string(),
							Line:Some(16),
							SourceSHA256:"abf29e38646a88935f3a746687682ad874aca55add77fa9d04546e9c88a446b2".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ProgressService".to_string(),

						TS:"\tProgressService?: CelServicesProbe[\"Progress\"];".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"progressService".to_string(),
							Symbol:"IProgressService".to_string(),
							Module:"vs/platform/progress/common/progress.ts".to_string(),
							Line:Some(16),
							SourceSHA256:"abf29e38646a88935f3a746687682ad874aca55add77fa9d04546e9c88a446b2".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Terminal".to_string(),

						TS:"\tTerminal?: {\n\t\tonDidChangeActiveInstance?: (\n\t\t\tCallback: (Instance: { instanceId?: number } | undefined) => void,\n\t\t) => unknown;\n\t};".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalService".to_string(),
							Symbol:"ITerminalService".to_string(),
							Module:"vs/workbench/contrib/terminal/browser/terminal.ts".to_string(),
							Line:Some(40),
							SourceSHA256:"5a368b4e1e5448142ae2b93afc0dbf56aaf0de23c22e96348bbb79dade329af2".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalLinkProvider".to_string(),

						TS:"\t/** `ITerminalLinkProviderService` from `vs/workbench/contrib/terminalContrib/links/browser/links.js`. */\n\tTerminalLinkProvider?: CelTerminalLinkProviderServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalLinkProviderService".to_string(),
							Symbol:"ITerminalLinkProviderService".to_string(),
							Module:"vs/workbench/contrib/terminalContrib/links/browser/links.ts".to_string(),
							Line:Some(19),
							SourceSHA256:"f66e287241a744265aa2f47cff59d074303977e7e188ecacc665f47d7f43a25a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalLinkProviderService".to_string(),

						TS:"\tTerminalLinkProviderService?: CelTerminalLinkProviderServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalLinkProviderService".to_string(),
							Symbol:"ITerminalLinkProviderService".to_string(),
							Module:"vs/workbench/contrib/terminalContrib/links/browser/links.ts".to_string(),
							Line:Some(19),
							SourceSHA256:"f66e287241a744265aa2f47cff59d074303977e7e188ecacc665f47d7f43a25a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalCompletion".to_string(),

						TS:"\t/** `ITerminalCompletionService` from `vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.js`. */\n\tTerminalCompletion?: CelTerminalCompletionServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalCompletionService".to_string(),
							Symbol:"ITerminalCompletionService".to_string(),
							Module:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts".to_string(),
							Line:Some(27),
							SourceSHA256:"e321474f65943ce8a2e9ef41e6096d86e16c6f1dac8fccc6bc79d56c6cfb6d95".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalCompletionService".to_string(),

						TS:"\tTerminalCompletionService?: CelTerminalCompletionServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalCompletionService".to_string(),
							Symbol:"ITerminalCompletionService".to_string(),
							Module:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts".to_string(),
							Line:Some(27),
							SourceSHA256:"e321474f65943ce8a2e9ef41e6096d86e16c6f1dac8fccc6bc79d56c6cfb6d95".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalQuickFix".to_string(),

						TS:"\t/** `ITerminalQuickFixService` from `vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.js`. */\n\tTerminalQuickFix?: CelTerminalQuickFixServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalQuickFixService".to_string(),
							Symbol:"ITerminalQuickFixService".to_string(),
							Module:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"712ddec5965143ef2111a39b6eb505a0a7549c35537de2b7af529aef670bb501".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalQuickFixService".to_string(),

						TS:"\tTerminalQuickFixService?: CelTerminalQuickFixServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalQuickFixService".to_string(),
							Symbol:"ITerminalQuickFixService".to_string(),
							Module:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"712ddec5965143ef2111a39b6eb505a0a7549c35537de2b7af529aef670bb501".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalProfile".to_string(),

						TS:"\t/** `ITerminalProfileService` from `vs/workbench/contrib/terminal/common/terminal.js`. */\n\tTerminalProfile?: CelTerminalProfileServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalProfileService".to_string(),
							Symbol:"ITerminalProfileService".to_string(),
							Module:"vs/workbench/contrib/terminal/common/terminal.ts".to_string(),
							Line:Some(67),
							SourceSHA256:"4eb7c765c3b42b577d726ff9edf62b35013fc3eddbbd72582f5331015fc22235".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TerminalProfileService".to_string(),

						TS:"\tTerminalProfileService?: CelTerminalProfileServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"terminalProfileService".to_string(),
							Symbol:"ITerminalProfileService".to_string(),
							Module:"vs/workbench/contrib/terminal/common/terminal.ts".to_string(),
							Line:Some(67),
							SourceSHA256:"4eb7c765c3b42b577d726ff9edf62b35013fc3eddbbd72582f5331015fc22235".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Tunnel".to_string(),

						TS:"\tTunnel?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"tunnelService".to_string(),
							Symbol:"ITunnelService".to_string(),
							Module:"vs/platform/tunnel/common/tunnel.ts".to_string(),
							Line:Some(17),
							SourceSHA256:"27186a270e9fd94da6bbde33c3c62386bee8703cb3c31520a5789c23dab32f7a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TunnelService".to_string(),

						TS:"\tTunnelService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"tunnelService".to_string(),
							Symbol:"ITunnelService".to_string(),
							Module:"vs/platform/tunnel/common/tunnel.ts".to_string(),
							Line:Some(17),
							SourceSHA256:"27186a270e9fd94da6bbde33c3c62386bee8703cb3c31520a5789c23dab32f7a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Statusbar".to_string(),

						TS:"\tStatusbar?: CelStatusbarServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"statusbarService".to_string(),
							Symbol:"IStatusbarService".to_string(),
							Module:"vs/workbench/services/statusbar/browser/statusbar.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"4237db95f7c771035d8fac3a37572909423cc18c4c796d1d00b2c97a0c06c9c3".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Commands".to_string(),

						TS:"\tCommands?: CelCommandServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/platform/commands/common/commands.ts#ICommandRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/platform/commands/common/commands.ts".to_string(),
							Line:Some(58),
							SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"CommandService".to_string(),

						TS:"\tCommandService?: CelCommandServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"commandService".to_string(),
							Symbol:"ICommandService".to_string(),
							Module:"vs/platform/commands/common/commands.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"CommandRegistry".to_string(),

						TS:"\tCommandRegistry?: CelCommandRegistryLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/platform/commands/common/commands.ts#ICommandRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/platform/commands/common/commands.ts".to_string(),
							Line:Some(58),
							SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Search".to_string(),

						TS:"\tSearch?: CelSearchServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"searchService".to_string(),
							Symbol:"ISearchService".to_string(),
							Module:"vs/workbench/services/search/common/search.ts".to_string(),
							Line:Some(45),
							SourceSHA256:"3bfcbfce5f2827e8739e7f4257bd6ab406ceefa9b6162259108336a9ee7efdc7".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Views".to_string(),

						TS:"\tViews?: CelViewsServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"viewsService".to_string(),
							Symbol:"IViewsService".to_string(),
							Module:"vs/workbench/services/views/common/viewsService.ts".to_string(),
							Line:Some(12),
							SourceSHA256:"5260146f5064ed2b747ffaf68ec234de48562539ab28c99e365b6698f67d8033".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ViewsService".to_string(),

						TS:"\tViewsService?: CelViewsServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"viewsService".to_string(),
							Symbol:"IViewsService".to_string(),
							Module:"vs/workbench/services/views/common/viewsService.ts".to_string(),
							Line:Some(12),
							SourceSHA256:"5260146f5064ed2b747ffaf68ec234de48562539ab28c99e365b6698f67d8033".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TreeViewByViewID".to_string(),

						TS:"\tTreeViewByViewID?: (ViewId: string) => CelTreeViewLike | null;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/workbench/common/views.ts#ITreeView".to_string(),
							Symbol:"".to_string(),
							Module:"vs/workbench/common/views.ts".to_string(),
							Line:Some(736),
							SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"URI".to_string(),

						TS:"\tURI?: CelURICtorLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/base/common/uri.ts#URI".to_string(),
							Symbol:"".to_string(),
							Module:"vs/base/common/uri.ts".to_string(),
							Line:Some(102),
							SourceSHA256:"c2460b3bd03c2a9d49e2069fb55141a45c67709cf9d686a4ff385dfb9fb04a70".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Output".to_string(),

						TS:"\tOutput?: CelOutputServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"outputService".to_string(),
							Symbol:"IOutputService".to_string(),
							Module:"vs/workbench/services/output/common/output.ts".to_string(),
							Line:Some(71),
							SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"OutputService".to_string(),

						TS:"\tOutputService?: CelOutputServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"outputService".to_string(),
							Symbol:"IOutputService".to_string(),
							Module:"vs/workbench/services/output/common/output.ts".to_string(),
							Line:Some(71),
							SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"OutputChannelRegistry".to_string(),

						TS:"\tOutputChannelRegistry?: CelOutputChannelRegistryLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/workbench/services/output/common/output.ts#IOutputChannelRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/workbench/services/output/common/output.ts".to_string(),
							Line:Some(245),
							SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Decorations".to_string(),

						TS:"\tDecorations?: CelDecorationsServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"IFileDecorationsService".to_string(),
							Symbol:"IDecorationsService".to_string(),
							Module:"vs/workbench/services/decorations/common/decorations.ts".to_string(),
							Line:Some(14),
							SourceSHA256:"1e4e724e7ac87a549c6d1a6b3e0d36a202faa7360551f5d9728ff12cdb4f34fb".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"DecorationsService".to_string(),

						TS:"\tDecorationsService?: CelDecorationsServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"IFileDecorationsService".to_string(),
							Symbol:"IDecorationsService".to_string(),
							Module:"vs/workbench/services/decorations/common/decorations.ts".to_string(),
							Line:Some(14),
							SourceSHA256:"1e4e724e7ac87a549c6d1a6b3e0d36a202faa7360551f5d9728ff12cdb4f34fb".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Editor".to_string(),

						TS:"\tEditor?: CelEditorServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"editorService".to_string(),
							Symbol:"IEditorService".to_string(),
							Module:"vs/workbench/services/editor/common/editorService.ts".to_string(),
							Line:Some(17),
							SourceSHA256:"7c10e22f0c39ffbfd1bdd765bb5f009e4ed22eecbf7b060b918cd88706d81a86".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"EditorService".to_string(),

						TS:"\tEditorService?: CelEditorServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"editorService".to_string(),
							Symbol:"IEditorService".to_string(),
							Module:"vs/workbench/services/editor/common/editorService.ts".to_string(),
							Line:Some(17),
							SourceSHA256:"7c10e22f0c39ffbfd1bdd765bb5f009e4ed22eecbf7b060b918cd88706d81a86".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"EditorGroups".to_string(),

						TS:"\t/** `IEditorGroupsService`: live editor groups; Sky closes tabs/groups through it. */\n\tEditorGroups?: CelEditorGroupsServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"editorGroupsService".to_string(),
							Symbol:"IEditorGroupsService".to_string(),
							Module:"vs/workbench/services/editor/common/editorGroupsService.ts".to_string(),
							Line:Some(22),
							SourceSHA256:"ce45e96dbad1db272f67fd448dda4dd2cf2b4cb6e8c2123659fc61688aa4fadd".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Models".to_string(),

						TS:"\tModels?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"modelService".to_string(),
							Symbol:"IModelService".to_string(),
							Module:"vs/editor/common/services/model.ts".to_string(),
							Line:Some(14),
							SourceSHA256:"edb3734e6e785d50f22fc1fd84c9aa93c51683015148051d6ceb644d006300a0".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Notebook".to_string(),

						TS:"\t/** `INotebookService` from `vs/workbench/contrib/notebook/common/notebookService.js`. */\n\tNotebook?: CelNotebookServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"notebookService".to_string(),
							Symbol:"INotebookService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookService.ts".to_string(),
							Line:Some(24),
							SourceSHA256:"3a1175baad0e7bcd0c1f8fb82f1e3a611941b6ceef6260a9ce546bc0506c896e".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookService".to_string(),

						TS:"\tNotebookService?: CelNotebookServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"notebookService".to_string(),
							Symbol:"INotebookService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookService.ts".to_string(),
							Line:Some(24),
							SourceSHA256:"3a1175baad0e7bcd0c1f8fb82f1e3a611941b6ceef6260a9ce546bc0506c896e".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookEditor".to_string(),

						TS:"\t/** `INotebookEditorService` from `vs/workbench/contrib/notebook/browser/services/notebookEditorService.js`. */\n\tNotebookEditor?: CelNotebookEditorServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookEditorWidgetService".to_string(),
							Symbol:"INotebookEditorService".to_string(),
							Module:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"39f0ed62ed3373be60f65250463da151a90791d4f09096bc978554910c12b5ec".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookEditorService".to_string(),

						TS:"\tNotebookEditorService?: CelNotebookEditorServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookEditorWidgetService".to_string(),
							Symbol:"INotebookEditorService".to_string(),
							Module:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"39f0ed62ed3373be60f65250463da151a90791d4f09096bc978554910c12b5ec".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookModelResolver".to_string(),

						TS:"\t/** `INotebookEditorModelResolverService` from `vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.js`. */\n\tNotebookModelResolver?: CelNotebookEditorModelResolverServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookModelResolverService".to_string(),
							Symbol:"INotebookEditorModelResolverService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.ts".to_string(),
							Line:Some(13),
							SourceSHA256:"fa24dfa66fc188dcc19a12017f1c841f316a4705c7cc2aafbecf86a9e82e0797".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookEditorModelResolverService".to_string(),

						TS:"\tNotebookEditorModelResolverService?: CelNotebookEditorModelResolverServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookModelResolverService".to_string(),
							Symbol:"INotebookEditorModelResolverService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookEditorModelResolverService.ts".to_string(),
							Line:Some(13),
							SourceSHA256:"fa24dfa66fc188dcc19a12017f1c841f316a4705c7cc2aafbecf86a9e82e0797".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookRendererMessaging".to_string(),

						TS:"\t/** `INotebookRendererMessagingService` from `vs/workbench/contrib/notebook/common/notebookRendererMessagingService.js`. */\n\tNotebookRendererMessaging?: CelNotebookRendererMessagingServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookRendererMessagingService".to_string(),
							Symbol:"INotebookRendererMessagingService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts".to_string(),
							Line:Some(10),
							SourceSHA256:"c9b02b6d789fde4f7c5c94b80efa04f9006b7724fd72fe4e977dbd60127ef92e".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookRendererMessagingService".to_string(),

						TS:"\tNotebookRendererMessagingService?: CelNotebookRendererMessagingServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookRendererMessagingService".to_string(),
							Symbol:"INotebookRendererMessagingService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts".to_string(),
							Line:Some(10),
							SourceSHA256:"c9b02b6d789fde4f7c5c94b80efa04f9006b7724fd72fe4e977dbd60127ef92e".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookKernel".to_string(),

						TS:"\t/** `INotebookKernelService` from `vs/workbench/contrib/notebook/common/notebookKernelService.js`. */\n\tNotebookKernel?: CelNotebookKernelServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookKernelService".to_string(),
							Symbol:"INotebookKernelService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
							Line:Some(111),
							SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"NotebookKernelService".to_string(),

						TS:"\tNotebookKernelService?: CelNotebookKernelServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"INotebookKernelService".to_string(),
							Symbol:"INotebookKernelService".to_string(),
							Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
							Line:Some(111),
							SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"BulkEdit".to_string(),

						TS:"\tBulkEdit?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"IWorkspaceEditService".to_string(),
							Symbol:"IBulkEditService".to_string(),
							Module:"vs/editor/browser/services/bulkEditService.ts".to_string(),
							Line:Some(17),
							SourceSHA256:"42fee7230306281563ed27560b33816381297be09aca5db9e7dde178cd95c5a3".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Languages".to_string(),

						TS:"\tLanguages?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"languageService".to_string(),
							Symbol:"ILanguageService".to_string(),
							Module:"vs/editor/common/languages/language.ts".to_string(),
							Line:Some(12),
							SourceSHA256:"85daeabb5ebf28d5b9ea8573241ccbb70126fad9d65ddada5388f3349f8190bd".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"MainThreadLanguages".to_string(),

						TS:"\t/** Upstream `MainThreadLanguages` delegate from `vs/workbench/api/browser/mainThreadLanguages.js`; Sky forwards the two tokenization queries to it. */\n\tMainThreadLanguages?: Record<string, unknown>;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"LanguageFeatures".to_string(),

						TS:"\tLanguageFeatures?: CelLanguageFeaturesServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"ILanguageFeaturesService".to_string(),
							Symbol:"ILanguageFeaturesService".to_string(),
							Module:"vs/editor/common/services/languageFeatures.ts".to_string(),
							Line:Some(10),
							SourceSHA256:"5844acc736bedea1258aa19a8a45636f80a075c824d61fa3fccc6d2dc03bc4c0".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"WorkspaceSymbolProviderRegistry".to_string(),

						TS:"\t/** Module singleton from `vs/workbench/contrib/search/common/search.js` (provider-only `register`). */\n\tWorkspaceSymbolProviderRegistry?: CelWorkspaceSymbolProviderRegistryLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
							Line:Some(56),
							SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"CallHierarchyProviderRegistry".to_string(),

						TS:"\t/** Module singleton from `vs/workbench/contrib/callHierarchy/common/callHierarchy.js`. */\n\tCallHierarchyProviderRegistry?: CelLanguageFeatureRegistryLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
							Line:Some(56),
							SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TypeHierarchyProviderRegistry".to_string(),

						TS:"\t/** Module singleton from `vs/workbench/contrib/typeHierarchy/common/typeHierarchy.js`. */\n\tTypeHierarchyProviderRegistry?: CelLanguageFeatureRegistryLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
							Line:Some(56),
							SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"callHierarchyProvider".to_string(),

						TS:"\t/** Top-level aliases for the hierarchy registries (same instances). */\n\tcallHierarchyProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
							Line:Some(56),
							SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"typeHierarchyProvider".to_string(),

						TS:"\ttypeHierarchyProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
							Symbol:"".to_string(),
							Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
							Line:Some(56),
							SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Markers".to_string(),

						TS:"\tMarkers?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"markerService".to_string(),
							Symbol:"IMarkerService".to_string(),
							Module:"vs/platform/markers/common/markers.ts".to_string(),
							Line:Some(219),
							SourceSHA256:"1a9d9aa8de259806acc79be04ad6003deb220619a23ee36e5c11b144940cf859".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"SCM".to_string(),

						TS:"\tSCM?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"scm".to_string(),
							Symbol:"ISCMService".to_string(),
							Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
							Line:Some(35),
							SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"SCMService".to_string(),

						TS:"\tSCMService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"scm".to_string(),
							Symbol:"ISCMService".to_string(),
							Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
							Line:Some(35),
							SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"SCMView".to_string(),

						TS:"\t/** `ISCMViewService`: focused-repository selection (`onDidFocusRepository`, `focusedRepository`). */\n\tSCMView?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"scmView".to_string(),
							Symbol:"ISCMViewService".to_string(),
							Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
							Line:Some(250),
							SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"SCMViewService".to_string(),

						TS:"\tSCMViewService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"scmView".to_string(),
							Symbol:"ISCMViewService".to_string(),
							Module:"vs/workbench/contrib/scm/common/scm.ts".to_string(),
							Line:Some(250),
							SourceSHA256:"67498123371d51b49b7dcbab3e0486fd3189184520b6fa78a2594a54d02bada8".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"QuickDiff".to_string(),

						TS:"\tQuickDiff?: CelQuickDiffServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"quickDiff".to_string(),
							Symbol:"IQuickDiffService".to_string(),
							Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
							Line:Some(23),
							SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"QuickDiffService".to_string(),

						TS:"\tQuickDiffService?: CelQuickDiffServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"quickDiff".to_string(),
							Symbol:"IQuickDiffService".to_string(),
							Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
							Line:Some(23),
							SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TestService".to_string(),

						TS:"\tTestService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"testService".to_string(),
							Symbol:"ITestService".to_string(),
							Module:"vs/workbench/contrib/testing/common/testService.ts".to_string(),
							Line:Some(28),
							SourceSHA256:"56130f2476bf6131ef77366e37c39290a3db1a3d2da449e593a054b6846d11be".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Tests".to_string(),

						TS:"\tTests?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"testService".to_string(),
							Symbol:"ITestService".to_string(),
							Module:"vs/workbench/contrib/testing/common/testService.ts".to_string(),
							Line:Some(28),
							SourceSHA256:"56130f2476bf6131ef77366e37c39290a3db1a3d2da449e593a054b6846d11be".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TestProfileService".to_string(),

						TS:"\tTestProfileService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"testProfileService".to_string(),
							Symbol:"ITestProfileService".to_string(),
							Module:"vs/workbench/contrib/testing/common/testProfileService.ts".to_string(),
							Line:Some(19),
							SourceSHA256:"45e8c0ab9b26b260d431614d93ed429de3d0c4aa75ec6969e0babeb0bd55fd5a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TestProfiles".to_string(),

						TS:"\tTestProfiles?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"testProfileService".to_string(),
							Symbol:"ITestProfileService".to_string(),
							Module:"vs/workbench/contrib/testing/common/testProfileService.ts".to_string(),
							Line:Some(19),
							SourceSHA256:"45e8c0ab9b26b260d431614d93ed429de3d0c4aa75ec6969e0babeb0bd55fd5a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TestResultService".to_string(),

						TS:"\tTestResultService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"testResultService".to_string(),
							Symbol:"ITestResultService".to_string(),
							Module:"vs/workbench/contrib/testing/common/testResultService.ts".to_string(),
							Line:Some(73),
							SourceSHA256:"4e87bea1ef85506cbe02481a4d516bcdabfd497b20bac65f1359fcf0da745859".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TestResults".to_string(),

						TS:"\tTestResults?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"testResultService".to_string(),
							Symbol:"ITestResultService".to_string(),
							Module:"vs/workbench/contrib/testing/common/testResultService.ts".to_string(),
							Line:Some(73),
							SourceSHA256:"4e87bea1ef85506cbe02481a4d516bcdabfd497b20bac65f1359fcf0da745859".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Configuration".to_string(),

						TS:"\tConfiguration?: { reloadConfiguration?: () => unknown };".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"configurationService".to_string(),
							Symbol:"IConfigurationService".to_string(),
							Module:"vs/platform/configuration/common/configuration.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"d4697b2d545924bc8d285f4ace61673dcad9d2e727230e7eb29b03ebaba4d5cc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TextFile".to_string(),

						TS:"\t/** `ITextFileService` short alias; same instance as `TextFileService`. */\n\tTextFile?: CelTextFileServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"textFileService".to_string(),
							Symbol:"ITextFileService".to_string(),
							Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
							Line:Some(23),
							SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TextFileService".to_string(),

						TS:"\t/** `ITextFileService` canonical key; Sky's save/saveAs handlers look it up first. */\n\tTextFileService?: CelTextFileServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"textFileService".to_string(),
							Symbol:"ITextFileService".to_string(),
							Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
							Line:Some(23),
							SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"textFileService".to_string(),

						TS:"\t/** Lowercase alias of `TextFileService`. */\n\ttextFileService?: CelTextFileServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"textFileService".to_string(),
							Symbol:"ITextFileService".to_string(),
							Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
							Line:Some(23),
							SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"CodeEditor".to_string(),

						TS:"\tCodeEditor?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"codeEditorService".to_string(),
							Symbol:"ICodeEditorService".to_string(),
							Module:"vs/editor/browser/services/codeEditorService.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"083b1f50817962fbe2ed5323a13365513ebec0709ae002dafefaa044bbf5ba0a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"CodeEditorService".to_string(),

						TS:"\tCodeEditorService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"codeEditorService".to_string(),
							Symbol:"ICodeEditorService".to_string(),
							Module:"vs/editor/browser/services/codeEditorService.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"083b1f50817962fbe2ed5323a13365513ebec0709ae002dafefaa044bbf5ba0a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Tasks".to_string(),

						TS:"\tTasks?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"taskService".to_string(),
							Symbol:"ITaskService".to_string(),
							Module:"vs/workbench/contrib/tasks/common/taskService.ts".to_string(),
							Line:Some(28),
							SourceSHA256:"04ae32d0ae5dfa61cffbfa88cac3a677706f50e0775dfd8ace7d130c000d16da".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"TaskService".to_string(),

						TS:"\tTaskService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"taskService".to_string(),
							Symbol:"ITaskService".to_string(),
							Module:"vs/workbench/contrib/tasks/common/taskService.ts".to_string(),
							Line:Some(28),
							SourceSHA256:"04ae32d0ae5dfa61cffbfa88cac3a677706f50e0775dfd8ace7d130c000d16da".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Debug".to_string(),

						TS:"\tDebug?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"debugService".to_string(),
							Symbol:"IDebugService".to_string(),
							Module:"vs/workbench/contrib/debug/common/debug.ts".to_string(),
							Line:Some(1170),
							SourceSHA256:"bcf3cd267e71709056b84366cd3b6920398180ff540a1451d46b67220fa6acf2".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"CustomEditor".to_string(),

						TS:"\tCustomEditor?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"customEditorService".to_string(),
							Symbol:"ICustomEditorService".to_string(),
							Module:"vs/workbench/contrib/customEditor/common/customEditor.ts".to_string(),
							Line:Some(19),
							SourceSHA256:"4027d43194b222e4b42b3bddfca61acb5390c8fb4f913903f6a3f9efcd3f83af".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"WebviewPanels".to_string(),

						TS:"\tWebviewPanels?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"webviewEditorService".to_string(),
							Symbol:"IWebviewWorkbenchService".to_string(),
							Module:"vs/workbench/contrib/webviewPanel/browser/webviewWorkbenchService.ts".to_string(),
							Line:Some(29),
							SourceSHA256:"83a46fc766d214d3c928102546d09909de93c9c434fe843aec218cd77063410c".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"WebviewViews".to_string(),

						TS:"\tWebviewViews?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"webviewViewService".to_string(),
							Symbol:"IWebviewViewService".to_string(),
							Module:"vs/workbench/contrib/webviewView/browser/webviewViewService.ts".to_string(),
							Line:Some(72),
							SourceSHA256:"764515c2174a9896214b0f7501ce70b186ab3dda9e07a2c59148ee65bb99d782".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Webview".to_string(),

						TS:"\t/** `IWebviewService`: creates the webview elements Sky mounts in editor inset view zones. */\n\tWebview?: CelWebviewServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"webviewService".to_string(),
							Symbol:"IWebviewService".to_string(),
							Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
							Line:Some(38),
							SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"WebviewService".to_string(),

						TS:"\tWebviewService?: CelWebviewServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"webviewService".to_string(),
							Symbol:"IWebviewService".to_string(),
							Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
							Line:Some(38),
							SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Comment".to_string(),

						TS:"\t/** `ICommentService`: registers bridge controllers and paints mirrored threads in the Comments viewlet. */\n\tComment?: CelCommentServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"commentService".to_string(),
							Symbol:"ICommentService".to_string(),
							Module:"vs/workbench/contrib/comments/browser/commentService.ts".to_string(),
							Line:Some(28),
							SourceSHA256:"29ad7c0ed2027f8c0b7d6941f015c6d30819e03f8102fa7ae10cbcc4dc610323".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"CommentService".to_string(),

						TS:"\tCommentService?: CelCommentServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"commentService".to_string(),
							Symbol:"ICommentService".to_string(),
							Module:"vs/workbench/contrib/comments/browser/commentService.ts".to_string(),
							Line:Some(28),
							SourceSHA256:"29ad7c0ed2027f8c0b7d6941f015c6d30819e03f8102fa7ae10cbcc4dc610323".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ChatAgent".to_string(),

						TS:"\tChatAgent?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"chatAgentService".to_string(),
							Symbol:"IChatAgentService".to_string(),
							Module:"vs/workbench/contrib/chat/common/participants/chatAgents.ts".to_string(),
							Line:Some(228),
							SourceSHA256:"001683d139455b29a84c842399bf621422e053247071074e590734f9fd9b2726".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ChatAgentService".to_string(),

						TS:"\tChatAgentService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"chatAgentService".to_string(),
							Symbol:"IChatAgentService".to_string(),
							Module:"vs/workbench/contrib/chat/common/participants/chatAgents.ts".to_string(),
							Line:Some(228),
							SourceSHA256:"001683d139455b29a84c842399bf621422e053247071074e590734f9fd9b2726".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Chat".to_string(),

						TS:"\tChat?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"IChatService".to_string(),
							Symbol:"IChatService".to_string(),
							Module:"vs/workbench/contrib/chat/common/chatService/chatService.ts".to_string(),
							Line:Some(2292),
							SourceSHA256:"5fb385bea8655cfb94e002818a84f607f23e001da264a787138e453af0b75e70".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ChatService".to_string(),

						TS:"\tChatService?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"IChatService".to_string(),
							Symbol:"IChatService".to_string(),
							Module:"vs/workbench/contrib/chat/common/chatService/chatService.ts".to_string(),
							Line:Some(2292),
							SourceSHA256:"5fb385bea8655cfb94e002818a84f607f23e001da264a787138e453af0b75e70".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Emitter".to_string(),

						TS:"\tEmitter?: new () => unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/base/common/event.ts#Emitter".to_string(),
							Symbol:"".to_string(),
							Module:"vs/base/common/event.ts".to_string(),
							Line:Some(1170),
							SourceSHA256:"ca7ac64d30fe41cbc6911abbcb66bb3598acd1d32cc88342649e09b7a092c6d1".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Disposable".to_string(),

						TS:"\tDisposable?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/base/common/lifecycle.ts#IDisposable".to_string(),
							Symbol:"".to_string(),
							Module:"vs/base/common/lifecycle.ts".to_string(),
							Line:Some(312),
							SourceSHA256:"02c05f80cd32275085c014b243a7461fa44c509627401cc7fc087f4db27dcc6c".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ToDisposable".to_string(),

						TS:"\tToDisposable?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/base/common/lifecycle.ts#IDisposable".to_string(),
							Symbol:"".to_string(),
							Module:"vs/base/common/lifecycle.ts".to_string(),
							Line:Some(312),
							SourceSHA256:"02c05f80cd32275085c014b243a7461fa44c509627401cc7fc087f4db27dcc6c".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ResourceTree".to_string(),

						TS:"\tResourceTree?: new (...args: unknown[]) => unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/base/common/resourceTree.ts#ResourceTree".to_string(),
							Symbol:"".to_string(),
							Module:"vs/base/common/resourceTree.ts".to_string(),
							Line:Some(78),
							SourceSHA256:"455911705a95c2d99284c12f3f67568f45728c7e4e30e95a87eabdfe47cc9000".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"URIIdentity".to_string(),

						TS:"\tURIIdentity?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"IUriIdentityService".to_string(),
							Symbol:"IUriIdentityService".to_string(),
							Module:"vs/platform/uriIdentity/common/uriIdentity.ts".to_string(),
							Line:Some(11),
							SourceSHA256:"9b20fdf6ec5a5fcdcb177de6a59afe3b2d2a2facd3e13a78635709667462e022".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"VSBuffer".to_string(),

						TS:"\tVSBuffer?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/base/common/buffer.ts#VSBuffer".to_string(),
							Symbol:"".to_string(),
							Module:"vs/base/common/buffer.ts".to_string(),
							Line:Some(35),
							SourceSHA256:"1d2956e77519d1d2d456107b927df740443c3b02ce790d02bd2485ed1af64e8f".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"WorkbenchTheme".to_string(),

						TS:"\tWorkbenchTheme?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/workbench/services/themes/common/workbenchThemeService.ts#IWorkbenchThemeService".to_string(),
							Symbol:"".to_string(),
							Module:"vs/workbench/services/themes/common/workbenchThemeService.ts".to_string(),
							Line:Some(411),
							SourceSHA256:"7745fe86d200595a80876b2438c51c55c16c3c886a266eebc085c526aeb33c0a".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Theme".to_string(),

						TS:"\tTheme?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"themeService".to_string(),
							Symbol:"IThemeService".to_string(),
							Module:"vs/platform/theme/common/themeService.ts".to_string(),
							Line:Some(17),
							SourceSHA256:"6a2b778a6cb55e64715285d0059ecee78451a142cefdab19d233bc8fb2360fcd".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Workspace".to_string(),

						TS:"\tWorkspace?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/platform/workspace/common/workspace.ts#Workspace".to_string(),
							Symbol:"".to_string(),
							Module:"vs/platform/workspace/common/workspace.ts".to_string(),
							Line:Some(396),
							SourceSHA256:"a9f52efb113f4481c493cb913ca56a024f0a5d1fd8b8c78515a6effdaf7643c1".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"WorkspaceTrust".to_string(),

						TS:"\tWorkspaceTrust?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"workspaceTrustManagementService".to_string(),
							Symbol:"IWorkspaceTrustManagementService".to_string(),
							Module:"vs/platform/workspace/common/workspaceTrust.ts".to_string(),
							Line:Some(62),
							SourceSHA256:"a01de0091a55a23968475eef16a3fa4c65370cf25b618aa8715fb81b279190e8".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Lifecycle".to_string(),

						TS:"\tLifecycle?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"lifecycleService".to_string(),
							Symbol:"ILifecycleService".to_string(),
							Module:"vs/workbench/services/lifecycle/common/lifecycle.ts".to_string(),
							Line:Some(10),
							SourceSHA256:"7455f3556b49bd8f525fe007c961629103309fd1a56b8ae307d5f7bf30821cb5".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Layout".to_string(),

						TS:"\tLayout?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"layoutService".to_string(),
							Symbol:"ILayoutService".to_string(),
							Module:"vs/platform/layout/browser/layoutService.ts".to_string(),
							Line:Some(11),
							SourceSHA256:"7dddc80c3b1db7eb363ba263dd7b7dba5168f771ef4fa5f4922cd3b450c83104".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Storage".to_string(),

						TS:"\tStorage?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"storageService".to_string(),
							Symbol:"IStorageService".to_string(),
							Module:"vs/platform/storage/common/storage.ts".to_string(),
							Line:Some(19),
							SourceSHA256:"9a9a4232ac8bbf8c7d96c0522b020e7f85ef45e6c6a4b900af55059b5258d781".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Product".to_string(),

						TS:"\tProduct?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"productService".to_string(),
							Symbol:"IProductService".to_string(),
							Module:"vs/platform/product/common/productService.ts".to_string(),
							Line:Some(9),
							SourceSHA256:"ecee8e20e20f0b0ac4f0dbbb0e9895674d6105eec70a1c80efd6b004eef6f503".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Keybinding".to_string(),

						TS:"\tKeybinding?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"keybindingService".to_string(),
							Symbol:"IKeybindingService".to_string(),
							Module:"vs/platform/keybinding/common/keybinding.ts".to_string(),
							Line:Some(47),
							SourceSHA256:"9117b4f9b1566f70cceaa40f204f6397ce0f67ba151d5179662b3bc3ee910399".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"File".to_string(),

						TS:"\tFile?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"fileService".to_string(),
							Symbol:"IFileService".to_string(),
							Module:"vs/platform/files/common/files.ts".to_string(),
							Line:Some(26),
							SourceSHA256:"c8472cca3f2dde1813d543c2e939248f8b3053c32fd6c79cb9c9dd9470a13819".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"FileDialog".to_string(),

						TS:"\t/** `IFileDialogService` from `vs/platform/dialogs/common/dialogs.js`. */\n\tFileDialog?: CelFileDialogServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"fileDialogService".to_string(),
							Symbol:"IFileDialogService".to_string(),
							Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
							Line:Some(545),
							SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"FileDialogService".to_string(),

						TS:"\t/** Canonical alias of `FileDialog`. */\n\tFileDialogService?: CelFileDialogServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"fileDialogService".to_string(),
							Symbol:"IFileDialogService".to_string(),
							Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
							Line:Some(545),
							SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Dialog".to_string(),

						TS:"\t/** `IDialogService` from `vs/platform/dialogs/common/dialogs.js`. */\n\tDialog?: CelDialogServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"dialogService".to_string(),
							Symbol:"IDialogService".to_string(),
							Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
							Line:Some(296),
							SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"DialogService".to_string(),

						TS:"\t/** Canonical alias of `Dialog`. */\n\tDialogService?: CelDialogServiceLike;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"dialogService".to_string(),
							Symbol:"IDialogService".to_string(),
							Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
							Line:Some(296),
							SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Host".to_string(),

						TS:"\tHost?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"hostService".to_string(),
							Symbol:"IHostService".to_string(),
							Module:"vs/workbench/services/host/browser/host.ts".to_string(),
							Line:Some(13),
							SourceSHA256:"fbbd9b17bd4ea9a7585975fe418fd110c1285c6d0c95824859a2be2422371b30".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Extension".to_string(),

						TS:"\tExtension?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"extensionService".to_string(),
							Symbol:"IExtensionService".to_string(),
							Module:"vs/workbench/services/extensions/common/extensions.ts".to_string(),
							Line:Some(39),
							SourceSHA256:"c71ed7d001729f3973c201363fe8469f520f65884ef5342b824dee2d9195161e".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"PaneComposite".to_string(),

						TS:"\tPaneComposite?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/workbench/browser/panecomposite.ts#PaneComposite".to_string(),
							Symbol:"".to_string(),
							Module:"vs/workbench/browser/panecomposite.ts".to_string(),
							Line:Some(27),
							SourceSHA256:"b5d4f0aa7511c29a4dd46acdd680fa63e21f823cc72ed15f1c2adf60a0f7fc50".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ViewDescriptor".to_string(),

						TS:"\tViewDescriptor?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"viewDescriptorService".to_string(),
							Symbol:"IViewDescriptorService".to_string(),
							Module:"vs/workbench/common/views.ts".to_string(),
							Line:Some(612),
							SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Activity".to_string(),

						TS:"\tActivity?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"activityService".to_string(),
							Symbol:"IActivityService".to_string(),
							Module:"vs/workbench/services/activity/common/activity.ts".to_string(),
							Line:Some(32),
							SourceSHA256:"25026b934aa4f5b0575ad42ed28b0e2711d6563b23229f67c5598151c6e93e1d".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ContextKey".to_string(),

						TS:"\tContextKey?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"contextKeyService".to_string(),
							Symbol:"IContextKeyService".to_string(),
							Module:"vs/platform/contextkey/common/contextkey.ts".to_string(),
							Line:Some(2071),
							SourceSHA256:"dedfce79eb9fa2662d0a71e2b87e3514043844a68b24d6cf6e1d5396037d035c".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"Clipboard".to_string(),

						TS:"\tClipboard?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"clipboardService".to_string(),
							Symbol:"IClipboardService".to_string(),
							Module:"vs/platform/clipboard/common/clipboardService.ts".to_string(),
							Line:Some(9),
							SourceSHA256:"9bab0ace17d779847031be121a1e064a131a27c88e5960e1a1a65db34e8e541f".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ViewRegistrySnapshot".to_string(),

						TS:"\tViewRegistrySnapshot?: () => {\n\t\tcontainers: number;\n\n\t\tviews: number;\n\n\t\tcontainerSample?: string[];\n\n\t\tviewSample?: string[];\n\t};".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"viewDescriptorService".to_string(),
							Symbol:"IViewDescriptorService".to_string(),
							Module:"vs/workbench/common/views.ts".to_string(),
							Line:Some(612),
							SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"AISettingsSearch".to_string(),

						TS:"\tAISettingsSearch?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"IAiSettingsSearchService".to_string(),
							Symbol:"IAiSettingsSearchService".to_string(),
							Module:"vs/workbench/services/aiSettingsSearch/common/aiSettingsSearch.ts".to_string(),
							Line:Some(11),
							SourceSHA256:"f763bcd8e8daea67da6ca4ffab1221f89c9a43d85497d601c3c80f4791f2f7f8".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"ApplyTestCoverage".to_string(),

						TS:"\tApplyTestCoverage?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"ConfigurationResolver".to_string(),

						TS:"\tConfigurationResolver?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"configurationResolverService".to_string(),
							Symbol:"IConfigurationResolverService".to_string(),
							Module:"vs/workbench/services/configurationResolver/common/configurationResolver.ts".to_string(),
							Line:Some(14),
							SourceSHA256:"ca94ac5981d404024229dd2d8943f43401cded5762714e64d348882ad40396c5".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"DataChannel".to_string(),

						TS:"\tDataChannel?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"dataChannelService".to_string(),
							Symbol:"IDataChannelService".to_string(),
							Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
							Line:Some(12),
							SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"DataChannelService".to_string(),

						TS:"\tDataChannelService?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"dataChannelService".to_string(),
							Symbol:"IDataChannelService".to_string(),
							Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
							Line:Some(12),
							SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"EditorResolver".to_string(),

						TS:"\tEditorResolver?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"editorResolverService".to_string(),
							Symbol:"IEditorResolverService".to_string(),
							Module:"vs/workbench/services/editor/common/editorResolverService.ts".to_string(),
							Line:Some(26),
							SourceSHA256:"3d8b5661ed7a2ce14cf91437a9e655f4b6fe5573c36724e42403382ee488c59d".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"RegisteredEditorPriority".to_string(),

						TS:"\tRegisteredEditorPriority?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"schemas".to_string(),
							ID:"vs/workbench/services/editor/common/editorResolverService.ts#RegisteredEditorPriority".to_string(),
							Symbol:"".to_string(),
							Module:"vs/workbench/services/editor/common/editorResolverService.ts".to_string(),
							Line:Some(145),
							SourceSHA256:"3d8b5661ed7a2ce14cf91437a9e655f4b6fe5573c36724e42403382ee488c59d".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"IFileCoverage".to_string(),

						TS:"\tIFileCoverage?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"InlineCompletionsUnification".to_string(),

						TS:"\tInlineCompletionsUnification?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"inlineCompletionsUnificationService".to_string(),
							Symbol:"IInlineCompletionsUnificationService".to_string(),
							Module:"vs/workbench/services/inlineCompletions/common/inlineCompletionsUnification.ts".to_string(),
							Line:Some(20),
							SourceSHA256:"d1fca51f080ec8245a44c88b680f3c4191c29e67ebb954e69934c1f7cc1a02dc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"InlineCompletionsUnificationService".to_string(),

						TS:"\tInlineCompletionsUnificationService?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"inlineCompletionsUnificationService".to_string(),
							Symbol:"IInlineCompletionsUnificationService".to_string(),
							Module:"vs/workbench/services/inlineCompletions/common/inlineCompletionsUnification.ts".to_string(),
							Line:Some(20),
							SourceSHA256:"d1fca51f080ec8245a44c88b680f3c4191c29e67ebb954e69934c1f7cc1a02dc".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"LinkPresentation".to_string(),

						TS:"\tLinkPresentation?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"linkPresentationService".to_string(),
							Symbol:"ILinkPresentationService".to_string(),
							Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
							Line:Some(31),
							SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"LinkPresentationService".to_string(),

						TS:"\tLinkPresentationService?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"linkPresentationService".to_string(),
							Symbol:"ILinkPresentationService".to_string(),
							Module:"vs/platform/dataChannel/common/dataChannel.ts".to_string(),
							Line:Some(31),
							SourceSHA256:"e0a9994cee000a0b7cf2e22ab6f3a46b91be976861427f334109aae3bb79c333".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"LiveTestResult".to_string(),

						TS:"\tLiveTestResult?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"ObservableValue".to_string(),

						TS:"\tObservableValue?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"ProblemMatcherRegistry".to_string(),

						TS:"\tProblemMatcherRegistry?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"Range".to_string(),

						TS:"\tRange?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"TestCoverage".to_string(),

						TS:"\tTestCoverage?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"TestLiveTestResult".to_string(),

						TS:"\tTestLiveTestResult?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"Title".to_string(),

						TS:"\tTitle?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"titleService".to_string(),
							Symbol:"ITitleService".to_string(),
							Module:"vs/workbench/services/title/browser/titleService.ts".to_string(),
							Line:Some(11),
							SourceSHA256:"66a0d3dbeb6bbe4771b791c334096f67821e28843338f53d545cb58e7541db1d".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"UndoRedo".to_string(),

						TS:"\tUndoRedo?: unknown;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"undoRedoService".to_string(),
							Symbol:"IUndoRedoService".to_string(),
							Module:"vs/platform/undoRedo/common/undoRedo.ts".to_string(),
							Line:Some(10),
							SourceSHA256:"4dec7d09a00032a0702ecb815223b4bf78fc8705bbf26b4896b64d52e82a5b75".to_string(),
						}),

						FactMember:None,
					},

					BagKey {
						Name:"observableValue".to_string(),

						TS:"\tobservableValue?: unknown;".to_string(),

						Fact:None,

						FactMember:None,
					},

					BagKey {
						Name:"WorkingCopy".to_string(),

						TS:"\tWorkingCopy?: Record<string, unknown>;".to_string(),

						Fact:Some(FactRef {
							Table:"services".to_string(),
							ID:"workingCopyService".to_string(),
							Symbol:"IWorkingCopyService".to_string(),
							Module:"vs/workbench/services/workingCopy/common/workingCopyService.ts".to_string(),
							Line:Some(15),
							SourceSHA256:"d8cc788cc9777c8cf2337a7d4e4677740e5d2b290dceb963c1f2f65d60b5f0bc".to_string(),
						}),

						FactMember:None,
					},
				],
			},

			Row {
				Name:"CelTextFileServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `ITextFileService` the Sky bridge calls to save by URI. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/textfile/common/textfiles.ts#ITextFileService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/textfile/common/textfiles.ts".to_string(),
					Line:Some(25),
					SourceSHA256:"9c23fbd414a2666f742ee0c6706627eae46145065bce197e973646bd967fd0fc".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Save the resource's working copy; resolves the saved URI or `undefined`. */\n\tsave?: (Resource: unknown, Options?: unknown) => Promise<unknown>;".to_string(),

						FactMember:Some("save".to_string()),
					},

					Member {
						TS:"\t/** Save the resource under a new target; resolves the target URI or `undefined` when cancelled. */\n\tsaveAs?: (\n\t\tSource: unknown,\n\n\t\tTarget?: unknown,\n\n\t\tOptions?: unknown,\n\t) => Promise<unknown>;".to_string(),

						FactMember:Some("saveAs".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelFileDialogServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * The subset of `IFileDialogService` the Sky bridge calls. Both methods take\n * the workbench `IOpenDialogOptions`/`ISaveDialogOptions` shape\n * (`title`, `defaultUri`, `filters`, `canSelectFiles`, `canSelectFolders`,\n * `canSelectMany`, `openLabel`/`saveLabel`) and resolve to `URI` objects, so\n * Sky converts the result back to filesystem path strings for Mountain.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/dialogs/common/dialogs.ts#IFileDialogService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
					Line:Some(550),
					SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Show the workbench open dialog; `undefined` when cancelled. */\n\tshowOpenDialog?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<unknown[] | undefined>;".to_string(),

						FactMember:Some("showOpenDialog".to_string()),
					},

					Member {
						TS:"\t/** Show the workbench save dialog; `undefined` when cancelled. */\n\tshowSaveDialog?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<unknown | undefined>;".to_string(),

						FactMember:Some("showSaveDialog".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelDialogServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * The subset of `IDialogService` the Sky bridge calls. `prompt` renders the\n * modal message dialog (`type`, `message`, `detail`, `title`, `buttons`,\n * `cancelButton`); its result is the chosen button's value or `undefined`.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/dialogs/common/dialogs.ts#IDialogService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/dialogs/common/dialogs.ts".to_string(),
					Line:Some(483),
					SourceSHA256:"a9555ead0552d95abdb5aaa3d4b0c78e011a68be4130d01721303ecc1b7ea526".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Show a modal prompt and resolve the pressed button's value. */\n\tprompt?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<{ result?: unknown } | unknown>;".to_string(),

						FactMember:Some("prompt".to_string()),
					},

					Member {
						TS:"\t/** Show a confirmation dialog. */\n\tconfirm?: (\n\t\tOptions: Record<string, unknown>,\n\t) => Promise<{ confirmed?: boolean } | unknown>;".to_string(),

						FactMember:Some("confirm".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelStatusbarEntryAccessor".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The accessor returned by `IStatusbarService.addEntry`. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/statusbar/browser/statusbar.ts#IStatusbarEntryAccessor".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/statusbar/browser/statusbar.ts".to_string(),
					Line:Some(232),
					SourceSHA256:"4237db95f7c771035d8fac3a37572909423cc18c4c796d1d00b2c97a0c06c9c3".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Replace the entry. */\n\tupdate(Entry: unknown): void;".to_string(),

						FactMember:Some("update".to_string()),
					},

					Member {
						TS:"\t/** Remove the entry. */\n\tdispose(): void;".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelStatusbarServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IStatusbarService` the Sky bridge writes to. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/statusbar/browser/statusbar.ts#IStatusbarService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/statusbar/browser/statusbar.ts".to_string(),
					Line:Some(17),
					SourceSHA256:"4237db95f7c771035d8fac3a37572909423cc18c4c796d1d00b2c97a0c06c9c3".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Add an entry under `<ID>` and return its accessor. */\n\taddEntry(\n\t\tEntry: unknown,\n\n\t\tID: string,\n\n\t\tAlignment: number,\n\n\t\tPriority?: number,\n\t): CelStatusbarEntryAccessor;".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelCommandServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `ICommandService` the Sky bridge calls. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/commands/common/commands.ts#ICommandService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/commands/common/commands.ts".to_string(),
					Line:Some(22),
					SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Execute command `<ID>` with `<Args>`. */\n\texecuteCommand<T = unknown>(ID: string, ...Args: unknown[]): Promise<T>;".to_string(),

						FactMember:Some("executeCommand".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelCommandRegistryLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `CommandsRegistry` the Sky bridge calls. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/commands/common/commands.ts#ICommandRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/commands/common/commands.ts".to_string(),
					Line:Some(58),
					SourceSHA256:"984d4678241a6481952690fa6cffb0304896a5cd2c3cd84ad1b5fa56f8eb649b".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Register a command handler; the returned disposable unregisters it. */\n\tregisterCommand(\n\t\tID: string,\n\n\t\tHandler: (...Args: unknown[]) => unknown,\n\t): { dispose(): void };".to_string(),

						FactMember:Some("registerCommand".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelQuickDiffServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IQuickDiffService` the Sky bridge registers providers with. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/scm/common/quickDiff.ts#IQuickDiffService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
					Line:Some(104),
					SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Register a quick-diff provider; the returned disposable unregisters it. */\n\taddQuickDiffProvider(\n\t\tProvider: CelQuickDiffProviderRegistration,\n\t): CelQuickDiffRegistration | undefined;".to_string(),

						FactMember:Some("addQuickDiffProvider".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelQuickDiffRegistration".to_string(),

				Kind:"Derived".to_string(),

				Doc:"/** The disposable returned by `IQuickDiffService.addQuickDiffProvider`. */".to_string(),

				Fact:None,

				Derived:Some(Derived {
					From:vec![
						FactRef {
							Table:"schemas".to_string(),
							ID:"vs/base/common/lifecycle.ts#IDisposable".to_string(),
							Symbol:"".to_string(),
							Module:"vs/base/common/lifecycle.ts".to_string(),
							Line:Some(312),
							SourceSHA256:"02c05f80cd32275085c014b243a7461fa44c509627401cc7fc087f4db27dcc6c".to_string(),
						},
					],

					Why:"Disposable returned by IQuickDiffService.addQuickDiffProvider; Sky only calls dispose().".to_string(),
				}),

				Members:vec![
					Member {
						TS:"\t/** Unregister the provider; absent on a host that returns a bare handle. */\n\tdispose?: () => void;".to_string(),

						FactMember:Some("dispose".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelQuickDiffProviderRegistration".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The quick-diff provider shape registered with `IQuickDiffService`. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/scm/common/quickDiff.ts#QuickDiffProvider".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/scm/common/quickDiff.ts".to_string(),
					Line:Some(71),
					SourceSHA256:"72145b7459dba5639f980136699857ad2f34e5e33ca53816c14effbc14a68cdc".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tid: string;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tlabel: string;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\trootUri: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tkind?: string;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tselector?: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tgetOriginalResource: (Uri: unknown) => unknown;".to_string(),

						FactMember:Some("getOriginalResource".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelSearchServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `ISearchService` the Sky bridge writes to. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/search/common/search.ts#ISearchService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/search/common/search.ts".to_string(),
					Line:Some(50),
					SourceSHA256:"3bfcbfce5f2827e8739e7f4257bd6ab406ceefa9b6162259108336a9ee7efdc7".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Register a search result provider for `<Scheme>` and `<Type>`. */\n\tregisterSearchResultProvider(\n\t\tScheme: string,\n\n\t\tType: number,\n\n\t\tProvider: unknown,\n\t): { dispose(): void };".to_string(),

						FactMember:Some("registerSearchResultProvider".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelOutputChannelLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IOutputChannel` the Sky bridge writes to. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/output/common/output.ts#IOutputChannel".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/output/common/output.ts".to_string(),
					Line:Some(161),
					SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Append text. */\n\tappend?(Text: string): void;".to_string(),

						FactMember:Some("append".to_string()),
					},

					Member {
						TS:"\t/** Clear the channel. */\n\tclear?(): void;".to_string(),

						FactMember:Some("clear".to_string()),
					},

					Member {
						TS:"\t/** Replace the content. */\n\treplace?(Text: string): void;".to_string(),

						FactMember:Some("replace".to_string()),
					},

					Member {
						TS:"\t/** Dispose the channel. */\n\tdispose?(): void;".to_string(),

						FactMember:Some("dispose".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelOutputServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IOutputService` the Sky bridge reads. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/output/common/output.ts#IOutputService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/output/common/output.ts".to_string(),
					Line:Some(76),
					SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Return the live channel for `<ID>`. */\n\tgetChannel?(ID: string): CelOutputChannelLike | undefined;".to_string(),

						FactMember:Some("getChannel".to_string()),
					},

					Member {
						TS:"\t/** Reveal the Output view on `<ID>`. */\n\tshowChannel?(ID: string, PreserveFocus?: boolean): Promise<void> | void;".to_string(),

						FactMember:Some("showChannel".to_string()),
					},

					Member {
						TS:"\t/** List known channel descriptors. */\n\tgetChannelDescriptors?(): unknown[];".to_string(),

						FactMember:Some("getChannelDescriptors".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelOutputChannelRegistryLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IOutputChannelRegistry` the Sky bridge writes to. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/output/common/output.ts#IOutputChannelRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/output/common/output.ts".to_string(),
					Line:Some(245),
					SourceSHA256:"25cf73386b42fec89bce74ef1992f13e2088bcc26f6ac39746c3a01869f9eec5".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Register a channel descriptor; `IOutputService` then creates the live channel. */\n\tregisterChannel?(Descriptor: {\n\t\tid: string;\n\n\t\tlabel: string;\n\n\t\tlog: boolean;\n\t}): void;".to_string(),

						FactMember:Some("registerChannel".to_string()),
					},

					Member {
						TS:"\t/** Look up a descriptor. */\n\tgetChannel?(ID: string): unknown;".to_string(),

						FactMember:Some("getChannel".to_string()),
					},

					Member {
						TS:"\t/** List descriptors. */\n\tgetChannels?(): unknown[];".to_string(),

						FactMember:Some("getChannels".to_string()),
					},

					Member {
						TS:"\t/** Remove a channel. */\n\tremoveChannel?(ID: string): void;".to_string(),

						FactMember:Some("removeChannel".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelViewsServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IViewsService` the Sky bridge reads. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/views/common/viewsService.ts#IViewsService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/views/common/viewsService.ts".to_string(),
					Line:Some(13),
					SourceSHA256:"5260146f5064ed2b747ffaf68ec234de48562539ab28c99e365b6698f67d8033".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Open (and optionally focus) a view. */\n\topenView?(ID: string, Focus?: boolean): Promise<unknown> | unknown;".to_string(),

						FactMember:Some("openView".to_string()),
					},

					Member {
						TS:"\t/** Whether a view is visible. */\n\tisViewVisible?(ID: string): boolean;".to_string(),

						FactMember:Some("isViewVisible".to_string()),
					},

					Member {
						TS:"\t/** Return the active view with `<ID>`. */\n\tgetActiveViewWithId?(ID: string): unknown;".to_string(),

						FactMember:Some("getActiveViewWithId".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelDecorationsServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IDecorationsService` the Sky bridge probes. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/decorations/common/decorations.ts#IDecorationsService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/decorations/common/decorations.ts".to_string(),
					Line:Some(72),
					SourceSHA256:"1e4e724e7ac87a549c6d1a6b3e0d36a202faa7360551f5d9728ff12cdb4f34fb".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Register a resource decoration provider. */\n\tregisterDecorationsProvider?(Provider: unknown): { dispose(): void };".to_string(),

						FactMember:Some("registerDecorationsProvider".to_string()),
					},

					Member {
						TS:"\t/** Return the decoration for `<URI>`. */\n\tgetDecoration?(URI: unknown): unknown;".to_string(),

						FactMember:Some("getDecoration".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelEditorServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IEditorService` the Sky bridge reads. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/editor/common/editorService.ts#IEditorService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/editor/common/editorService.ts".to_string(),
					Line:Some(159),
					SourceSHA256:"7c10e22f0c39ffbfd1bdd765bb5f009e4ed22eecbf7b060b918cd88706d81a86".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Active editor input. */\n\tactiveEditor?: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Visible editor panes/controls. */\n\tvisibleEditorPanes?: unknown[];".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Open an editor input. */\n\topenEditor?(Input: unknown, Options?: unknown): Promise<unknown>;".to_string(),

						FactMember:Some("openEditor".to_string()),
					},

					Member {
						TS:"\t/** Subscribe to active-editor changes. */\n\tonDidActiveEditorChange?(Callback: (Editor: unknown) => void): {\n\t\tdispose(): void;\n\t};".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Close one editor in its group (vanilla `IEditorService.closeEditor`). */\n\tcloseEditor?(\n\t\tIdentifier: { editor: unknown; groupId: number | string },\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<unknown> | unknown;".to_string(),

						FactMember:Some("closeEditor".to_string()),
					},

					Member {
						TS:"\t/** Close several editors in their groups (vanilla `IEditorService.closeEditors`). */\n\tcloseEditors?(\n\t\tIdentifiers: ReadonlyArray<{\n\t\t\teditor: unknown;\n\n\t\t\tgroupId: number | string;\n\t\t}>,\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<unknown> | unknown;".to_string(),

						FactMember:Some("closeEditors".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelEditorGroupsServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * The subset of `IEditorGroupsService` the Sky bridge reads and closes\n * through. `groups`/`activeGroup` drive the tab snapshot; `group.closeEditors`\n * and `group.closeAllEditors` are the workbench tab close service used by\n * `InstallEditorOperations`' tab-close handlers, and `removeGroup` drops a\n * group after `closeAllEditors` empties it.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/editor/common/editorGroupsService.ts#IEditorGroupsService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/editor/common/editorGroupsService.ts".to_string(),
					Line:Some(871),
					SourceSHA256:"ce45e96dbad1db272f67fd448dda4dd2cf2b4cb6e8c2123659fc61688aa4fadd".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Live groups in the main editor part, in display order. */\n\treadonly groups?: ReadonlyArray<CelEditorGroupLike>;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** The focused group. */\n\treadonly activeGroup?: CelEditorGroupLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Resolve a group by numeric id. */\n\tgetGroup?(Identifier: number): CelEditorGroupLike | undefined;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Groups in the requested order (vanilla `GroupsOrder`). */\n\tgetGroups?(Order?: number): ReadonlyArray<CelEditorGroupLike>;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Drop a group (the workbench keeps the last root group). */\n\tremoveGroup?(Group: CelEditorGroupLike | number): void;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Subscribe to active-group changes. */\n\tonDidChangeActiveGroup?(\n\t\tCallback: (Group: CelEditorGroupLike) => void,\n\t): unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Subscribe to group additions. */\n\tonDidAddGroup?(Callback: (Group: CelEditorGroupLike) => void): unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Subscribe to group removals. */\n\tonDidRemoveGroup?(Callback: (Group: CelEditorGroupLike) => void): unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Subscribe to editor close events (`onDidCloseEditor`). */\n\tonDidCloseEditor?(Callback: (Event: unknown) => void): unknown;".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelEditorGroupLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IEditorGroup` the Sky bridge reads and closes through. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/services/editor/common/editorGroupsService.ts#IEditorGroup".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/services/editor/common/editorGroupsService.ts".to_string(),
					Line:Some(997),
					SourceSHA256:"ce45e96dbad1db272f67fd448dda4dd2cf2b4cb6e8c2123659fc61688aa4fadd".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Numeric group id. */\n\treadonly id?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** 0-based group index in the editor part. */\n\treadonly index?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Open editors (tabs) in display order. */\n\treadonly editors?: ReadonlyArray<unknown>;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Number of open editors. */\n\treadonly count?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Whether the group has no open editors. */\n\treadonly isEmpty?: boolean;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** The active editor input. */\n\treadonly activeEditor?: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Whether `Editor` is the active editor of this group. */\n\tisActive?(Editor: unknown): boolean;".to_string(),

						FactMember:Some("isActive".to_string()),
					},

					Member {
						TS:"\t/** Whether the tab at `Index` is sticky (pinned). */\n\tisSticky?(Index: number): boolean;".to_string(),

						FactMember:Some("isSticky".to_string()),
					},

					Member {
						TS:"\t/** Whether the tab at `Index` is pinned (preview flag). */\n\tisPinned?(Index: number): boolean;".to_string(),

						FactMember:Some("isPinned".to_string()),
					},

					Member {
						TS:"\t/** Close the given editors in this group. */\n\tcloseEditors?(\n\t\tEditors: unknown[],\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<boolean> | boolean;".to_string(),

						FactMember:Some("closeEditors".to_string()),
					},

					Member {
						TS:"\t/** Close one editor in this group. */\n\tcloseEditor?(\n\t\tEditor?: unknown,\n\n\t\tOptions?: { preserveFocus?: boolean; force?: boolean },\n\t): Promise<boolean> | boolean;".to_string(),

						FactMember:Some("closeEditor".to_string()),
					},

					Member {
						TS:"\t/** Close every editor in this group. */\n\tcloseAllEditors?(\n\t\tOptions?: Record<string, unknown>,\n\t): Promise<boolean> | boolean;".to_string(),

						FactMember:Some("closeAllEditors".to_string()),
					},

					Member {
						TS:"\t/** Subscribe to group-model changes (tab open/close/move/active). */\n\tonDidModelChange?(Callback: (Event: unknown) => void): unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Subscribe to moves between groups. */\n\tonDidMoveEditor?(Callback: (Event: unknown) => void): unknown;".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelLanguageFeatureRegistryLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of VS Code's `LanguageFeatureRegistry` the Sky bridge writes to. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
					Line:Some(56),
					SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Register a provider for `<Selector>`; the returned disposable unregisters it. */\n\tregister(\n\t\tSelector: { exclusive?: boolean; language?: string },\n\n\t\tProvider: unknown,\n\t): { dispose(): void };".to_string(),

						FactMember:Some("register".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelWorkspaceSymbolProviderRegistryLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * The subset of VS Code's `WorkspaceSymbolProviderRegistry` the Sky bridge\n * writes to. Unlike `LanguageFeatureRegistry` it is not selector-keyed:\n * `register(provider)` takes the provider as its only argument, and workbench\n * quick open (`getWorkspaceSymbols`) invokes\n * `provider.provideWorkspaceSymbols(query, token)` on every registered\n * provider.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/languageFeatureRegistry.ts#LanguageFeatureRegistry".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/languageFeatureRegistry.ts".to_string(),
					Line:Some(56),
					SourceSHA256:"e820def57b6761f4f62383316c12ee623e27c1672f12285092e42361ee6760f6".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Register a workspace-symbol provider; the returned disposable unregisters it. */\n\tregister(Provider: unknown): { dispose(): void };".to_string(),

						FactMember:Some("register".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelLanguageFeaturesServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * The subset of `ILanguageFeaturesService` the Sky bridge registers providers\n * on. Each field is a `LanguageFeatureRegistry` keyed by the workbench's\n * provider registry name; `InstallLanguageFeatures` registers wildcard\n * providers on the ones present.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/editor/common/services/languageFeatures.ts#ILanguageFeaturesService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/editor/common/services/languageFeatures.ts".to_string(),
					Line:Some(12),
					SourceSHA256:"5844acc736bedea1258aa19a8a45636f80a075c824d61fa3fccc6d2dc03bc4c0".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Completion provider registry. */\n\tcompletionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Hover provider registry. */\n\thoverProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Signature-help provider registry. */\n\tsignatureHelpProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Definition provider registry. */\n\tdefinitionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Type-definition provider registry. */\n\ttypeDefinitionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Implementation provider registry. */\n\timplementationProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Reference provider registry. */\n\treferenceProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Document-highlight provider registry. */\n\tdocumentHighlightProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Document-symbol provider registry. */\n\tdocumentSymbolProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Code-action provider registry. */\n\tcodeActionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Code-lens provider registry. */\n\tcodeLensProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Whole-document formatting provider registry. */\n\tdocumentFormattingEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Range-formatting provider registry. */\n\tdocumentRangeFormattingEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** On-type formatting provider registry. */\n\tonTypeFormattingEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Rename provider registry. */\n\trenameProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Document-link provider registry. */\n\tlinkProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Color provider registry. */\n\tcolorProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Folding-range provider registry. */\n\tfoldingRangeProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Declaration provider registry. */\n\tdeclarationProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Selection-range provider registry. */\n\tselectionRangeProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Inlay-hint provider registry. */\n\tinlayHintsProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Full-document semantic-token provider registry. */\n\tdocumentSemanticTokensProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Range semantic-token provider registry. */\n\tdocumentRangeSemanticTokensProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Linked-editing-range provider registry. */\n\tlinkedEditingRangeProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Evaluatable-expression provider registry. */\n\tevaluatableExpressionProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Inline-values provider registry. */\n\tinlineValuesProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Document-paste-edit provider registry. */\n\tdocumentPasteEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Document-drop-edit provider registry. */\n\tdocumentDropEditProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Inline-completion provider registry. */\n\tinlineCompletionsProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Multi-document-highlight provider registry. */\n\tmultiDocumentHighlightProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** New-symbol-names provider registry. */\n\tnewSymbolNamesProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Structural-diff provider registry. */\n\tstructuralDiffProvider?: CelLanguageFeatureRegistryLike;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/**\n\t * Call-hierarchy provider registry (published by `CELExposeAccessor` on\n\t * the service instance; `| undefined` makes the optional value explicit).\n\t */\n\tcallHierarchyProvider?: CelLanguageFeatureRegistryLike | undefined;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/**\n\t * Type-hierarchy provider registry (published by `CELExposeAccessor` on\n\t * the service instance; `| undefined` makes the optional value explicit).\n\t */\n\ttypeHierarchyProvider?: CelLanguageFeatureRegistryLike | undefined;".to_string(),

						FactMember:Some("readonly".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelTreeViewDragAndDropControllerLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `ITreeViewDragAndDropController` the Sky bridge attaches. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/common/views.ts#ITreeViewDragAndDropController".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/common/views.ts".to_string(),
					Line:Some(964),
					SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Mime types accepted on drop. */\n\treadonly dropMimeTypes: string[];".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Mime types provided on drag. */\n\treadonly dragMimeTypes: string[];".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Ask Cocoon for the drag payload. */\n\thandleDrag?(\n\t\tHandles: string[],\n\n\t\tOperationUuid: string,\n\n\t\tToken: unknown,\n\t): Promise<unknown>;".to_string(),

						FactMember:Some("handleDrag".to_string()),
					},

					Member {
						TS:"\t/** Tell Cocoon the drag operation ended. */\n\thandleDragEnd?(OperationUuid: string): void;".to_string(),

						FactMember:Some("handleDragEnd".to_string()),
					},

					Member {
						TS:"\t/** Forward a drop to Cocoon. */\n\thandleDrop?(\n\t\tTransfer: unknown,\n\n\t\tTarget: { handle?: string } | undefined,\n\n\t\tToken: unknown,\n\n\t\tOperationUuid?: string,\n\n\t\tSourceTreeId?: string,\n\n\t\tSourceTreeItemHandles?: string[],\n\t): Promise<void>;".to_string(),

						FactMember:Some("handleDrop".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelTreeViewLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `ITreeView` the Sky bridge reads and writes. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/common/views.ts#ITreeView".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/common/views.ts".to_string(),
					Line:Some(736),
					SourceSHA256:"b479051d00f57c9b3f47014b35d4dd66526b702b235c02bccf26cdd3e577bbd2".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Data provider attached by `InstallTreeView`. */\n\tdataProvider?: unknown;".to_string(),

						FactMember:Some("dataProvider".to_string()),
					},

					Member {
						TS:"\t/** Workbench drag/drop controller attached by `Bridge.ts`. */\n\tdragAndDropController?: CelTreeViewDragAndDropControllerLike;".to_string(),

						FactMember:Some("dragAndDropController".to_string()),
					},

					Member {
						TS:"\t/** Toolbar/selection flags applied from the create payload. */\n\tshowCollapseAllAction?: boolean;".to_string(),

						FactMember:Some("showCollapseAllAction".to_string()),
					},

					Member {
						TS:"\t/** Multi-select flag. */\n\tcanSelectMany?: boolean;".to_string(),

						FactMember:Some("canSelectMany".to_string()),
					},

					Member {
						TS:"\t/** Extension-managed checkbox flag. */\n\tmanuallyManageCheckboxes?: boolean;".to_string(),

						FactMember:Some("manuallyManageCheckboxes".to_string()),
					},

					Member {
						TS:"\t/** View title. */\n\ttitle?: string;".to_string(),

						FactMember:Some("title".to_string()),
					},

					Member {
						TS:"\t/** View description. */\n\tdescription?: string | undefined;".to_string(),

						FactMember:Some("description".to_string()),
					},

					Member {
						TS:"\t/** Empty-state message. */\n\tmessage?: unknown;".to_string(),

						FactMember:Some("message".to_string()),
					},

					Member {
						TS:"\t/** Re-render the view. */\n\trefresh?(\n\t\tTreeItems?: readonly unknown[],\n\n\t\tCheckboxesChanged?: readonly unknown[],\n\t): Promise<void>;".to_string(),

						FactMember:Some("refresh".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelURICtorLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of VS Code's `URI` class the Sky bridge calls. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/base/common/uri.ts#URI".to_string(),
					Symbol:"".to_string(),
					Module:"vs/base/common/uri.ts".to_string(),
					Line:Some(102),
					SourceSHA256:"c2460b3bd03c2a9d49e2069fb55141a45c67709cf9d686a4ff385dfb9fb04a70".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** Build a `file:` URI. */\n\tfile(Path: string): unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Parse a URI string. */\n\tparse(Value: string, Strict?: boolean): unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Build a URI from components. */\n\tfrom(Components: Record<string, unknown>): unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Revive a serialized `URIComponents` value. */\n\trevive?(Value: unknown): unknown;".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"InputBoxLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/quickinput/common/quickInput.ts#IInputBox".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
					Line:Some(755),
					SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tplaceholder?: string;".to_string(),

						FactMember:Some("placeholder".to_string()),
					},

					Member {
						TS:"\tprompt?: string;".to_string(),

						FactMember:Some("prompt".to_string()),
					},

					Member {
						TS:"\tvalue?: string;".to_string(),

						FactMember:Some("value".to_string()),
					},

					Member {
						TS:"\tvalueSelection?: [number, number];".to_string(),

						FactMember:Some("valueSelection".to_string()),
					},

					Member {
						TS:"\tpassword?: boolean;".to_string(),

						FactMember:Some("password".to_string()),
					},

					Member {
						TS:"\ttitle?: string;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tstep?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\ttotalSteps?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tignoreFocusOut?: boolean;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tenabled?: boolean;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tbusy?: boolean;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tseverity?: number;".to_string(),

						FactMember:Some("severity".to_string()),
					},

					Member {
						TS:"\tvalidationMessage?: string | { content: string; severity?: number };".to_string(),

						FactMember:Some("validationMessage".to_string()),
					},

					Member {
						TS:"\tbuttons?: QuickInputButtonLike[];".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tdispose: () => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidAccept: (Callback: () => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidHide: (Callback: () => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidChangeValue?: (Callback: (Value: string) => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidTriggerButton?: (Callback: (Button: any) => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\thide?: () => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tshow: () => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"QuickPickItemLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/quickinput/common/quickInput.ts#IQuickPickItem".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
					Line:Some(72),
					SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tlabel: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\thandle?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\ttype?: \"separator\" | \"item\";".to_string(),

						FactMember:Some("type".to_string()),
					},

					Member {
						TS:"\tdescription?: unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tdetail?: unknown;".to_string(),

						FactMember:Some("detail".to_string()),
					},

					Member {
						TS:"\tpicked?: boolean;".to_string(),

						FactMember:Some("picked".to_string()),
					},

					Member {
						TS:"\talwaysShow?: boolean;".to_string(),

						FactMember:Some("alwaysShow".to_string()),
					},

					Member {
						TS:"\ticonPath?: unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\ticonClass?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\ticonPathDto?: unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tresourceUri?: unknown;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\ttooltip?: unknown;".to_string(),

						FactMember:Some("tooltip".to_string()),
					},

					Member {
						TS:"\tbuttons?: QuickInputButtonLike[];".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"QuickPickLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/quickinput/common/quickInput.ts#IQuickPick".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
					Line:Some(524),
					SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tplaceholder?: string;".to_string(),

						FactMember:Some("placeholder".to_string()),
					},

					Member {
						TS:"\tprompt?: string;".to_string(),

						FactMember:Some("prompt".to_string()),
					},

					Member {
						TS:"\ttitle?: string;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tstep?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\ttotalSteps?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tmatchOnDescription?: boolean;".to_string(),

						FactMember:Some("matchOnDescription".to_string()),
					},

					Member {
						TS:"\tmatchOnDetail?: boolean;".to_string(),

						FactMember:Some("matchOnDetail".to_string()),
					},

					Member {
						TS:"\tsortByLabel?: boolean;".to_string(),

						FactMember:Some("sortByLabel".to_string()),
					},

					Member {
						TS:"\tcanSelectMany?: boolean;".to_string(),

						FactMember:Some("canSelectMany".to_string()),
					},

					Member {
						TS:"\tignoreFocusOut?: boolean;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tbusy?: boolean;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tvalue?: string;".to_string(),

						FactMember:Some("value".to_string()),
					},

					Member {
						TS:"\tvalueSelection?: [number, number];".to_string(),

						FactMember:Some("valueSelection".to_string()),
					},

					Member {
						TS:"\tseverity?: number;".to_string(),

						FactMember:Some("severity".to_string()),
					},

					Member {
						TS:"\tvalidationMessage?: string | { content: string; severity?: number };".to_string(),

						FactMember:Some("validationMessage".to_string()),
					},

					Member {
						TS:"\tbuttons?: QuickInputButtonLike[];".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\titems: QuickPickItemLike[];".to_string(),

						FactMember:Some("items".to_string()),
					},

					Member {
						TS:"\tactiveItems?: QuickPickItemLike[];".to_string(),

						FactMember:Some("activeItems".to_string()),
					},

					Member {
						TS:"\tselectedItems: QuickPickItemLike[];".to_string(),

						FactMember:Some("selectedItems".to_string()),
					},

					Member {
						TS:"\tdispose: () => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidAccept: (Callback: () => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidHide: (Callback: () => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidChangeValue?: (Callback: (Value: string) => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidTriggerButton?: (Callback: (Button: any) => void) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidChangeActive?: (\n\t\tCallback: (Items: QuickPickItemLike[]) => void,\n\t) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidChangeSelection?: (\n\t\tCallback: (Items: QuickPickItemLike[]) => void,\n\t) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidTriggerItemButton?: (\n\t\tCallback: (Event: {\n\t\t\titem: QuickPickItemLike;\n\n\t\t\tbutton: QuickInputButtonLike;\n\t\t}) => void,\n\t) => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\thide?: () => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tshow: () => void;".to_string(),

						FactMember:Some("readonly".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"QuickInputButtonLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/platform/quickinput/common/quickInput.ts#IQuickInputButton".to_string(),
					Symbol:"".to_string(),
					Module:"vs/platform/quickinput/common/quickInput.ts".to_string(),
					Line:Some(835),
					SourceSHA256:"630a5fdc89ad39e51855ea92061a3762cbdc50787a024c32d649478fb3167297".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\thandle?: number;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\ticonPath?: unknown;".to_string(),

						FactMember:Some("iconPath".to_string()),
					},

					Member {
						TS:"\ticonClass?: string;".to_string(),

						FactMember:Some("iconClass".to_string()),
					},

					Member {
						TS:"\ticonPathDto?: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\ttooltip?: string;".to_string(),

						FactMember:Some("tooltip".to_string()),
					},

					Member {
						TS:"\tlocation?: number;".to_string(),

						FactMember:Some("location".to_string()),
					},

					Member {
						TS:"\ttoggle?: { checked?: boolean };".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\talwaysVisible?: boolean;".to_string(),

						FactMember:Some("alwaysVisible".to_string()),
					},

					Member {
						TS:"\tsecondary?: boolean;".to_string(),

						FactMember:Some("secondary".to_string()),
					},

					Member {
						TS:"\tlabel?: string;".to_string(),

						FactMember:Some("label".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"InputBoxOptions".to_string(),

				Kind:"Interface".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vscode-dts/vscode.d.ts#InputBoxOptions".to_string(),
					Symbol:"".to_string(),
					Module:"vscode-dts/vscode.d.ts".to_string(),
					Line:Some(2231),
					SourceSHA256:"955705b843fa067b0c038768eff26b6672b0f0672212c304bd74145ad3b065a7".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tPrompt?: string;".to_string(),

						FactMember:Some("prompt".to_string()),
					},

					Member {
						TS:"\tPlaceHolder?: string;".to_string(),

						FactMember:Some("placeHolder".to_string()),
					},

					Member {
						TS:"\tprompt?: string;".to_string(),

						FactMember:Some("prompt".to_string()),
					},

					Member {
						TS:"\tplaceHolder?: string;".to_string(),

						FactMember:Some("placeHolder".to_string()),
					},

					Member {
						TS:"\tValue?: string;".to_string(),

						FactMember:Some("value".to_string()),
					},

					Member {
						TS:"\tvalue?: string;".to_string(),

						FactMember:Some("value".to_string()),
					},

					Member {
						TS:"\tPassword?: boolean;".to_string(),

						FactMember:Some("password".to_string()),
					},

					Member {
						TS:"\tpassword?: boolean;".to_string(),

						FactMember:Some("password".to_string()),
					},

					Member {
						TS:"\t/** `InputBox::Struct` serializes the flag as `isPassword` (camelCase). */\n\tisPassword?: boolean;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tTitle?: string;".to_string(),

						FactMember:Some("title".to_string()),
					},

					Member {
						TS:"\ttitle?: string;".to_string(),

						FactMember:Some("title".to_string()),
					},

					Member {
						TS:"\tStep?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tstep?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tTotalSteps?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\ttotalSteps?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tIgnoreFocusOut?: boolean;".to_string(),

						FactMember:Some("ignoreFocusOut".to_string()),
					},

					Member {
						TS:"\tignoreFocusOut?: boolean;".to_string(),

						FactMember:Some("ignoreFocusOut".to_string()),
					},

					Member {
						TS:"\t/** Selection range of the prefilled value (`[start, end]`). */\n\tvalueSelection?: [number, number];".to_string(),

						FactMember:Some("valueSelection".to_string()),
					},

					Member {
						TS:"\tValueSelection?: [number, number];".to_string(),

						FactMember:Some("valueSelection".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"QuickPickOptions".to_string(),

				Kind:"Interface".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vscode-dts/vscode.d.ts#QuickPickOptions".to_string(),
					Symbol:"".to_string(),
					Module:"vscode-dts/vscode.d.ts".to_string(),
					Line:Some(1992),
					SourceSHA256:"955705b843fa067b0c038768eff26b6672b0f0672212c304bd74145ad3b065a7".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tPlaceHolder?: string;".to_string(),

						FactMember:Some("placeHolder".to_string()),
					},

					Member {
						TS:"\tplaceHolder?: string;".to_string(),

						FactMember:Some("placeHolder".to_string()),
					},

					Member {
						TS:"\tPlaceholder?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tTitle?: string;".to_string(),

						FactMember:Some("title".to_string()),
					},

					Member {
						TS:"\ttitle?: string;".to_string(),

						FactMember:Some("title".to_string()),
					},

					Member {
						TS:"\tStep?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tstep?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tTotalSteps?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\ttotalSteps?: number;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tMatchOnDescription?: boolean;".to_string(),

						FactMember:Some("matchOnDescription".to_string()),
					},

					Member {
						TS:"\tmatchOnDescription?: boolean;".to_string(),

						FactMember:Some("matchOnDescription".to_string()),
					},

					Member {
						TS:"\tMatchOnDetail?: boolean;".to_string(),

						FactMember:Some("matchOnDetail".to_string()),
					},

					Member {
						TS:"\tmatchOnDetail?: boolean;".to_string(),

						FactMember:Some("matchOnDetail".to_string()),
					},

					Member {
						TS:"\tCanPickMany?: boolean;".to_string(),

						FactMember:Some("canPickMany".to_string()),
					},

					Member {
						TS:"\tcanPickMany?: boolean;".to_string(),

						FactMember:Some("canPickMany".to_string()),
					},

					Member {
						TS:"\tIgnoreFocusOut?: boolean;".to_string(),

						FactMember:Some("ignoreFocusOut".to_string()),
					},

					Member {
						TS:"\tignoreFocusOut?: boolean;".to_string(),

						FactMember:Some("ignoreFocusOut".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"MessageActionPayload".to_string(),

				Kind:"Interface".to_string(),

				Doc:"".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/api/common/extHost.protocol.ts#MainThreadMessageOptions".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/api/common/extHost.protocol.ts".to_string(),
					Line:Some(648),
					SourceSHA256:"09290a90249789825d352578d19b153b6db48c3e3744df71abd366f3f3fe02a6".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tMessage?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tmessage?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tSeverity?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tseverity?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tActions?: Array<{ title: string }>;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tactions?: Array<{ title: string }>;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Supporting text shown by the modal prompt (`MainThreadMessageOptions.detail`). */\n\tdetail?: string;".to_string(),

						FactMember:Some("detail".to_string()),
					},

					Member {
						TS:"\tDetail?: string;".to_string(),

						FactMember:Some("detail".to_string()),
					},

					Member {
						TS:"\t/** Render the message as a modal dialog instead of a notification toast. */\n\tmodal?: boolean;".to_string(),

						FactMember:Some("modal".to_string()),
					},

					Member {
						TS:"\tModal?: boolean;".to_string(),

						FactMember:Some("modal".to_string()),
					},

					Member {
						TS:"\t/** Optional dialog title (`MainThreadMessageOptions` extensions). */\n\ttitle?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tTitle?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\t/** Extension attribution (`MainThreadMessageOptions.source`). */\n\tsource?: { identifier?: { value?: string }; id?: string; label?: string };".to_string(),

						FactMember:Some("source".to_string()),
					},

					Member {
						TS:"\tSource?: { identifier?: { value?: string }; id?: string; label?: string };".to_string(),

						FactMember:Some("source".to_string()),
					},

					Member {
						TS:"\tuseCustom?: boolean;".to_string(),

						FactMember:Some("useCustom".to_string()),
					},

					Member {
						TS:"\tnotificationId?: string;".to_string(),

						FactMember:Some("notificationId".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"ShowMessageRequest".to_string(),

				Kind:"Derived".to_string(),

				Doc:"".to_string(),

				Fact:None,

				Derived:Some(Derived {
					From:vec![
						FactRef {
							Table:"schemas".to_string(),
							ID:"vs/workbench/api/common/extHost.protocol.ts#MainThreadMessageOptions".to_string(),
							Symbol:"".to_string(),
							Module:"vs/workbench/api/common/extHost.protocol.ts".to_string(),
							Line:Some(648),
							SourceSHA256:"09290a90249789825d352578d19b153b6db48c3e3744df71abd366f3f3fe02a6".to_string(),
						},
					],

					Why:"Bridge request envelope for MainThreadMessageOptions; Sky accepts PascalCase and camelCase payload keys.".to_string(),
				}),

				Members:vec![
					Member {
						TS:"\tRequestIdentifier?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tPayload?: {\n\t\tSeverity?: string;\n\n\t\tseverity?: string;\n\n\t\tMessage?: string;\n\n\t\tmessage?: string;\n\n\t\tOptions?: MessageActionPayload;\n\n\t\toptions?: MessageActionPayload;\n\n\t\t/** Sibling ext-host message options emitted by `Window.ShowMessage`. */\n\t\tMessageOptions?: MessageActionPayload;\n\n\t\tmessageOptions?: MessageActionPayload;\n\t};".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tseverity?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tmessage?: string;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tactions?: string[];".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelTerminalLinkProviderServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `ITerminalLinkProviderService` shape: one link provider can be\n * registered; the workbench invokes `provideLinks(instance, line)` for\n * hovered terminal lines. The returned provider object is owned by the\n * bridge, which forwards to Cocoon's `$provideLinks`/`$activateLink` routes.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/terminalContrib/links/browser/links.ts#ITerminalLinkProviderService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/links/browser/links.ts".to_string(),
					Line:Some(20),
					SourceSHA256:"f66e287241a744265aa2f47cff59d074303977e7e188ecacc665f47d7f43a25a".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tregisterLinkProvider: (Provider: unknown) => { dispose?: () => void };".to_string(),

						FactMember:Some("registerLinkProvider".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelTerminalCompletionServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `ITerminalCompletionService` shape. Registration is keyed by\n * extension identifier + provider id and accepts optional trigger characters.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts#ITerminalCompletionService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/suggest/browser/terminalCompletionService.ts".to_string(),
					Line:Some(74),
					SourceSHA256:"e321474f65943ce8a2e9ef41e6096d86e16c6f1dac8fccc6bc79d56c6cfb6d95".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tregisterTerminalCompletionProvider: (\n\t\tExtensionIdentifier: string,\n\n\t\tID: string,\n\n\t\tProvider: unknown,\n\t\t...TriggerCharacters: string[]\n\t) => { dispose?: () => void };".to_string(),

						FactMember:Some("registerTerminalCompletionProvider".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelTerminalQuickFixServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `ITerminalQuickFixService` shape. The workbench calls\n * `provideTerminalQuickFixes(command, lines, options, token)` on the\n * registered provider when a contributed quick-fix selector matches.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts#ITerminalQuickFixService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/terminalContrib/quickFix/browser/quickFix.ts".to_string(),
					Line:Some(16),
					SourceSHA256:"712ddec5965143ef2111a39b6eb505a0a7549c35537de2b7af529aef670bb501".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tregisterQuickFixProvider: (\n\t\tID: string,\n\n\t\tProvider: unknown,\n\t) => { dispose?: () => void };".to_string(),

						FactMember:Some("registerQuickFixProvider".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelTerminalProfileServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `ITerminalProfileService` shape: contributed profile providers are\n * looked up by `(extensionIdentifier, id)` and invoked through\n * `createContributedTerminalProfile(options)`.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/terminal/common/terminal.ts#ITerminalProfileService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/terminal/common/terminal.ts".to_string(),
					Line:Some(68),
					SourceSHA256:"4eb7c765c3b42b577d726ff9edf62b35013fc3eddbbd72582f5331015fc22235".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tregisterTerminalProfileProvider: (\n\t\tExtensionIdentifier: string,\n\n\t\tID: string,\n\n\t\tProvider: unknown,\n\t) => { dispose?: () => void };".to_string(),

						FactMember:Some("registerTerminalProfileProvider".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelNotebookServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `INotebookService` shape: the workbench notebook document registry.\n * Sky's notebook bridge reads existing models (`getNotebookTextModel(s)`) and\n * contributed types; `createNotebookTextModel` / `registerNotebookSerializer`\n * are optional because they require a serializer for the view type.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/notebook/common/notebookService.ts#INotebookService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookService.ts".to_string(),
					Line:Some(54),
					SourceSHA256:"3a1175baad0e7bcd0c1f8fb82f1e3a611941b6ceef6260a9ce546bc0506c896e".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tgetNotebookTextModel?: (Uri: unknown) => unknown;".to_string(),

						FactMember:Some("getNotebookTextModel".to_string()),
					},

					Member {
						TS:"\tgetNotebookTextModels?: () => unknown[];".to_string(),

						FactMember:Some("getNotebookTextModels".to_string()),
					},

					Member {
						TS:"\tcreateNotebookTextModel?: (\n\t\tViewType: string,\n\n\t\tUri: unknown,\n\n\t\tStream?: unknown,\n\t) => Promise<unknown>;".to_string(),

						FactMember:Some("createNotebookTextModel".to_string()),
					},

					Member {
						TS:"\tgetContributedNotebookType?: (ViewType: string) => unknown;".to_string(),

						FactMember:Some("getContributedNotebookType".to_string()),
					},

					Member {
						TS:"\tgetContributedNotebookTypes?: (Resource?: unknown) => unknown[];".to_string(),

						FactMember:Some("getContributedNotebookTypes".to_string()),
					},

					Member {
						TS:"\tregisterNotebookSerializer?: (\n\t\tViewType: string,\n\n\t\tExtensionData: unknown,\n\n\t\tSerializer: unknown,\n\t) => { dispose?: () => void };".to_string(),

						FactMember:Some("registerNotebookSerializer".to_string()),
					},

					Member {
						TS:"\tonDidAddNotebookDocument?: (Listener: (Model: unknown) => void) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidRemoveNotebookDocument?: (\n\t\tListener: (Model: unknown) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelNotebookEditorServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `INotebookEditorService` shape: the live workbench notebook editor\n * widgets. `listNotebookEditors()` yields editors whose `getId()` and\n * `getViewModel().notebookDocument.uri` identify the editor/URI pair Sky\n * reports to the extension host.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts#INotebookEditorService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/notebook/browser/services/notebookEditorService.ts".to_string(),
					Line:Some(21),
					SourceSHA256:"39f0ed62ed3373be60f65250463da151a90791d4f09096bc978554910c12b5ec".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tlistNotebookEditors?: () => CelNotebookEditorWidgetLike[];".to_string(),

						FactMember:Some("listNotebookEditors".to_string()),
					},

					Member {
						TS:"\tgetNotebookEditor?: (\n\t\tEditorId: string,\n\t) => CelNotebookEditorWidgetLike | undefined;".to_string(),

						FactMember:Some("getNotebookEditor".to_string()),
					},

					Member {
						TS:"\tonDidAddNotebookEditor?: (\n\t\tListener: (Editor: CelNotebookEditorWidgetLike) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidRemoveNotebookEditor?: (\n\t\tListener: (Editor: CelNotebookEditorWidgetLike) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelNotebookEditorWidgetLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** Minimal notebook editor widget shape used by the Sky notebook bridge. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/notebook/browser/notebookBrowser.ts#INotebookEditor".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/notebook/browser/notebookBrowser.ts".to_string(),
					Line:Some(514),
					SourceSHA256:"b5dfe7574467b9283252ac1c80ef2c9e994bbc2e153c8cf0cec6438719b2f854".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tgetId?: () => string;".to_string(),

						FactMember:Some("getId".to_string()),
					},

					Member {
						TS:"\tgetViewModel?: () => {\n\t\tnotebookDocument?: { uri?: unknown };\n\t};".to_string(),

						FactMember:Some("getViewModel".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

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
			},

			Row {
				Name:"CelNotebookRendererMessagingServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `INotebookRendererMessagingService` shape: `onShouldPostMessage`\n * fires when a notebook renderer posts to its extension (`{ editorId,\n * rendererId, message }`) and `receiveMessage(editorId, rendererId, message)`\n * delivers an extension-to-renderer message.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts#INotebookRendererMessagingService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookRendererMessagingService.ts".to_string(),
					Line:Some(12),
					SourceSHA256:"c9b02b6d789fde4f7c5c94b80efa04f9006b7724fd72fe4e977dbd60127ef92e".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tonShouldPostMessage?: (\n\t\tListener: (Event: {\n\t\t\teditorId?: string;\n\n\t\t\trendererId?: string;\n\n\t\t\tmessage?: unknown;\n\t\t}) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\treceiveMessage?: (\n\t\tEditorId: string,\n\n\t\tRendererId: string,\n\n\t\tMessage: unknown,\n\t) => void;".to_string(),

						FactMember:Some("receiveMessage".to_string()),
					},

					Member {
						TS:"\tprepare?: (RendererId: string) => void;".to_string(),

						FactMember:Some("prepare".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelNotebookKernelLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `INotebookKernel` shape: one registered kernel controller. Sky\n * registers it with `INotebookKernelService.registerKernel` from the live\n * notebook kernel state; the workbench calls\n * `executeNotebookCellsRequest`/`cancelNotebookCellExecution` when a cell run\n * or cancellation is requested.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/notebook/common/notebookKernelService.ts#INotebookKernel".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
					Line:Some(52),
					SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tid: string;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tviewType: string;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\textension?: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\timplementsInterrupt?: boolean;".to_string(),

						FactMember:Some("implementsInterrupt".to_string()),
					},

					Member {
						TS:"\tlabel: string;".to_string(),

						FactMember:Some("label".to_string()),
					},

					Member {
						TS:"\tdescription?: string;".to_string(),

						FactMember:Some("description".to_string()),
					},

					Member {
						TS:"\tdetail?: string;".to_string(),

						FactMember:Some("detail".to_string()),
					},

					Member {
						TS:"\tsupportedLanguages: string[];".to_string(),

						FactMember:Some("supportedLanguages".to_string()),
					},

					Member {
						TS:"\timplementsExecutionOrder?: boolean;".to_string(),

						FactMember:Some("implementsExecutionOrder".to_string()),
					},

					Member {
						TS:"\thasVariableProvider?: boolean;".to_string(),

						FactMember:Some("hasVariableProvider".to_string()),
					},

					Member {
						TS:"\tlocalResourceRoot?: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tpreloadUris?: unknown[];".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tpreloadProvides?: string[];".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidChange?: (\n\t\tListener: (Event: Record<string, boolean | undefined>) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\texecuteNotebookCellsRequest?: (\n\t\tUri: unknown,\n\n\t\tCellHandles: number[],\n\t) => Promise<void>;".to_string(),

						FactMember:Some("executeNotebookCellsRequest".to_string()),
					},

					Member {
						TS:"\tcancelNotebookCellExecution?: (\n\t\tUri: unknown,\n\n\t\tCellHandles: number[],\n\t) => Promise<void>;".to_string(),

						FactMember:Some("cancelNotebookCellExecution".to_string()),
					},

					Member {
						TS:"\tprovideVariables?: (\n\t\tNotebookUri: unknown,\n\n\t\tParentId: unknown,\n\n\t\tKind: string,\n\n\t\tStart: number,\n\n\t\tToken: unknown,\n\t) => unknown;".to_string(),

						FactMember:Some("provideVariables".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelNotebookKernelServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `INotebookKernelService` shape: kernel registration, matching,\n * selection and affinity. `onDidChangeSelectedNotebooks` fires with\n * `{ notebook, oldKernel, newKernel }` and is forwarded to Cocoon's\n * `ExtHostNotebookKernels$acceptNotebookAssociation`.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/notebook/common/notebookKernelService.ts#INotebookKernelService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/notebook/common/notebookKernelService.ts".to_string(),
					Line:Some(113),
					SourceSHA256:"e00c822f2bae6e9a88c247a47bf889197ec3df3af11c84f1766993e4e0b79846".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tregisterKernel?: (Kernel: CelNotebookKernelLike) => {\n\t\tdispose?: () => void;\n\t};".to_string(),

						FactMember:Some("registerKernel".to_string()),
					},

					Member {
						TS:"\tgetMatchingKernel?: (Notebook: unknown) => {\n\t\tall?: CelNotebookKernelLike[];\n\n\t\tselected?: CelNotebookKernelLike;\n\n\t\tsuggestions?: CelNotebookKernelLike[];\n\n\t\thidden?: CelNotebookKernelLike[];\n\t};".to_string(),

						FactMember:Some("getMatchingKernel".to_string()),
					},

					Member {
						TS:"\tselectKernelForNotebook?: (\n\t\tKernel: CelNotebookKernelLike | undefined,\n\n\t\tNotebook: unknown,\n\t) => void;".to_string(),

						FactMember:Some("selectKernelForNotebook".to_string()),
					},

					Member {
						TS:"\tpreselectKernelForNotebook?: (\n\t\tKernel: CelNotebookKernelLike,\n\n\t\tNotebook: unknown,\n\t) => void;".to_string(),

						FactMember:Some("preselectKernelForNotebook".to_string()),
					},

					Member {
						TS:"\tupdateKernelNotebookAffinity?: (\n\t\tKernel: CelNotebookKernelLike,\n\n\t\tNotebook: unknown,\n\n\t\tPreference: number | undefined,\n\t) => void;".to_string(),

						FactMember:Some("updateKernelNotebookAffinity".to_string()),
					},

					Member {
						TS:"\tonDidChangeSelectedNotebooks?: (\n\t\tListener: (Event: {\n\t\t\tnotebook?: unknown;\n\n\t\t\toldKernel?: string;\n\n\t\t\tnewKernel?: string;\n\t\t}) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidAddKernel?: (\n\t\tListener: (Kernel: CelNotebookKernelLike) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tonDidRemoveKernel?: (\n\t\tListener: (Kernel: CelNotebookKernelLike) => void,\n\t) => unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\tnotifyVariablesChange?: (NotebookUri: unknown) => void;".to_string(),

						FactMember:Some("notifyVariablesChange".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelWebviewServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * The subset of `IWebviewService` the Sky editor bridge uses to paint\n * extension editor insets. `createWebviewElement` returns an\n * `IWebviewElement` (`mountTo`, `setHtml`, `postMessage`, `contentOptions`,\n * `onMessage`, `dispose`).\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/webview/browser/webview.ts#IWebviewService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
					Line:Some(40),
					SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\t/** The currently focused webview. */\n\treadonly activeWebview?: unknown;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Every live webview. */\n\treadonly webviews?: Iterable<unknown>;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\t/** Create a basic webview element (vanilla `MainThreadEditorInsets` path). */\n\tcreateWebviewElement?(InitInfo: {\n\t\treadonly title: string | undefined;\n\n\t\treadonly options: Record<string, unknown>;\n\n\t\treadonly contentOptions: Record<string, unknown>;\n\n\t\treadonly extension:\n\t\t\t{ readonly id?: unknown; readonly location?: unknown } | undefined;\n\t}): CelWebviewElementLike;".to_string(),

						FactMember:Some("createWebviewElement".to_string()),
					},

					Member {
						TS:"\t/** Create a lazily created webview overlay. */\n\tcreateWebviewOverlay?(InitInfo: Record<string, unknown>): unknown;".to_string(),

						FactMember:Some("createWebviewOverlay".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelWebviewElementLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/** The subset of `IWebviewElement` the inset view-zone host calls. */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/webview/browser/webview.ts#IWebviewElement".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/webview/browser/webview.ts".to_string(),
					Line:Some(306),
					SourceSHA256:"d79f1f374c066e72df1689464506868e3ea7c1485cabf77d344cf89f7e16ea23".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tmountTo?(DomNode: HTMLElement, Window: unknown): void;".to_string(),

						FactMember:Some("mountTo".to_string()),
					},

					Member {
						TS:"\tsetHtml?(Html: string): void;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tpostMessage?(\n\t\tMessage: unknown,\n\n\t\tTransfer?: readonly ArrayBuffer[],\n\t): Promise<boolean> | void;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tcontentOptions?: Record<string, unknown>;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tonMessage?(\n\t\tListener: (Event: { message?: unknown }) => void,\n\t): { dispose?(): void } | void;".to_string(),

						FactMember:None,
					},

					Member {
						TS:"\tdispose?(): void;".to_string(),

						FactMember:None,
					},
				],

				BagKeys:Vec::new(),
			},

			Row {
				Name:"CelCommentServiceLike".to_string(),

				Kind:"Interface".to_string(),

				Doc:"/**\n * Minimal `ICommentService` shape the Sky comments bridge writes to. The\n * bridge registers one `ICommentController` per Mountain controller and feeds\n * thread changes through `updateComments` so `commentsModel` (and therefore\n * the Comments viewlet) reflects Mountain state.\n */".to_string(),

				Fact:Some(FactRef {
					Table:"schemas".to_string(),
					ID:"vs/workbench/contrib/comments/browser/commentService.ts#ICommentService".to_string(),
					Symbol:"".to_string(),
					Module:"vs/workbench/contrib/comments/browser/commentService.ts".to_string(),
					Line:Some(114),
					SourceSHA256:"29ad7c0ed2027f8c0b7d6941f015c6d30819e03f8102fa7ae10cbcc4dc610323".to_string(),
				}),

				Derived:None,

				Members:vec![
					Member {
						TS:"\tregisterCommentController?(UniqueOwner: string, Control: unknown): void;".to_string(),

						FactMember:Some("registerCommentController".to_string()),
					},

					Member {
						TS:"\tunregisterCommentController?(UniqueOwner?: string): void;".to_string(),

						FactMember:Some("unregisterCommentController".to_string()),
					},

					Member {
						TS:"\tgetCommentController?(UniqueOwner: string): unknown;".to_string(),

						FactMember:Some("getCommentController".to_string()),
					},

					Member {
						TS:"\tupdateComments?(\n\t\tOwnerId: string,\n\n\t\tEvent: {\n\t\t\tadded?: unknown[];\n\n\t\t\tchanged?: unknown[];\n\n\t\t\tpending?: unknown[];\n\n\t\t\tremoved?: unknown[];\n\t\t},\n\t): void;".to_string(),

						FactMember:Some("updateComments".to_string()),
					},

					Member {
						TS:"\tsetDocumentComments?(Resource: unknown, CommentInfos: unknown[]): void;".to_string(),

						FactMember:Some("setDocumentComments".to_string()),
					},

					Member {
						TS:"\tsetWorkspaceComments?(UniqueOwner: string, Threads: unknown[]): void;".to_string(),

						FactMember:Some("setWorkspaceComments".to_string()),
					},

					Member {
						TS:"\tremoveWorkspaceComments?(UniqueOwner: string): void;".to_string(),

						FactMember:Some("removeWorkspaceComments".to_string()),
					},

					Member {
						TS:"\tupdateCommentingRanges?(OwnerId: string, ResourceHints?: unknown): void;".to_string(),

						FactMember:Some("updateCommentingRanges".to_string()),
					},

					Member {
						TS:"\tsetCurrentCommentThread?(Thread: unknown): void;".to_string(),

						FactMember:Some("setCurrentCommentThread".to_string()),
					},

					Member {
						TS:"\tsetActiveEditingCommentThread?(Thread: unknown): void;".to_string(),

						FactMember:Some("setActiveEditingCommentThread".to_string()),
					},

					Member {
						TS:"\tsetActiveCommentAndThread?(\n\t\tUniqueOwner: string,\n\n\t\tCommentInfo: unknown,\n\t): Promise<void> | void;".to_string(),

						FactMember:Some("setActiveCommentAndThread".to_string()),
					},

					Member {
						TS:"\tdisposeCommentThread?(OwnerId: string, ThreadId: string): void;".to_string(),

						FactMember:Some("disposeCommentThread".to_string()),
					},

					Member {
						TS:"\tenableCommenting?(Enable: boolean): void;".to_string(),

						FactMember:Some("enableCommenting".to_string()),
					},

					Member {
						TS:"\treadonly isCommentingEnabled?: boolean;".to_string(),

						FactMember:Some("readonly".to_string()),
					},

					Member {
						TS:"\treadonly commentsModel?: {\n\t\treadonly resourceCommentThreads?: unknown[];\n\t};".to_string(),

						FactMember:Some("readonly".to_string()),
					},
				],

				BagKeys:Vec::new(),
			},
		],
	}
}

/// Validates one RecordManifest row: Schema is required.
pub fn Validate_RecordManifest(Body: &RecordManifest) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRecordManifest: Schema is required",
		));
	}

	Ok(())
}

// Canonical CodegenServicesRecordManifest Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RecordManifestKind,
	"CodegenServicesRecordManifest",
	RecordManifest,
	Columns =
		["Schema", "Source", "Header", "Declare", "DeclareAfter", "Interfaces"],
	Validate = Validate_RecordManifest
);

/// Canonical Container row for one RecordManifest.
pub type RecordManifestContainer = Carrier::Row<RecordManifestKind>;

impl RecordManifest {
	/// Wraps this RecordManifest row as one canonical Container row.
	pub fn As_Container(&self) -> RecordManifestContainer {
		RecordManifestContainer::From_Body(
			format!("CodegenServicesRecordManifest:{}", self.Schema),
			self.clone(),
		)
	}
}

use super::{
	BagKey::RecordBagKey as BagKey,
	Derived::RecordDerived as Derived,
	FactRef::RecordFactRef as FactRef,
	Member::RecordMember as Member,
	Row::RecordRowRow as Row,
};
