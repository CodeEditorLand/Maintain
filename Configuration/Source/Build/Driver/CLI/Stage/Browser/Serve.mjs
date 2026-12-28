/**
 * # Stage/Browser/Serve.mjs: static HTTP host for browser-shell Rest trees
 *
 * ## Contract
 *
 * - `MapPath(Pathname) -> Array<{ Base: "Host" | "Tree", Relative: string }>`:
 *   maps one request path to candidate files, in order. `/` maps to
 *   `Host/index.html`; `/Static/Application/vs/*` and the bare `/vs/*` alias
 *   map to `Tree/out/vs/*` (the bare alias covers the non-bundled
 *   `Workbench/Browser.astro` entry and upstream modules that request `/vs/...`
 *   at the origin root);
 *   `/Static/Application/{extensions,node_modules,node_modules.asar,resources}/*`
 *   and the root manifests map to `Tree/*`; every other `/Static/*` path and
 *   the Worker runtime, `RestBundle`, `_astro`, `Bundled`, `Favicon` and
 *   `Isolation` assets map to `Host/*`, except `/Static/node_modules*`,
 *   `/Static/extensions/*` and `/Static/extensions.manifest.json`, which map
 *   to `Tree/*`; other paths try `Host/*` then `Tree/*`.
 * - `ParseArguments(Arguments) -> { Host, Port }`: reads `--host` and `--port`
 *   (space or `=` form) and ignores the Rest server flags a package smoke
 *   passes, so one entry runs under the package launcher and a static smoke.
 * - `CreateServer(Options?) -> http.Server`: serves only GET and HEAD from the
 *   Rest tree root (`Root` defaults to this script's directory), refuses path
 *   traversal outside the selected base and falls back to `Host/index.html`
 *   for extensionless page routes. Internal paths (`/serve.js`, `/Host/*`,
 *   `/out/*`, `/rewrite/*`) are refused with 404; the compiled tree is only
 *   reachable through `/Static/Application/vs/*` and the `/vs/*` alias.
 * - `MIME`: extension-to-content-type table used for every response.
 *
 * ## Limits
 *
 * - Read-only static host: it does not implement the VS Code server API,
 *   WebSocket upgrade, authentication or server data directory. Those belong
 *   to the `Product=Server` tree's `serve.js` (`out/server-main.js`).
 * - `Host/` is staged by Maintain from `Element/Sky/Target` and the Worker
 *   runtime; this script reads it and never writes it.
 */

import { createReadStream, statSync } from "node:fs";

import { createServer } from "node:http";

import { extname, resolve, sep } from "node:path";

import { fileURLToPath } from "node:url";

const Tree = resolve(fileURLToPath(new URL(".", import.meta.url)));

export const MIME = {
	".cjs": "text/javascript; charset=utf-8",
	".css": "text/css; charset=utf-8",
	".html": "text/html; charset=utf-8",
	".ico": "image/x-icon",
	".jpeg": "image/jpeg",
	".jpg": "image/jpeg",
	".js": "text/javascript; charset=utf-8",
	".json": "application/json; charset=utf-8",
	".map": "application/json; charset=utf-8",
	".mjs": "text/javascript; charset=utf-8",
	".png": "image/png",
	".svg": "image/svg+xml",
	".ttf": "font/ttf",
	".txt": "text/plain; charset=utf-8",
	".wasm": "application/wasm",
	".woff": "font/woff",
	".woff2": "font/woff2",
	".xml": "application/xml; charset=utf-8",
};

/** Read `--host` and `--port` from the process arguments, ignoring other flags. */
export const ParseArguments = (Arguments = []) => {
	let Host = "127.0.0.1";

	let Port = 3000;

	for (let Index = 0; Index < Arguments.length; Index += 1) {
		const Argument = Arguments[Index];

		if (Argument === "--host" || Argument === "-H") {
			const Next = Arguments[Index + 1];

			if (Next && !Next.startsWith("-")) {
				Host = Next;

				Index += 1;
			}

			continue;
		}

		if (Argument === "--port" || Argument === "-p") {
			const Next = Number(Arguments[Index + 1]);

			if (Number.isInteger(Next) && Next > 0 && Next < 65536) {
				Port = Next;

				Index += 1;
			}

			continue;
		}

		if (Argument.startsWith("--host=")) {
			Host = Argument.slice("--host=".length);

			continue;
		}

		if (Argument.startsWith("--port=")) {
			const Next = Number(Argument.slice("--port=".length));

			if (Number.isInteger(Next) && Next > 0 && Next < 65536) {
				Port = Next;
			}
		}
	}

	return { Host, Port };
};

/** Map one request pathname to candidate files under `Host/` or the Rest tree. */
export const MapPath = (Pathname) => {
	let Clean = Pathname;

	try {
		Clean = decodeURIComponent(Pathname);
	} catch {
		return [];
	}

	Clean = Clean.replace(/\\/g, "/");

	if (!Clean.startsWith("/")) Clean = `/${Clean}`;

	// The host script and the internal `Host/` staging directory are never
	// request paths: `/serve.js` would expose the host source, and `/Host/...`
	// would bypass the `/RestBundle`/`/_astro`/`/Static/Bundled` aliases.
	if (
		Clean === "/serve.js" ||
		Clean === "/Host" ||
		Clean.startsWith("/Host/") ||
		Clean === "/out" ||
		Clean.startsWith("/out/") ||
		Clean === "/rewrite" ||
		Clean.startsWith("/rewrite/")
	) {
		return [];
	}

	if (Clean === "/" || Clean === "/index.html") {
		return [{ Base: "Host", Relative: "index.html" }];
	}

	// Bare `/vs/...` is the non-bundled Sky Browser layout's entry path and the
	// path some upstream modules request at the origin root. Serve it from the
	// compiled Rest tree exactly like `/Static/Application/vs/...`.
	if (Clean.startsWith("/vs/")) {
		return [{ Base: "Tree", Relative: `out${Clean}` }];
	}

	if (Clean.startsWith("/Static/Application/")) {
		const Rest = Clean.slice("/Static/Application/".length);

		if (Rest.startsWith("vs/")) {
			return [{ Base: "Tree", Relative: `out/${Rest}` }];
		}

		if (
			Rest.startsWith("extensions/") ||
			Rest.startsWith("node_modules/") ||
			Rest.startsWith("node_modules.asar/") ||
			Rest.startsWith("resources/") ||
			Rest === "product.json" ||
			Rest === "package.json" ||
			Rest === "extensions.manifest.json"
		) {
			return [{ Base: "Tree", Relative: Rest }];
		}

		return [{ Base: "Tree", Relative: `out/${Rest}` }];
	}

	if (Clean.startsWith("/Static/node_modules/")) {
		return [{ Base: "Tree", Relative: Clean.slice("/Static/".length) }];
	}

	if (Clean.startsWith("/Static/node_modules.asar/")) {
		return [{ Base: "Tree", Relative: Clean.slice("/Static/".length) }];
	}

	if (Clean.startsWith("/Static/extensions/")) {
		return [{ Base: "Tree", Relative: Clean.slice("/Static/".length) }];
	}

	if (Clean === "/Static/extensions.manifest.json") {
		return [{ Base: "Tree", Relative: "extensions.manifest.json" }];
	}

	if (Clean.startsWith("/Static/")) {
		return [{ Base: "Host", Relative: Clean.slice(1) }];
	}

	if (
		Clean.startsWith("/RestBundle/") ||
		Clean.startsWith("/_astro/") ||
		Clean.startsWith("/Bundled/") ||
		Clean.startsWith("/Favicon/") ||
		Clean.startsWith("/Isolation/") ||
		Clean.startsWith("/Worker/") ||
		Clean.startsWith("/Telemetry/") ||
		Clean === "/Worker.js" ||
		Clean === "/Manifest.json"
	) {
		return [{ Base: "Host", Relative: Clean.slice(1) }];
	}

	if (Clean === "/product.json") {
		return [
			{ Base: "Host", Relative: "product.json" },
			{ Base: "Tree", Relative: "product.json" },
		];
	}

	const Relative = Clean.slice(1);

	return [
		{ Base: "Host", Relative },
		{ Base: "Tree", Relative },
	];
};

/** Resolve one candidate inside its base, refusing traversal outside the base. */
const ResolveCandidate = (Root, Candidate) => {
	const Base = resolve(Root, Candidate.Base === "Host" ? "Host" : ".");

	const Target = resolve(Base, Candidate.Relative);

	if (Target !== Base && !Target.startsWith(Base + sep)) return null;

	try {
		return statSync(Target).isFile() ? Target : null;
	} catch {
		return null;
	}
};

/** Create the read-only static server for one Rest tree root. */
export const CreateServer = (Options = {}) => {
	const Root = resolve(Options.Root ?? Tree);

	return createServer((Request, Response) => {
		if (Request.method !== "GET" && Request.method !== "HEAD") {
			Response.writeHead(405, { Allow: "GET, HEAD" });

			Response.end("Method Not Allowed");

			return;
		}

		let Pathname = "/";

		try {
			Pathname = new URL(Request.url ?? "/", "http://localhost").pathname;
		} catch {
			Response.writeHead(400);

			Response.end("Bad Request");

			return;
		}

		const Candidates = MapPath(Pathname);

		let File = null;

		for (const Candidate of Candidates) {
			File = ResolveCandidate(Root, Candidate);

			if (File !== null) break;
		}

		// Extensionless page routes (`/Browser`, `/Bundled/Browser`) fall back
		// to the Astro page directory and then the root index.
		if (File === null && !extname(Pathname)) {
			const Clean = Pathname.replace(/^\/+|\/+$/g, "");

			for (const Candidate of [
				Clean ? { Base: "Host", Relative: `${Clean}/index.html` } : null,
				{ Base: "Host", Relative: "index.html" },
			]) {
				if (Candidate === null) continue;

				File = ResolveCandidate(Root, Candidate);

				if (File !== null) break;
			}
		}

		if (File === null) {
			Response.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });

			Response.end("Not Found");

			return;
		}

		let Size = 0;

		try {
			Size = statSync(File).size;
		} catch {
			Response.writeHead(404, { "Content-Type": "text/plain; charset=utf-8" });

			Response.end("Not Found");

			return;
		}

		Response.writeHead(200, {
			"Cache-Control": "no-cache",
			"Content-Length": Size,
			"Content-Type":
				MIME[extname(File).toLowerCase()] ??
				"application/octet-stream",
		});

		if (Request.method === "HEAD") {
			Response.end();

			return;
		}

		const Stream = createReadStream(File);

		Stream.on("error", () => Response.destroy());

		Stream.pipe(Response);
	});
};

if (
	process.argv[1] &&
	resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
	const { Host, Port } = ParseArguments(process.argv.slice(2));

	const Server = CreateServer();

	Server.listen(Port, Host, () => {
		console.log(`Browser host listening on http://${Host}:${Port}/`);
	});
}

export default CreateServer;
