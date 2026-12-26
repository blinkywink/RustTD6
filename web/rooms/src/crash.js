// RustTD6 crash reports (the launcher's "Send crash report", launcher/src/crash_session.rs).
//
//   POST /crash                  JSON {format:1, version, os, gpu?, mode?, map?, report}  -> 202
//   GET  /crashes?key=<key>      list of crash groups, newest first          (owner; CRASH_KEY secret)
//   GET  /crashes/<signature>?key=<key>   the latest report of a group, as text
//
// Reports are grouped by signature (the version and the first game frames of the backtrace, or the
// error for a crash with no backtrace); a group keeps a count, first and last seen and the latest
// report body only. Per-address rate limit (CRASHES binding), a size limit, a schema check, a second
// scrub of home folders and addresses, and a cap on groups so unique junk can't fill the database.
// Optional secret DISCORD_WEBHOOK: one message for a new signature only (never the report).

const MAX_BODY = 150 * 1024;
const MAX_GROUPS = 2000;
const KEEP_DAYS = 90;
const SIGNATURE = /^[0-9a-f]{16}$/;

/// Handles the crash routes; null when the path isn't one of them.
export async function crashRoute(request, env, path) {
  if (path === "/crash") return request.method === "POST" ? receive(request, env) : text("method", 405);
  if (path === "/crashes") return request.method === "GET" ? list(request, env) : text("method", 405);
  const one = path.match(/^\/crashes\/([0-9a-f]{16})$/);
  if (one) return request.method === "GET" ? show(request, env, one[1]) : text("method", 405);
  return null;
}

/// Hourly: groups not seen for KEEP_DAYS go.
export async function crashCleanup(env) {
  await env.DB.prepare("DELETE FROM crashes WHERE last_seen < ?").bind(now() - KEEP_DAYS * 86400).run();
}

async function receive(request, env) {
  if (!(await allowed(env.CRASHES, request))) return text("slow down", 429);
  if (Number(request.headers.get("content-length") || "0") > MAX_BODY) return text("too large", 413);
  const raw = await request.text();
  if (raw.length > MAX_BODY) return text("too large", 413);
  let body;
  try {
    body = JSON.parse(raw);
  } catch {
    return text("bad request", 400);
  }
  const bad = checkSchema(body);
  if (bad) return text(bad, 400);
  const report = scrub(body.report);
  const version = body.version.trim();
  const { signature, title } = signatureOf(version, report);
  const t = now();
  const known = await env.DB.prepare("SELECT count FROM crashes WHERE signature = ?").bind(signature).first();
  if (known) {
    await env.DB.prepare("UPDATE crashes SET count = count + 1, last_seen = ?, latest_report = ? WHERE signature = ?").bind(t, report, signature).run();
    return text("ok", 202);
  }
  const groups = await env.DB.prepare("SELECT COUNT(*) AS n FROM crashes").bind().first();
  if (groups && groups.n >= MAX_GROUPS) return text("full", 503);
  await env.DB.prepare("INSERT OR IGNORE INTO crashes (signature, title, version, count, first_seen, last_seen, latest_report) VALUES (?, ?, ?, 1, ?, ?, ?)")
    .bind(signature, title, version, t, t, report).run();
  await notify(env, `New RustTD6 crash: ${title} (${version}, ${String(body.os).slice(0, 60)})`);
  return text("ok", 202);
}

export function checkSchema(body) {
  if (!body || typeof body !== "object" || Array.isArray(body)) return "bad request";
  if (body.format !== 1) return "bad format";
  if (typeof body.version !== "string" || !/^[0-9A-Za-z._+-]{1,40}$/.test(body.version.trim())) return "bad version";
  if (typeof body.os !== "string" || body.os.length > 120) return "bad os";
  for (const k of ["gpu", "mode", "map"]) if (body[k] !== undefined && (typeof body[k] !== "string" || body[k].length > 200)) return `bad ${k}`;
  if (typeof body.report !== "string" || body.report.length < 10) return "bad report";
  return null;
}

/// Home folders and addresses out, whatever the client did (the launcher already scrubs).
export function scrub(report) {
  return report
    .replace(/([A-Za-z]:[\\/]+Users[\\/]+)[^\\/\r\n]+/gi, "$1<user>")
    .replace(/(\/(?:Users|home)\/)[^/\r\n\s]+/g, "$1<user>")
    .replace(/\b(?:\d{1,3}\.){3}\d{1,3}\b/g, "<ip>");
}

const RUNTIME = ["std::", "core::", "alloc::", "backtrace", "rust_begin_unwind", "__rust", "_rust", "btd6_game::crash_report::", "btd6_game::main::{{closure}}", "<alloc::boxed::Box"];

/// First game frames of a report's backtrace (function names only, past the panic machinery).
export function frames(report, max = 5) {
  const out = [];
  let started = false;
  const lines = report.split(/\r?\n/);
  const at = lines.findIndex((l) => l.trim() === "backtrace:");
  if (at < 0) return out;
  for (const line of lines.slice(at + 1)) {
    if (line.trim() === "") break;
    const m = line.trim().match(/^(\d+): (.+)$/);
    if (!m) continue;
    const name = m[2].trim();
    if (!started && RUNTIME.some((p) => name.startsWith(p))) continue;
    started = true;
    if (/[\\/]/.test(name) || name === "<unknown>") continue;
    out.push(name.slice(0, 160));
    if (out.length === max) break;
  }
  return out;
}

/// The group a report belongs to: a short hash and a title. Numbers in an error are ignored.
export function signatureOf(version, report) {
  const f = frames(report);
  let basis, title;
  if (f.length) {
    basis = f.join("|");
    title = `Crash in ${f[0]}`;
  } else {
    const exit = (report.match(/^exit: (.*)$/m) || [, ""])[1];
    const error = (report.match(/^error:\r?\n(.*)$/m) || [, "unknown"])[1];
    basis = `${exit.replace(/\d+/g, "#")}|${error.replace(/\d+/g, "#")}`.slice(0, 200);
    title = `Native crash: ${(exit || error).slice(0, 80)}`;
  }
  return { signature: fnv(`${version}|${basis}`), title: title.slice(0, 200) };
}

/// 64-bit FNV-1a as 16 hex digits (grouping only, not security).
function fnv(s) {
  let h = 0xcbf29ce484222325n;
  for (const b of new TextEncoder().encode(s)) h = ((h ^ BigInt(b)) * 0x100000001b3n) & 0xffffffffffffffffn;
  return h.toString(16).padStart(16, "0");
}

async function notify(env, content) {
  if (!env.DISCORD_WEBHOOK) return;
  try {
    await fetch(env.DISCORD_WEBHOOK, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ content: content.slice(0, 300) }) });
  } catch {}
}

async function authorised(request, env) {
  // Without CRASH_KEY the pages don't exist. Lookups share the address limit, so guessing gets nowhere.
  if (!env.CRASH_KEY) return text("not found", 404);
  if (!(await allowed(env.LOOKUPS, request))) return text("slow down", 429);
  const url = new URL(request.url);
  const auth = request.headers.get("Authorization") || "";
  const given = url.searchParams.get("key") || (auth.startsWith("Bearer ") ? auth.slice(7) : "");
  const [a, b] = await Promise.all([sha256(given), sha256(env.CRASH_KEY)]);
  return a === b ? null : text("not found", 404);
}

async function list(request, env) {
  const denied = await authorised(request, env);
  if (denied) return denied;
  const key = encodeURIComponent(new URL(request.url).searchParams.get("key") || "");
  const rows = (await env.DB.prepare("SELECT signature, title, version, count, first_seen, last_seen FROM crashes ORDER BY last_seen DESC LIMIT 500").bind().all()).results || [];
  const when = (s) => new Date(s * 1000).toISOString().replace("T", " ").slice(0, 16);
  const body = rows.map((r) => `<tr><td><a href="/crashes/${r.signature}${key ? `?key=${key}` : ""}">${esc(r.title)}</a></td><td>${esc(r.version)}</td><td>${r.count}</td><td>${when(r.first_seen)}</td><td>${when(r.last_seen)}</td></tr>`).join("");
  const page = `<!doctype html><meta charset="utf-8"><title>RustTD6 crashes</title><style>body{font:14px system-ui;margin:2em}td,th{padding:4px 12px;text-align:left}</style><h1>RustTD6 crashes</h1><table><tr><th>Crash</th><th>Version</th><th>Count</th><th>First seen (UTC)</th><th>Last seen (UTC)</th></tr>${body}</table>${rows.length ? "" : "<p>No crashes reported.</p>"}`;
  return new Response(page, { headers: { ...baseHeaders("text/html; charset=utf-8"), "Content-Security-Policy": "default-src 'none'; style-src 'unsafe-inline'; frame-ancestors 'none'" } });
}

async function show(request, env, signature) {
  const denied = await authorised(request, env);
  if (denied) return denied;
  if (!SIGNATURE.test(signature)) return text("not found", 404);
  const row = await env.DB.prepare("SELECT latest_report FROM crashes WHERE signature = ?").bind(signature).first();
  return row ? text(row.latest_report, 200) : text("not found", 404);
}

async function allowed(limiter, request) {
  if (!limiter) throw new Error("rate limit binding missing");
  const { success } = await limiter.limit({ key: request.headers.get("CF-Connecting-IP") || "local" });
  return success;
}

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);

function baseHeaders(type) {
  return {
    "Content-Type": type,
    "Cache-Control": "no-store",
    "Content-Security-Policy": "default-src 'none'; frame-ancestors 'none'",
    "X-Content-Type-Options": "nosniff",
    "Referrer-Policy": "no-referrer",
    "X-Frame-Options": "DENY",
  };
}

function text(body, status) {
  return new Response(body, { status, headers: baseHeaders("text/plain; charset=utf-8") });
}

async function sha256(s) {
  return Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(s))), (b) => b.toString(16).padStart(2, "0")).join("");
}

function now() {
  return Math.floor(Date.now() / 1000);
}
