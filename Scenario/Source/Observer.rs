//! # Scenario::Observer: the named CDP observation expressions
//!
//! ## Contract
//!
//! - `Expression(Name) -> Option<&'static str>`: returns one self-contained
//!   JavaScript expression that evaluates in the packaged workbench page
//!   through CDP `Runtime.evaluate` and returns raw JSON observations only.
//! - Observers never compute verdicts, pass/fail booleans or problems arrays;
//!   the typed `Assertion` owner evaluates every expectation over the returned
//!   JSON, so a weak JavaScript check cannot enter the conformance lane.
//! - `dom-ids`: `{ rootPresent, ids }` - every `id` in the workbench DOM.
//! - `statusbar`: `{ barCount, entries: [{ id, text, ariaLabel,
//!   ariaLabelNormalized, title, role, codiconClasses, visible }] }`.
//! - `scm`: `{ servicePresent, providerCount, providerCountContextKey,
//!   repositoryCount, repositories, viewState, document: { scmViewPresent,
//!   scmViewVisible, providerRows, resourceRows, rows, rowTexts, viewText } }`.
//! - `editors`: `{ activeUri, active, activeText, activeVersionId, activeDirty,
//!   editorCount, models }`.
//! - `language-providers`: `{ languageFeaturesPresent, registries: {
//!   <registry>: { present, entries, providerKeys, selectorMethodKeys } } }`.
//! - `session-scope`: `{ available, languageFeaturesPresent,
//!   terminalServicePresent, providerHandles, terminalOwnerKeys,
//!   terminalOwnerCount }` - flat provider handles across the language
//!   registries and terminal-owner keys across the workbench terminal service
//!   collections, used by the restart-twice session-scope conformance scenario.
//! - `notifications`, `dialogs`, `commands`: DOM and optional
//!   `globalThis.__LAND_CONFORMANCE__` ledger observations for the run-scoped
//!   conformance extension fixture.
//! - `effects`: `{ present, entries: [{ kind, requestId, correlationId?, id,
//!   count }], entryCount, evicted, ledger }` - the optional
//!   `globalThis.__LAND_CONFORMANCE__.effects` applied-effect ledger; missing
//!   ledger yields `present: false` and fails the effect invariants.
//! - `terminal`: `{ count, terminals, activeText, activeLines }`.
//! - `sky-bridge`: `{ installed, workbenchRootPresent, readyState,
//!   servicesPresent }` - whether the Sky webview bridge installed its
//!   `window.__CEL_SKY_BRIDGE_CLEANUP__` cleanup hook (the install marker the
//!   packaged `sky-bridge-install` startup benchmark polls for).
//! - `Identifiers()` lists every observer name in catalog order.
//! - `MUST` stay read-only: observers read the DOM and the workbench services
//!   facade and never click, execute a command, write or navigate.
//!
//! ## Limits
//!
//! - Selectors mirror the existing runtime-probe observations; live selector
//!   tuning belongs to the packaged run after the build hold is lifted.
//! - The conformance ledger (`__LAND_CONFORMANCE__`) is populated by the
//!   run-scoped test extension fixture; without it the ledger observations are
//!   `null` and assertions over them fail rather than pass silently.

/// The DOM identity observer expression.
pub const DOM_IDS: &str = r#"(() => {
  const root = document.querySelector(".monaco-workbench");
  if (!root) return { rootPresent: false, ids: [] };
  const nodes = [root, ...root.querySelectorAll("[id]")];
  const ids = [];
  for (const node of nodes) if (node.id) ids.push(node.id);
  return { rootPresent: true, ids };
})()"#;

/// The status bar observer expression.
pub const STATUSBAR: &str = r#"(() => {
  const items = Array.from(document.querySelectorAll(".statusbar-item"));
  const entries = items.map((item) => {
    const text = (item.textContent || "").replace(/\s+/g, " ").trim();
    const ariaLabel = item.getAttribute("aria-label");
    const ariaLabelNormalized = (ariaLabel || "").replace(/\s+/g, " ").trim();
    const codiconClasses = Array.from(item.querySelectorAll(".codicon"))
      .map((icon) => String(icon.className || ""))
      .join(" ")
      .split(/\s+/)
      .filter((name) => name.length > 0);
    const bounds = item.getBoundingClientRect();
    const style = getComputedStyle(item);
    return {
      id: item.id || null,
      text,
      ariaLabel,
      ariaLabelNormalized,
      title: item.getAttribute("title"),
      role: item.getAttribute("role"),
      codiconClasses,
      visible: bounds.width > 0 && bounds.height > 0 && style.visibility !== "hidden" && style.display !== "none",
    };
  });
  return {
    barCount: document.querySelectorAll(".monaco-workbench .part.statusbar").length,
    entries,
  };
})()"#;

/// The source control observer expression.
pub const SCM: &str = r#"(() => {
  const services = globalThis.__CEL_SERVICES__ || {};
  const scm = services.SCM || services.SCMService || null;
  const view = services.SCMView || services.SCMViewService || null;
  const contextKeys = services.ContextKey || null;
  const readContextKey = (key) => {
    try {
      if (contextKeys && typeof contextKeys.getContextKeyValue === "function") return contextKeys.getContextKeyValue(key) ?? null;
    } catch {}
    try {
      const handle = contextKeys?.getContextKey?.(key);
      if (handle && typeof handle.get === "function") return handle.get() ?? null;
    } catch {}
    return null;
  };
  const repositories = [];
  try {
    const raw = scm?.repositories;
    const iterable = raw && typeof raw[Symbol.iterator] === "function" ? raw : (raw ? Array.from(raw) : []);
    for (const repository of iterable) {
      const provider = repository?.provider ?? {};
      let groups = [];
      try {
        groups = Array.from(provider.groups ?? []).map((group) => ({
          id: group?.id ?? null,
          label: group?.label ?? null,
          resourceCount: Array.isArray(group?.resources) ? group.resources.length : (typeof group?.resources?.length === "number" ? group.resources.length : null),
          resources: Array.from(group?.resources ?? []).map((resource) => ({
            path: String(resource?.resourceUri?.path ?? resource?.resourceUri?.fsPath ?? resource?.resourceUri ?? ""),
            decorations: resource?.decorations ? { tooltip: resource.decorations.tooltip ?? null, strikeThrough: !!resource.decorations.strikeThrough } : null,
          })),
        }));
      } catch {}
      repositories.push({
        id: provider.id ?? repository?.id ?? null,
        label: provider.label ?? provider.name ?? null,
        handle: provider?.handle ?? provider?._handle ?? provider?._providerHandle ?? repository?.handle ?? null,
        rootURI: String(provider.rootUri ?? repository?.rootUri ?? ""),
        groups,
      });
    }
  } catch {}
  let providerCount = null;
  try {
    const key = scm?.providerCount;
    if (key && typeof key.get === "function") providerCount = key.get();
  } catch {}
  const rowElements = Array.from(document.querySelectorAll(".scm-view .monaco-list-row"));
  const isGroupRow = (row) => {
    const text = (row.textContent || "").replace(/\s+/g, " ").trim();
    return /group/i.test(String(row.className || "")) || !!row.querySelector(".resource-group, .group, .scm-group") || /^(Changes|Staged Changes|Untracked Changes|Merge Changes|Incoming Changes|Outgoing Changes|Timeline|Graph)\b/.test(text);
  };
  const rows = rowElements.map((row, index) => {
    const text = (row.textContent || "").replace(/\s+/g, " ").trim();
    const labelElement = row.querySelector(".label-name") || row.querySelector(".resource .label-name") || row.querySelector(".resource");
    const name = (labelElement?.textContent || "").trim();
    const tooltip = row.getAttribute("data-tooltip") || row.getAttribute("title") || row.querySelector(".resource")?.getAttribute("data-tooltip") || row.querySelector("[aria-label]")?.getAttribute("aria-label") || "";
    const ariaLabel = row.getAttribute("aria-label") || row.querySelector(".resource")?.getAttribute("aria-label") || "";
    const actions = Array.from(row.querySelectorAll(".actions .action-label, .monaco-action-bar .action-label, .action-label")).map((action) => ({
      label: (action.getAttribute("aria-label") || action.getAttribute("title") || action.textContent || "").replace(/\s+/g, " ").trim(),
      visible: action.offsetParent !== null,
    }));
    let groupLabel = null;
    for (let previous = index - 1; previous >= 0; previous--) {
      if (isGroupRow(rowElements[previous])) {
        groupLabel = (rowElements[previous].textContent || "").replace(/\s+/g, " ").trim().replace(/\s*\d+\s*$/, "");
        break;
      }
    }
    const badge = row.querySelector(".monaco-count-badge");
    return {
      text,
      className: String(row.className || ""),
      groupLike: isGroupRow(row),
      groupLabel,
      name,
      tooltip,
      ariaLabel: row.getAttribute("aria-label"),
      stateText: text,
      role: row.getAttribute("role"),
      rowId: row.id || row.getAttribute("data-row-id") || row.getAttribute("data-resource-id") || row.getAttribute("aria-posinset") || null,
      hasResource: !!row.querySelector(".resource"),
      countBadge: badge ? Number((badge.textContent || "").replace(/\D+/g, "")) : null,
      visible: row.offsetParent !== null,
      actions,
    };
  });
  const scmView = document.querySelector(".scm-view");
  const handleKeys = [];
  try {
    for (const candidate of [scm?.providerHandles, scm?.handles, scm?._providerHandles, scm?._handles, scm?._providerHandleMap, scm?.providerHandleMap]) {
      if (!candidate) continue;
      if (typeof candidate.keys === "function") handleKeys.push(...Array.from(candidate.keys()).map(String));
      else if (typeof candidate === "object") handleKeys.push(...Object.keys(candidate));
    }
    for (const name of Object.keys(scm || {})) if (/^scm\d+$/i.test(name)) handleKeys.push(name);
  } catch {}
  const domHandleIds = Array.from(document.querySelectorAll(".scm-view [id]")).map((element) => String(element.id || "")).filter((id) => /^scm\d+$/i.test(id));
  let viewState = null;
  try {
    viewState = view ? {
      focusedRepository: view.focusedRepository?.provider?.id ?? view.focusedRepository?.id ?? null,
      repositoryCount: Array.from(view.repositories ?? []).length,
      visibleRepositoryCount: Array.from(view.visibleRepositories ?? []).length,
    } : null;
  } catch {}
  return {
    servicePresent: !!scm,
    handleKeys: [...new Set(handleKeys)].filter((key) => /^scm\d+$/i.test(key)).sort(),
    domHandleIds,
    providerCount,
    providerCountContextKey: readContextKey("scm.providerCount"),
    repositoryCount: typeof scm?.repositoryCount === "number" ? scm.repositoryCount : repositories.length,
    repositories,
    viewState,
    document: {
      scmViewPresent: !!scmView,
      scmViewVisible: !!scmView && scmView.offsetParent !== null,
      providerRows: document.querySelectorAll(".scm-view .scm-provider").length,
      resourceRows: document.querySelectorAll(".scm-view .monaco-list-row .resource").length,
      rows,
      rowTexts: rows.map((row) => row.text),
      viewText: (scmView?.textContent || "").replace(/\s+/g, " ").trim().slice(0, 2000),
    },
  };
})()"#;

/// The editor model observer expression.
pub const EDITORS: &str = r#"(() => {
  const services = globalThis.__CEL_SERVICES__ || {};
  const models = services.Models ?? services.ModelService ?? null;
  const codeEditor = services.CodeEditor ?? services.CodeEditorService ?? null;
  const listModels = () => {
    try { return Array.from(models?.getModels?.() ?? []); } catch { return []; }
  };
  const listEditors = () => {
    try { return Array.from(codeEditor?.listCodeEditors?.() ?? []); } catch { return []; }
  };
  const activeEditor = () => {
    try { return codeEditor?.getActiveCodeEditor?.() ?? codeEditor?.getFocusedCodeEditor?.() ?? null; } catch { return null; }
  };
  const readModel = (model) => model ? {
    uri: String(model.uri ?? ""),
    path: String(model.uri?.path ?? model.uri?.fsPath ?? ""),
    languageId: model.getLanguageId?.() ?? null,
    versionId: model.getVersionId?.() ?? null,
    dirty: model.isDirty?.() ?? null,
    text: model.getValue?.() ?? null,
  } : null;
  const entries = listModels().map(readModel).filter((entry) => entry !== null);
  let active = null;
  try { active = readModel(activeEditor()?.getModel?.() ?? null); } catch { active = null; }
  if (!active) {
    try { const model = activeEditor()?.getModel?.(); active = readModel(model ?? null); } catch { active = null; }
  }
  const activeUri = active ? active.uri : "";
  const matched = entries.find((entry) => entry.uri === activeUri) || active;
  return {
    activeUri,
    active: matched,
    activeText: matched ? matched.text : null,
    activeVersionId: matched ? matched.versionId : null,
    activeDirty: matched ? matched.dirty : null,
    editorCount: listEditors().length,
    models: entries,
  };
})()"#;

/// The language provider registry observer expression.
pub const LANGUAGE_PROVIDERS: &str = r#"(() => {
  const services = globalThis.__CEL_SERVICES__ || {};
  const languageFeatures = services.LanguageFeatures ?? null;
  const names = [
    "hoverProvider",
    "completionProvider",
    "definitionProvider",
    "documentSymbolProvider",
    "inlineCompletionsProvider",
    "renameProvider",
    "codeActionProvider",
    "workspaceSymbolProvider",
  ];
  const registries = {};
  for (const name of names) {
    const registry = languageFeatures?.[name];
    if (!registry) {
      registries[name] = { present: false, entries: [], providerKeys: [], selectorMethodKeys: [] };
      continue;
    }
    const rawEntries = Array.isArray(registry._entries) ? registry._entries : [];
    const entries = [];
    for (let index = 0; index < rawEntries.length; index++) {
      const entry = rawEntries[index];
      let selector = "";
      try { selector = JSON.stringify(entry?.selector); } catch { selector = String(entry?.selector); }
      const provider = entry?.provider ?? {};
      const methods = Object.keys(provider).filter((key) => typeof provider[key] === "function").sort();
      const handle = provider?._providerHandle ?? provider?.providerHandle ?? provider?.handle ?? provider?.id ?? null;
      const providerKey = handle !== null && handle !== undefined ? String(handle) : `__anonymous_provider_${index}`;
      entries.push({
        providerKey,
        selector,
        methods,
        selectorMethodKey: `${selector}|${methods.join(",")}`,
      });
    }
    registries[name] = {
      present: true,
      entries,
      providerKeys: entries.map((entry) => entry.providerKey),
      selectorMethodKeys: entries.map((entry) => entry.selectorMethodKey),
    };
  }
  return { languageFeaturesPresent: !!languageFeatures, registries };
})()"#;

/// The session-scope restart observer expression.
pub const SESSION_SCOPE: &str = r#"(() => {
  const services = globalThis.__CEL_SERVICES__ || {};
  const languageFeatures = services.LanguageFeatures ?? null;
  const providerNames = [
    "hoverProvider",
    "completionProvider",
    "definitionProvider",
    "documentSymbolProvider",
    "inlineCompletionsProvider",
    "renameProvider",
    "codeActionProvider",
    "workspaceSymbolProvider",
  ];
  const providerHandles = [];
  for (const name of providerNames) {
    const registry = languageFeatures?.[name];
    const rawEntries = Array.isArray(registry?._entries) ? registry._entries : [];
    for (let index = 0; index < rawEntries.length; index++) {
      const entry = rawEntries[index];
      const provider = entry?.provider ?? {};
      const handle = provider?._providerHandle ?? provider?.providerHandle ?? provider?.handle ?? provider?.id ?? null;
      providerHandles.push(handle !== null && handle !== undefined ? String(handle) : `__anonymous_provider_${index}`);
    }
  }
  const terminalServices = [];
  const seenServices = new Set();
  for (const candidate of [services.TerminalService, services.TerminalProvider, services.Terminal]) {
    if (!candidate || seenServices.has(candidate)) continue;
    seenServices.add(candidate);
    terminalServices.push(candidate);
  }
  const seenCollections = new Set();
  let rawTerminals = null;
  const terminalOwnerKeys = [];
  const collect = (candidate) => {
    if (!candidate || (typeof candidate !== "object" && typeof candidate !== "function")) return;
    if (seenCollections.has(candidate)) return;
    seenCollections.add(candidate);
    if (rawTerminals === null) rawTerminals = candidate;
    if (candidate instanceof Map) {
      for (const key of candidate.keys()) terminalOwnerKeys.push(String(key));
      return;
    }
    if (candidate instanceof Set) {
      for (const value of candidate.values()) terminalOwnerKeys.push(String(value));
      return;
    }
    if (Array.isArray(candidate) || typeof candidate[Symbol.iterator] === "function") {
      let index = 0;
      for (const instance of candidate) {
        const key = instance?._terminalId ?? instance?.instanceId ?? instance?.id ?? instance?._id ?? instance?.handle ?? null;
        terminalOwnerKeys.push(key !== null && key !== undefined ? String(key) : String(index));
        index += 1;
      }
      return;
    }
    if (typeof candidate === "object") {
      for (const key of Object.keys(candidate)) terminalOwnerKeys.push(String(key));
    }
  };
  for (const service of terminalServices) {
    for (const field of ["_terminalInstances", "_terminals", "terminals", "instances"]) {
      let candidate = null;
      try { candidate = service?.[field] ?? null; } catch { candidate = null; }
      collect(candidate);
    }
  }
  return {
    available: languageFeatures !== null && rawTerminals !== null,
    languageFeaturesPresent: !!languageFeatures,
    terminalServicePresent: terminalServices.length > 0,
    providerHandles,
    terminalOwnerKeys,
    terminalOwnerCount: terminalOwnerKeys.length,
  };
})()"#;

/// The toast/notification observer expression.
pub const NOTIFICATIONS: &str = r#"(() => {
  const ledger = globalThis.__LAND_CONFORMANCE__?.notifications ?? null;
  const toasts = Array.from(document.querySelectorAll(".notifications-toasts .notification-toast, .notifications-toasts .notification-list-item"))
    .map((node) => ({
      text: (node.textContent || "").replace(/\s+/g, " ").trim(),
      severity: String(node.className || ""),
      requestId: node.getAttribute("data-request-id") || null,
    }));
  return { toastCount: toasts.length, toasts, ledger };
})()"#;

/// The dialog observer expression.
pub const DIALOGS: &str = r#"(() => {
  const ledger = globalThis.__LAND_CONFORMANCE__?.dialogs ?? null;
  const dialogs = Array.from(document.querySelectorAll(".monaco-dialog-box, .dialog-shadow .monaco-dialog-box, .monaco-dialog-modal-block"))
    .map((node) => ({
      text: (node.textContent || "").replace(/\s+/g, " ").trim(),
      title: node.querySelector(".dialog-title")?.textContent?.trim() ?? null,
      role: node.getAttribute("role"),
    }));
  return { dialogCount: dialogs.length, dialogs, ledger };
})()"#;

/// The command registry and conformance ledger observer expression.
pub const COMMANDS: &str = r#"(() => {
  const services = globalThis.__CEL_SERVICES__ || {};
  let registered = [];
  try {
    const registry = services.CommandRegistry;
    if (typeof registry?.getCommands === "function") {
      const raw = registry.getCommands();
      if (raw instanceof Map) registered = Array.from(raw.keys());
      else if (Array.isArray(raw)) registered = raw.map((entry) => typeof entry === "string" ? entry : Array.isArray(entry) ? entry[0] : entry?.id ?? null).filter((entry) => typeof entry === "string");
      else if (raw && typeof raw === "object") registered = Object.keys(raw);
    }
  } catch { registered = []; }
  return {
    registeredCommands: registered,
    ledger: globalThis.__LAND_CONFORMANCE__?.commands ?? null,
  };
})()"#;

/// The applied-effect ledger observer expression.
pub const EFFECTS: &str = r#"(() => {
  const ledger = globalThis.__LAND_CONFORMANCE__?.effects ?? null;
  const entries = Array.isArray(ledger) ? ledger : (Array.isArray(ledger?.entries) ? ledger.entries : []);
  return {
    present: ledger !== null,
    entries,
    entryCount: entries.length,
    evicted: typeof ledger?.evicted === "number" ? ledger.evicted : 0,
    ledger,
  };
})()"#;

/// The terminal observer expression.
pub const TERMINAL: &str = r#"(() => {
  const readLines = (node) => Array.from(node.querySelectorAll(".xterm-rows > div, .xterm-rows"))
    .map((row) => (row.textContent || "").replace(/\s+$/g, "").trim())
    .filter((line) => line.length > 0);
  const terminals = Array.from(document.querySelectorAll(".terminal-wrapper, .terminal-editor .xterm")).map((node, index) => ({
    index,
    text: (node.textContent || "").replace(/\s+/g, " ").trim(),
    lines: readLines(node),
  }));
  const activeNode = document.querySelector(".terminal-wrapper.active") || document.querySelector(".terminal-editor .xterm");
  return {
    count: document.querySelectorAll(".terminal-wrapper, .terminal-editor").length,
    terminals,
    activeText: activeNode ? (activeNode.textContent || "").replace(/\s+/g, " ").trim() : "",
    activeLines: activeNode ? readLines(activeNode) : [],
  };
})()"#;

/// The Sky webview bridge observer expression.
pub const SKY_BRIDGE: &str = r#"(() => {
  const cleanup = window.__CEL_SKY_BRIDGE_CLEANUP__;
  const services = globalThis.__CEL_SERVICES__ || {};
  return {
    installed: typeof cleanup === "function",
    workbenchRootPresent: !!document.querySelector(".monaco-workbench"),
    readyState: document.readyState,
    servicesPresent: Object.keys(services).length > 0,
  };
})()"#;

/// The observer names in catalog order.
pub fn Identifiers() -> Vec<&'static str> {

	vec![
		"dom-ids",

		"statusbar",

		"scm",

		"editors",

		"language-providers",

		"session-scope",

		"notifications",

		"dialogs",

		"commands",

		"effects",

		"terminal",

		"sky-bridge",
	]
}

/// The JavaScript expression of one named observer.
pub fn Expression(Name: &str) -> Option<&'static str> {

	match Name {
		"dom-ids" => Some(DOM_IDS),

		"statusbar" => Some(STATUSBAR),

		"scm" => Some(SCM),

		"editors" => Some(EDITORS),

		"language-providers" => Some(LANGUAGE_PROVIDERS),

		"session-scope" => Some(SESSION_SCOPE),

		"notifications" => Some(NOTIFICATIONS),

		"dialogs" => Some(DIALOGS),

		"commands" => Some(COMMANDS),

		"effects" => Some(EFFECTS),

		"terminal" => Some(TERMINAL),

		"sky-bridge" => Some(SKY_BRIDGE),

		_ => None,
	}
}
