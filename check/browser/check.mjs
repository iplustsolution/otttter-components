import { spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const app = dirname(fileURLToPath(import.meta.url));
const port = process.env.PORT ?? "4397";
const origin = `http://127.0.0.1:${port}`;
const chromePath = process.env.CHROME ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const pause = (ms) => new Promise((done) => setTimeout(done, ms));
const server = spawn(join(app, "build", "every-component"), [], { cwd: app, env: { ...process.env, PORT: port }, stdio: "ignore" });
const profile = mkdtempSync(join(tmpdir(), "every-component-"));
const chrome = spawn(chromePath, ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--no-first-run", "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
let bad = 0;
const is = (name, got, want) => {
  const good = JSON.stringify(got) === JSON.stringify(want);
  bad += good ? 0 : 1;
  console.log(good ? "ok  " : "FAIL", name, good ? "" : `got ${JSON.stringify(got)}, wanted ${JSON.stringify(want)}`);
};

const wide = `(() => {
  const most = document.documentElement.clientWidth;
  if (document.documentElement.scrollWidth <= most) return [];
  const parts = [...document.querySelectorAll("main > *")];
  const looks = parts.map((e) => e.style.display);
  const only = (one) => parts.forEach((e, at) => { e.style.display = e === one ? looks[at] : "none"; });
  const out = parts.filter((e) => { only(e); return document.documentElement.scrollWidth > most; });
  parts.forEach((e, at) => { e.style.display = looks[at]; });
  return out.length ? out.map((e) => e.dataset.case ?? (e.id || e.tagName)) : ["the page"];
})()`;

const faint = `(() => {
  const paint = Object.assign(document.createElement("canvas"), { width: 1, height: 1 }).getContext("2d", { willReadFrequently: true });
  const known = new Map();
  const rgba = (color) => {
    if (!known.has(color)) {
      paint.clearRect(0, 0, 1, 1);
      paint.fillStyle = color;
      paint.fillRect(0, 0, 1, 1);
      const [r, g, b, a] = paint.getImageData(0, 0, 1, 1).data;
      known.set(color, [r, g, b, a / 255]);
    }
    return known.get(color);
  };
  const over = (top, under) => [0, 1, 2].map((i) => top[i] * top[3] + under[i] * (1 - top[3])).concat(1);
  const light = (c) => { const [r, g, b] = c.map((v) => { const s = v / 255; return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
  const base = matchMedia("(prefers-color-scheme: dark)").matches ? [12, 10, 9, 1] : [255, 255, 255, 1];
  const found = new Set();
  for (const e of document.querySelectorAll("[data-case] *")) {
    if (![...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim()) || e.closest("svg, progress, [aria-hidden=true], [hidden], :disabled, label:has(:disabled)") || e.getBoundingClientRect().width <= 1 || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const layers = [];
    let clear = true;
    for (let up = e; up && up.tagName !== "MAIN"; up = up.parentElement) {
      const s = getComputedStyle(up);
      if (s.backgroundImage !== "none" || s.opacity !== "1" || s.backgroundClip === "text" || up.querySelector(":scope > img")) { clear = false; break; }
      layers.push(rgba(s.backgroundColor));
      const under = up.matches("[data-bar~=glide] > [aria-pressed=true]") && up.parentElement.querySelector(":scope > .ot-slide:not([data-slide=line])");
      const slide = under && getComputedStyle(under);
      if (slide && slide.backgroundImage !== "none") { clear = false; break; }
      if (slide) layers.push(rgba(slide.backgroundColor));
      if (layers.at(-1)[3] === 1) break;
    }
    if (!clear) continue;
    const ground = layers.reduceRight((under, top) => over(top, under), base);
    const s = getComputedStyle(e);
    const text = over(rgba(s.color), ground);
    const [a, b] = [light(text), light(ground)].sort((x, y) => y - x);
    const ratio = (a + 0.05) / (b + 0.05);
    const size = parseFloat(s.fontSize);
    if (ratio < (size >= 24 || (size >= 18.66 && s.fontWeight >= 700) ? 3 : 4.5)) found.add(e.closest("[data-case]").dataset.case + ": " + e.textContent.trim().slice(0, 24) + " " + ratio.toFixed(2));
  }
  return [...found];
})()`;

try {
  const url = await new Promise((done, fail) => {
    let text = "";
    chrome.stderr.on("data", (part) => {
      text += part;
      const found = /ws:\/\/\S+/.exec(text);
      if (found) done(found[0]);
    });
    setTimeout(() => fail(new Error("Chrome did not start")), 20000).unref();
  });
  const target = (await (await fetch(`http://${new URL(url).host}/json/list`)).json()).find((one) => one.type === "page");
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done) => { socket.onopen = done; });
  const waiting = new Map();
  const errors = [];
  const asked = [];
  let next = 0;
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    waiting.get(message.id)?.(message);
    waiting.delete(message.id);
    if (message.method === "Runtime.exceptionThrown") errors.push(message.params.exceptionDetails.exception?.description ?? message.params.exceptionDetails.text);
    if (message.method === "Network.requestWillBeSent") asked.push(message.params.request.url);
  };
  const send = (method, params = {}) => new Promise((done) => { waiting.set(++next, done); socket.send(JSON.stringify({ id: next, method, params })); });
  const run = async (expression) => {
    const { result } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true, userGesture: true });
    return result.exceptionDetails ? `ERROR ${result.exceptionDetails.exception?.description}` : result.result.value;
  };
  const press = async (key, code, number, text) => {
    for (const type of ["keyDown", "keyUp"]) await send("Input.dispatchKeyEvent", { type, key, code, windowsVirtualKeyCode: number, ...(type === "keyDown" && text ? { text } : {}) });
    await pause(200);
  };
  const click = async (selector) => {
    const place = `(() => { const e = document.querySelector(${JSON.stringify(selector)}); e.scrollIntoView({ block: "center", behavior: "instant" }); const r = e.getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`;
    const under = (x, y) => run(`document.querySelector(${JSON.stringify(selector)}).contains(document.elementFromPoint(${x}, ${y}))`);
    let [x, y] = await run(place);
    for (let still = 0, turn = 0; still < 3 && turn < 40; turn += 1) {
      await pause(150);
      still = (await under(x, y)) ? still + 1 : 0;
      if (!still) [x, y] = await run(place);
    }
    for (const type of ["mousePressed", "mouseReleased"]) await send("Input.dispatchMouseEvent", { type, x, y, button: "left", clickCount: 1 });
    await pause(400);
  };
  const until = async (expression) => {
    for (let turn = 0; turn < 60; turn += 1) {
      if ((await run(expression)) === true) return true;
      await pause(250);
    }
    return false;
  };
  const size = (width) => send("Emulation.setDeviceMetricsOverride", { width, height: 900, deviceScaleFactor: 1, mobile: false });
  const scheme = (value) => send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value }] });
  await send("Runtime.enable");
  await send("Page.enable");
  await send("Network.enable");
  await pause(1000);

  await size(1280);
  await send("Page.navigate", { url: `${origin}/` });
  is("the browser takes over the page of every component", await until("document.querySelector('main')?.dataset.awake === 'true'"), true);
  await pause(2000);
  is("every component is on the page", await run("document.querySelectorAll('[data-case]').length >= 154"), true);
  for (const width of [360, 768, 1280]) {
    await size(width);
    await pause(700);
    is(`no sideways scrolling at ${width} px`, await run(wide), []);
  }
  for (const look of ["light", "dark"]) {
    await scheme(look);
    await pause(700);
    await until("!document.getAnimations().some((one) => one instanceof CSSTransition && one.playState === 'running' && /color/.test(one.transitionProperty))");
    is(`text is readable in ${look} mode`, await run(faint), []);
  }
  await scheme("light");
  is("no script errors with every component", errors, []);

  const first = await (await fetch(`${origin}/long`)).text();
  is("the server draws one page of the checkboxes", (first.match(/type="checkbox"[^>]*name="many"|name="many"[^>]*type="checkbox"/g) ?? []).length, 100);
  asked.length = 0;
  await send("Page.navigate", { url: `${origin}/long` });
  is("the long gallery comes down to one page", await until("document.querySelectorAll('#gallery > button').length === 100"), true);
  await pause(800);
  const boxes = "[...document.querySelectorAll('#checks input[type=checkbox]')].map((e) => e.value)";
  const sent = "JSON.stringify([...new FormData(document.querySelector('#form'))].map(([, value]) => value))";
  is("one page of checkboxes", await run(`${boxes}.length`), 100);
  await click("#checks input[value='City 0005']");
  await click("#checks nav [aria-label='Next page']");
  is("the next page of checkboxes", await run(`${boxes}[0]`), "City 0100");
  await click("#radios nav [aria-label='Next page']");
  await click("#toggles button");
  is("the form sends what is on other pages", await run(sent), '["City 0003","City 0005","City 0003","Bold"]');
  await click("#radios input[value='City 0101']");
  is("a new pick replaces the one on another page", await run(sent), '["City 0003","City 0005","City 0101","Bold"]');
  is("the timeline and the contents show a page", await run("[document.querySelectorAll('#timeline li, li #timeline').length || document.querySelectorAll('[id^=timeline] li').length, document.querySelectorAll('#toc li').length]"), [100, 100]);
  is("far options are skipped until they are near", await run("getComputedStyle(document.querySelector('#far label')).contentVisibility"), "auto");
  is("the big picture is not fetched before it is opened", asked.filter((one) => one.includes("/picture-")).length <= 101, true);
  is("the comparison comes down to one page", await run("document.querySelectorAll('#compare tbody tr').length"), 100);
  is("a lane draws its first cards", await run("document.querySelectorAll('#board-lane-0 [draggable=true]').length"), 100);
  await click("#board-lane-0-more");
  is("more cards on request, with the focus on the first new one", await run("[document.querySelectorAll('#board-lane-0 [draggable=true]').length, document.activeElement.id]"), [200, "board-c-0-100-up"]);
  await click("#board-c-0-1-up");
  is("a moved card keeps the focus", await run("document.activeElement.id"), "board-c-0-0-down");
  is("the chart keeps the peak", await run("[document.querySelector('#chart table').textContent.includes('999'), document.querySelectorAll('#chart tbody tr').length <= 600]"), [true, true]);
  await click("#errors a");
  is("the summary leads to the field", await run("document.activeElement.id"), "email");
  is("a loading field and table say so", await run("[document.querySelector('#slug').getAttribute('aria-busy'), document.querySelector('#table table').getAttribute('aria-busy'), document.querySelectorAll('#table tr[aria-hidden=true]:not([hidden])').length]"), ["true", "true", 4]);
  await click("#ready");
  is("and stop when they are ready", await run("[document.querySelector('#slug').getAttribute('aria-busy'), document.querySelector('#table table').getAttribute('aria-busy'), document.querySelectorAll('#table tr[aria-hidden=true]:not([hidden])').length]"), [null, null, 0]);
  await run("document.activeElement.blur(); scrollTo(0, 0); document.querySelector('#skip').focus()");
  await pause(400);
  is("the skip link shows on focus", await run("[getComputedStyle(document.querySelector('#skip')).opacity, document.querySelector('#skip').getBoundingClientRect().top >= 0]"), ["1", true]);
  await press("Enter", "Enter", 13, "\r");
  is("the skip link goes to the main part", await run("location.hash"), "#main");
  for (const list of ["far", "far-radios", "far-list", "far-timeline", "far-facts"]) {
    await run(`document.getElementById("${list}").scrollIntoView({ behavior: "instant" })`);
    await pause(300);
  }
  await run("scrollTo(0, 0)");
  await pause(500);
  for (const width of [360, 768, 1280]) {
    await size(width);
    await pause(500);
    is(`no sideways scrolling of the long page at ${width} px`, await run(wide), []);
  }
  is("no script errors with long lists", errors, []);
} catch (error) {
  bad += 1;
  console.log("FAIL", error.message);
} finally {
  chrome.kill();
  server.kill("SIGINT");
  await pause(500);
  rmSync(profile, { recursive: true, force: true });
}
process.exitCode = bad ? 1 : 0;
