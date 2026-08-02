/**
 * Fills in the real viewport height of every generated card.
 *
 * build-design-cards.ts emits the *declared* size — 1280 for a board, the
 * device size for a frame — because a card's height is a property of the
 * rendered result, not of anything in the source. Guessing gives the Design
 * System pane cards that clip their own content or float in dead space.
 *
 * Unlike aster's version this reads the width back out of each card's @dsCard
 * marker and re-emulates per card, because the bundle mixes 1280px boards with
 * 1440px desktop frames and 390px mobile frames. Measuring a mobile frame in a
 * 1440px window would render the desktop layout and report the wrong height.
 *
 * Renders over file:// through headless Chrome — no server, no port.
 *
 * Usage:  node scripts/measure-design-cards.mjs
 */
import { spawn } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const OUT = path.join(ROOT, "design/claude/pm-dashboard-aster-v1");
const PORT = 9343;
const CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

const cards = ["boards", "frames"].flatMap((dir) =>
  readdirSync(path.join(OUT, dir))
    .filter((f) => f.endsWith(".card.html"))
    .sort()
    .map((f) => path.join(dir, f)),
);

const profile = mkdtempSync(path.join(tmpdir(), "pm-design-measure-"));
const chrome = spawn(
  CHROME,
  ["--headless=new", `--remote-debugging-port=${PORT}`, `--user-data-dir=${profile}`,
   "--window-size=1440,900", "--allow-file-access-from-files",
   "--no-first-run", "--disable-gpu", "about:blank"],
  { stdio: "ignore" },
);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function targetWs() {
  for (let i = 0; i < 80; i += 1) {
    try {
      const list = await (await fetch(`http://127.0.0.1:${PORT}/json/list`)).json();
      const page = list.find((t) => t.type === "page");
      if (page?.webSocketDebuggerUrl) return page.webSocketDebuggerUrl;
    } catch {}
    await sleep(250);
  }
  throw new Error("chrome did not come up");
}

const ws = new WebSocket(await targetWs());
await new Promise((r) => (ws.onopen = r));

let id = 0;
const pending = new Map();
ws.onmessage = (e) => {
  const m = JSON.parse(e.data);
  if (m.id && pending.has(m.id)) {
    const p = pending.get(m.id);
    pending.delete(m.id);
    m.error ? p.reject(new Error(JSON.stringify(m.error))) : p.resolve(m.result);
  }
};
const send = (method, params = {}) =>
  new Promise((resolve, reject) => {
    const i = ++id;
    pending.set(i, { resolve, reject });
    ws.send(JSON.stringify({ id: i, method, params }));
  });
const evaluate = async (expression) =>
  (await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true }))
    .result?.value;

await send("Page.enable");
await send("Runtime.enable");

let overflowing = 0;
for (const card of cards) {
  const file = path.join(OUT, card);
  const source = readFileSync(file, "utf8");
  const declared = /viewport="(\d+)x(\d+)"/.exec(source);
  if (!declared) throw new Error(`${card} has no @dsCard viewport`);
  const width = Number(declared[1]);
  const mobile = width < 900;

  // Tall on purpose. scrollHeight never reports less than the viewport, so a
  // card measured in a 900px window comes back as exactly 900 whether it needs
  // 400 or 900 — the padding is invisible until the pane renders it.
  await send("Emulation.setDeviceMetricsOverride", {
    width, height: 6000, deviceScaleFactor: 1, mobile,
  });
  await send("Page.navigate", { url: `file://${file}` });
  await sleep(mobile ? 700 : 900);
  // Fonts change metrics; a card measured before they land is short by a line.
  await evaluate("document.fonts.ready.then(() => true)");
  await sleep(250);

  // The body box, not scrollHeight: body carries the card's own padding and is
  // the only element whose height is exactly the content's height.
  const size = await evaluate(`(() => {
    const b = document.body;
    return { h: Math.ceil(b.getBoundingClientRect().height),
             w: Math.ceil(Math.max(b.scrollWidth, document.documentElement.scrollWidth)) };
  })()`);

  writeFileSync(
    file,
    source.replace(/viewport="\d+x\d+"/, `viewport="${width}x${size.h}"`),
  );
  const overflow = size.w > width;
  if (overflow) overflowing += 1;
  console.log(
    `${card.padEnd(52)} ${width}x${size.h}${overflow ? `  ⚠ overflows to ${size.w}` : ""}`,
  );
}

console.log(
  `\n${cards.length} cards measured` +
    (overflowing ? `; ${overflowing} overflow horizontally` : "; no horizontal overflow"),
);
ws.close();
chrome.kill();
