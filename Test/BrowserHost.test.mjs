/**
 * # Maintain/Test/BrowserHost.test.mjs: end-to-end parity smoke for `Maintain Serve`
 *
 * The static browser host moved to the Rust `Maintain Serve` verb
 * (`Element/Maintain/Configuration/Source/Serve/**`). The path/MIME/HTTP parity
 * cases live as Rust unit tests in `Serve/Tests.rs`; this file keeps the
 * package-entry smoke: it launches the built Maintain binary with the same
 * arguments the packaged `serve.js` launcher passes and exercises GET, HEAD,
 * 404, 405, the `/vs` and `/Static/Application` aliases and the refused
 * internal paths over loopback.
 *
 * Authored-only test; run with `node --test Element/Maintain/Test/BrowserHost.test.mjs`
 * after building Maintain (`Target/debug/Maintain.exe` or `Target/release/Maintain.exe`,
 * or set `LAND_MAINTAIN_BINARY`).
 */

import assert from "node:assert/strict";

import { spawn, spawnSync } from "node:child_process";

import {
	existsSync,
	mkdirSync,
	mkdtempSync,
	rmSync,
	writeFileSync,
} from "node:fs";

import net from "node:net";
import { tmpdir } from "node:os";

import { dirname, join, resolve } from "node:path";

import test from "node:test";

import { fileURLToPath } from "node:url";

const Repository = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");

const Binary =
	process.env.LAND_MAINTAIN_BINARY ??
	[
		join(
			Repository,
			"Target",
			"debug",
			process.platform === "win32" ? "Maintain.exe" : "Maintain",
		),
		join(
			Repository,
			"Target",
			"release",
			process.platform === "win32" ? "Maintain.exe" : "Maintain",
		),
	].find((Each) => existsSync(Each)) ??
	join(
		Repository,
		"Target",
		"debug",
		process.platform === "win32" ? "Maintain.exe" : "Maintain",
	);

const Skip = existsSync(Binary)
	? false
	: `Maintain binary not built at ${Binary}; build Maintain before running this test`;

const Write = (Root, Relative, Text) => {
	const At = join(Root, Relative);

	mkdirSync(dirname(At), { recursive: true });

	writeFileSync(At, Text);
};

const Sleep = (Milliseconds) =>
	new Promise((Done) => setTimeout(Done, Milliseconds));

const FreePort = () =>
	new Promise((Done, Fail) => {
		const Server = net.createServer();

		Server.once("error", Fail);

		Server.listen(0, "127.0.0.1", () => {
			const Address = Server.address();

			Server.close(() =>
				Done(typeof Address === "object" && Address ? Address.port : 0),
			);
		});
	});

const Stop = async (Child) => {
	if (!Child || Child.exitCode !== null || Child.signalCode !== null) return;

	if (process.platform === "win32") {
		spawnSync("taskkill", ["/PID", String(Child.pid), "/T", "/F"], {
			stdio: "ignore",
			timeout: 10_000,
			windowsHide: true,
		});
	} else {
		Child.kill("SIGTERM");
	}

	await Promise.race([
		new Promise((Done) => Child.once("exit", Done)),
		Sleep(5000),
	]);
};

test(
	"serves the Sky page, browser bundle, compiled worker host and refusals over loopback",
	{ skip: Skip, timeout: 60_000 },
	async () => {
		const Root = mkdtempSync(join(tmpdir(), "land-browser-host-"));

		Write(Root, "Host/index.html", "<!doctype html><title>Land</title>");

		Write(Root, "Host/RestBundle/browser/workbench.entry.js", "export {};");

		Write(
			Root,
			"out/vs/workbench/api/worker/extensionHostWorkerMain.js",
			"export {};",
		);

		Write(Root, "product.json", '{"nameShort":"Land"}');

		const Port = await FreePort();

		const Base = `http://127.0.0.1:${Port}`;

		const Child = spawn(
			Binary,
			[
				"Serve",
				"--Root",
				Root,
				"--",
				"--start-server",
				"--host",
				"127.0.0.1",
				"--port",
				String(Port),
				"--without-connection-token",
				"--accept-server-license-terms",
			],
			{
				cwd: Root,
				env: { ...process.env },
				stdio: ["ignore", "pipe", "pipe"],
				windowsHide: true,
			},
		);

		let Log = "";

		Child.stdout.on("data", (Chunk) => {
			Log += Chunk.toString();
		});

		Child.stderr.on("data", (Chunk) => {
			Log += Chunk.toString();
		});

		try {
			let Healthy = false;

			const Deadline = Date.now() + 15_000;

			while (Date.now() < Deadline) {
				try {
					const Response = await fetch(`${Base}/`, {
						signal: AbortSignal.timeout(1000),
					});

					if (Response.status === 200) {
						Healthy = true;
						break;
					}
				} catch {
					/* not listening yet */
				}

				await Sleep(100);
			}

			assert.ok(Healthy, `Maintain Serve did not become healthy: ${Log}`);

			const Page = await fetch(`${Base}/`);

			assert.equal(Page.status, 200);

			assert.match(Page.headers.get("content-type"), /text\/html/);

			assert.match(await Page.text(), /<title>Land<\/title>/);

			const Bundle = await fetch(
				`${Base}/RestBundle/browser/workbench.entry.js`,
			);

			assert.equal(Bundle.status, 200);

			assert.match(
				Bundle.headers.get("content-type"),
				/text\/javascript/,
			);

			const Worker = await fetch(
				`${Base}/Static/Application/vs/workbench/api/worker/extensionHostWorkerMain.js`,
			);

			assert.equal(Worker.status, 200);

			assert.equal(await Worker.text(), "export {};");

			const Alias = await fetch(
				`${Base}/vs/workbench/api/worker/extensionHostWorkerMain.js`,
			);

			assert.equal(Alias.status, 200);

			assert.equal(await Alias.text(), "export {};");

			const Product = await fetch(
				`${Base}/Static/Application/product.json`,
			);

			assert.equal(Product.status, 200);

			assert.equal((await Product.json()).nameShort, "Land");

			const Head = await fetch(`${Base}/`, { method: "HEAD" });

			assert.equal(Head.status, 200);

			assert.equal(await Head.text(), "");

			const Missing = await fetch(`${Base}/missing.js`);

			assert.equal(Missing.status, 404);

			const Post = await fetch(`${Base}/`, { method: "POST" });

			assert.equal(Post.status, 405);

			assert.equal(Post.headers.get("allow"), "GET, HEAD");

			for (const Negative of [
				"/serve.js",
				"/Host/index.html",
				"/out/vs/workbench/api/worker/extensionHostWorker.js",
				"/rewrite/anything.json",
				"/Serve/Maintain.exe",
			]) {
				const Response = await fetch(`${Base}${Negative}`);

				assert.equal(
					Response.status,
					404,
					`${Negative} must be refused`,
				);
			}
		} finally {
			await Stop(Child);

			rmSync(Root, { force: true, recursive: true });
		}
	},
);
