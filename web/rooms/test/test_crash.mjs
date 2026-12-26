// The crash report routes of the Worker, against the local stand-in: node web/rooms/test/test_crash.mjs
import assert from "node:assert/strict";
import worker from "../src/worker.js";
import { environment } from "./dev_server.mjs";
import { frames, signatureOf, scrub } from "../src/crash.js";

const REPORT = (frame, extra = "") => `RustTD6 crash report.\n\nversion: 0.876\nos: windows x86_64\n\nerror:\npanicked at C:\\Users\\Jordan\\src\\hud.rs:10:5:\nboom ${extra}\n\nbacktrace:\n   0: std::backtrace::Backtrace::force_capture\n   1: btd6_game::crash_report::save\n   2: core::panicking::panic_fmt\n   3: ${frame}\n   4: btd6_game::frontend::FrontEnd::draw\n\nlast 1 log lines:\nconnected to 203.0.113.9:4000\n`;
const body = (report, over = {}) => JSON.stringify({ format: 1, version: "0.876", os: "windows x86_64", report, ...over });
const call = (env, method, path, { b, ip = "1.2.3.4", auth } = {}) => {
  const headers = { "CF-Connecting-IP": ip };
  if (auth) headers.Authorization = `Bearer ${auth}`;
  return worker.fetch(new Request(`https://x.test${path}`, { method, headers, body: b }), env);
};
const post = (env, b, ip) => call(env, "POST", "/crash", { b, ip });

{
  // Signatures ignore the panic machinery and line numbers; native crashes group by exit code.
  assert.deepEqual(frames(REPORT("btd6_game::hud::Hud::draw")), ["btd6_game::hud::Hud::draw", "btd6_game::frontend::FrontEnd::draw"]);
  const a = signatureOf("0.876", REPORT("btd6_game::hud::Hud::draw", "1"));
  assert.equal(a.signature, signatureOf("0.876", REPORT("btd6_game::hud::Hud::draw", "2")).signature);
  assert.notEqual(a.signature, signatureOf("0.877", REPORT("btd6_game::hud::Hud::draw")).signature);
  assert.notEqual(a.signature, signatureOf("0.876", REPORT("btd6_game::hud::Other::draw")).signature);
  assert.equal(a.title, "Crash in btd6_game::hud::Hud::draw");
  const n = signatureOf("0.876", "error:\nThe game closed unexpectedly: exit code 0xC0000005.\n\nexit: exit code 0xC0000005 (access violation)\n");
  assert.match(n.title, /^Native crash: exit code 0xC0000005/);
  assert.equal(scrub("C:\\Users\\Jordan\\x /home/bob/y /Users/amy/z 10.0.0.1").includes("Jordan"), false);
  assert.equal(scrub("/home/bob/y 10.0.0.1"), "/home/<user>/y <ip>");
}
{
  // Stored once per signature with a count; the newest report is kept; personal parts are scrubbed again.
  const env = environment();
  env.CRASH_KEY = "owner-key";
  assert.equal((await post(env, body(REPORT("btd6_game::hud::Hud::draw")))).status, 202);
  assert.equal((await post(env, body(REPORT("btd6_game::hud::Hud::draw", "again")))).status, 202);
  assert.equal((await post(env, body(REPORT("btd6_game::map::Map::load")))).status, 202);
  const rows = env.sqlite.prepare("SELECT * FROM crashes ORDER BY title").all();
  assert.equal(rows.length, 2);
  assert.equal(rows[0].count, 2);
  assert.ok(rows[0].latest_report.includes("again") && !rows[0].latest_report.includes("Jordan") && !rows[0].latest_report.includes("203.0.113.9"));
  // The list page and the latest report need the key.
  assert.equal((await call(env, "GET", "/crashes")).status, 404);
  assert.equal((await call(env, "GET", "/crashes?key=wrong")).status, 404);
  const page = await call(env, "GET", "/crashes?key=owner-key");
  assert.equal(page.status, 200);
  const html = await page.text();
  assert.ok(html.includes("Crash in btd6_game::hud::Hud::draw") && html.includes("/crashes/" + rows[0].signature));
  assert.ok(page.headers.get("content-type").startsWith("text/html"));
  const one = await call(env, "GET", `/crashes/${rows[0].signature}`, { auth: "owner-key" });
  assert.equal(one.status, 200);
  assert.ok((await one.text()).includes("again"));
  assert.equal((await call(env, "GET", `/crashes/${rows[0].signature}?key=nope`)).status, 404);
  assert.equal((await call({ ...env, CRASH_KEY: undefined }, "GET", "/crashes?key=owner-key")).status, 404, "no key set: no page");
  // Newest first.
  env.sqlite.prepare("UPDATE crashes SET last_seen = 5 WHERE title LIKE '%Hud%'").run();
  const order = (await (await call(env, "GET", "/crashes?key=owner-key")).text());
  assert.ok(order.indexOf("Map::load") < order.indexOf("Hud::draw"));
  // Titles are escaped.
  env.sqlite.prepare("UPDATE crashes SET title = '<script>x</script>'").run();
  assert.ok(!(await (await call(env, "GET", "/crashes?key=owner-key")).text()).includes("<script>x"));
}
{
  // Schema and size.
  const env = environment({ crashes: 1000 });
  for (const b of ["{", "[]", body("x".repeat(50), { format: 2 }), body("x".repeat(50), { version: "a b" }), body("short"), body("x".repeat(50), { os: 5 }), JSON.stringify({ format: 1 })]) {
    assert.equal((await post(env, b)).status, 400, b.slice(0, 40));
  }
  assert.equal((await post(env, body("x".repeat(160 * 1024)))).status, 413);
  assert.equal((await call(env, "GET", "/crash")).status, 405);
  assert.equal(env.sqlite.prepare("SELECT COUNT(*) AS n FROM crashes").get().n, 0);
}
{
  // Per address: 5 a minute; another address is fine. The group count is capped.
  const env = environment();
  const statuses = [];
  for (let i = 0; i < 7; i++) statuses.push((await post(env, body(REPORT(`btd6_game::f${i}`)))).status);
  assert.deepEqual(statuses, [202, 202, 202, 202, 202, 429, 429]);
  assert.equal((await post(env, body(REPORT("btd6_game::g")), "9.9.9.9")).status, 202);
  const full = environment({ crashes: 100000 });
  const insert = full.sqlite.prepare("INSERT INTO crashes VALUES (?, 't', '1', 1, 1, 1, 'r')");
  for (let i = 0; i < 2000; i++) insert.run(String(i).padStart(16, "0"));
  assert.equal((await post(full, body(REPORT("btd6_game::new")))).status, 503);
  assert.equal((await post(full, body(REPORT("btd6_game::new")), "2.2.2.2")).status, 503);
  // Without its binding it refuses.
  assert.equal((await call({ DB: env.DB }, "POST", "/crash", { b: body(REPORT("x")) })).status, 500);
}
{
  // Discord: one message per new signature, never the report.
  const env = environment();
  env.DISCORD_WEBHOOK = "https://discord.test/hook";
  const sent = [];
  const real = globalThis.fetch;
  globalThis.fetch = async (url, init) => { sent.push([url, init.body]); return new Response("", { status: 204 }); };
  try {
    await post(env, body(REPORT("btd6_game::hud::Hud::draw")));
    await post(env, body(REPORT("btd6_game::hud::Hud::draw")));
    await post(env, body(REPORT("btd6_game::other")));
  } finally {
    globalThis.fetch = real;
  }
  assert.equal(sent.length, 2);
  assert.ok(sent[0][1].includes("Crash in btd6_game::hud::Hud::draw") && !sent[0][1].includes("connected to"));
}
{
  // Old groups are cleaned up; the room routes still answer.
  const env = environment();
  await post(env, body(REPORT("btd6_game::old")));
  env.sqlite.prepare("UPDATE crashes SET last_seen = 1").run();
  await worker.scheduled({}, env);
  assert.equal(env.sqlite.prepare("SELECT COUNT(*) AS n FROM crashes").get().n, 0);
  assert.equal((await call(env, "GET", "/api/rooms/ZZZZZZZZ")).status, 404);
}
console.log("crash report routes: all checks passed");
