import { CATEGORIES } from "./features.js";

document.documentElement.classList.add("js");
const reduceMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
const EASE = "cubic-bezier(0.16, 1, 0.3, 1)";

// Run `change`, then animate `el` from its old height to its new one, so nothing below it jumps.
function smoothHeight(el, change) {
  if (!el || reduceMotion) return change();
  const from = el.getBoundingClientRect().height;
  el.getAnimations().forEach((a) => a.cancel());
  change();
  const to = el.getBoundingClientRect().height;
  if (Math.abs(from - to) < 1) return;
  el.style.overflow = "clip";
  const a = el.animate({ height: [`${from}px`, `${to}px`] }, { duration: 420, easing: EASE });
  a.onfinish = a.oncancel = () => (el.style.overflow = "");
}
// Fade new content in where old content was.
function fadeIn(el) {
  if (el && !reduceMotion) el.animate({ opacity: [0, 1], translate: ["0 6px", "0 0"] }, { duration: 320, easing: EASE });
}

const esc = (s) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);

/* ---------- Copy button (Invoker Commands, with a click fallback) ---------- */
const timers = new WeakMap();
async function copy(button, target) {
  const text = target.innerText.trim();
  let ok = true;
  try { await navigator.clipboard.writeText(text); } catch { ok = false; }
  const tip = button.nextElementSibling;
  clearTimeout(timers.get(button));
  tip.textContent = "";
  requestAnimationFrame(() => (tip.textContent = ok ? "Copied" : "Copy failed, select the line instead"));
  timers.set(button, setTimeout(() => (tip.textContent = ""), 2000));
}
if ("CommandEvent" in window) {
  document.addEventListener("command", (e) => { if (e.command === "--copy") copy(e.source, e.target); }, true);
} else {
  document.addEventListener("click", (e) => {
    const b = e.target.closest('button[command="--copy"]');
    if (b) copy(b, document.getElementById(b.getAttribute("commandfor")));
  });
}

/* ---------- The working menu (a dry run of the real one) ---------- */
const FIRST_SETUP = ["--pacman", "--mirrors", "--aur", "--time-sync", "--gaming", "--audio", "--bluetooth", "--ssd", "--zram", "--fonts", "--shell", "--git"];
const ALL = CATEGORIES.flatMap((c) => c.features.map((f) => ({ ...f, cat: c.name })));
const tui = document.getElementById("tui");
let ui = { view: "main", idx: 0 };

function planLines(f) {
  if (!f.plan) return "";
  return `\n<b>This will:</b>\n` + f.plan.map(([k, v]) => `  ${esc((k + ":").padEnd(10))}${esc(v)}`).join("\n") + "\n";
}
function runLines(f) {
  return f.run.map((r) => (r.startsWith("[dry-run]") ? `<span class="dim">${esc(r)}</span>` : `<span class="dim">[dry-run] would run:</span> ${esc(r)}`)).join("\n");
}
function wrapCmds(text) {
  // Keep long commands inside the fragment without a scrollbar.
  return text.replace(/(.{1,56})(\s|$)/g, "$1\n    ").trimEnd();
}
function rows(items) {
  return items.map((label, i) => `<span class="row${i === ui.idx ? " active" : ""}" data-i="${i}">${i === ui.idx ? '<span class="hi">❯</span>' : " "} ${label}</span>`).join("");
}
function renderTui() {
  if (!tui) return;
  const top = `<span class="dim">lazy-arch v2.1.0 · dry run, nothing changes</span>\n\n`;
  let body = "";
  if (ui.view === "main") {
    const items = ["First Setup", ...CATEGORIES.map((c) => {
      const n = c.features.filter((f) => f.checked).length;
      return `${esc(c.name.padEnd(12))} <span class="dim">${n ? `0/${n}` : ""}</span>`;
    }), "Exit"];
    body = `<span class="q">Select an option (Esc quits) ›</span>\n${rows(items)}`;
  } else if (ui.view === "cat") {
    const c = CATEGORIES[ui.cat];
    body = `<span class="q">${esc(c.name)} (Esc goes back) ›</span>\n${rows(c.features.map((f) => esc(f.name)))}`;
  } else if (ui.view === "first") {
    const steps = ALL.filter((f) => FIRST_SETUP.includes(f.flag));
    body = `<span class="q">Select what to run in First Setup ›</span>\n` +
      steps.map((f, i) => `<span class="row${i === ui.idx ? " active" : ""}" data-i="${i}">${i === ui.idx ? '<span class="hi">❯</span>' : " "} <span class="ok">✔</span> ${esc(f.name)}</span>`).join("") +
      `<span class="hint">Space ticks, Enter runs. ${steps.length} steps picked.</span>`;
  } else if (ui.view === "plan" || ui.view === "run") {
    const f = ui.feature;
    body = planLines(f);
    if (ui.view === "plan") {
      body += f.plan ? `<span class="q">Continue? (y/n) ›</span> yes\n<span class="hint">Enter runs it (dry), Esc cancels.</span>` : "";
    } else {
      body += (f.plan ? `<span class="ok">✔</span> Continue? <span class="dim">·</span> yes\n` : "") + wrapCmds(runLines(f)) +
        `\n<span class="dim">[dry-run] would end with:</span> ${esc(f.name)} done.\n\n<span class="dim">Press Enter to continue</span>`;
    }
  } else if (ui.view === "first-run") {
    const steps = ALL.filter((f) => FIRST_SETUP.includes(f.flag));
    body = `<b>Starting First Setup...</b>\n\n` + steps.slice(0, 3).map((f) => `<span class="hi">==></span> ${esc(f.name)}\n` + wrapCmds(runLines(f))).join("\n") +
      `\n<span class="dim">…and ${steps.length - 3} more steps.</span>\n\n<span class="dim">Press Enter to continue</span>`;
  } else if (ui.view === "bye") {
    body = `Bye. Run <span class="hi">lazy-arch</span> again any time.\n\n<span class="dim">Press Enter to go back to the menu</span>`;
  }
  const next = top + body;
  if (tui.innerHTML !== next) smoothHeight(tui, () => (tui.innerHTML = next));
}
function listLength() {
  if (ui.view === "main") return CATEGORIES.length + 2;
  if (ui.view === "cat") return CATEGORIES[ui.cat].features.length;
  if (ui.view === "first") return FIRST_SETUP.length;
  return 0;
}
function enter() {
  if (ui.view === "main") {
    if (ui.idx === 0) ui = { view: "first", idx: 0 };
    else if (ui.idx <= CATEGORIES.length) ui = { view: "cat", cat: ui.idx - 1, idx: 0 };
    else ui = { view: "bye" };
  } else if (ui.view === "cat") {
    const f = CATEGORIES[ui.cat].features[ui.idx];
    ui = { view: f.plan ? "plan" : "run", cat: ui.cat, idx: ui.idx, feature: f };
  } else if (ui.view === "plan") ui = { ...ui, view: "run" };
  else if (ui.view === "run") ui = { view: "cat", cat: ui.cat, idx: ui.idx };
  else if (ui.view === "first") ui = { view: "first-run" };
  else ui = { view: "main", idx: 0 };
  renderTui();
}
function back() {
  if (ui.view === "cat") ui = { view: "main", idx: ui.cat + 1 };
  else if (ui.view === "plan" || ui.view === "run") ui = { view: "cat", cat: ui.cat, idx: ui.idx };
  else if (ui.view !== "main") ui = { view: "main", idx: 0 };
  renderTui();
}
tui?.addEventListener("keydown", (e) => {
  const n = listLength();
  if (e.key === "ArrowDown" && n) ui.idx = (ui.idx + 1) % n;
  else if (e.key === "ArrowUp" && n) ui.idx = (ui.idx - 1 + n) % n;
  else if (e.key === "Enter") return e.preventDefault(), enter();
  else if (e.key === "Escape" || e.key === "q") return e.preventDefault(), back();
  else return;
  e.preventDefault();
  renderTui();
});
tui?.addEventListener("click", (e) => {
  const row = e.target.closest(".row");
  if (row) { ui.idx = Number(row.dataset.i); enter(); }
  else if (listLength() === 0) enter();
});
renderTui();

/* ---------- The dry-run switch ---------- */
const showcase = document.getElementById("dry-run");
document.getElementById("dry-switch")?.addEventListener("click", (e) => {
  const on = e.currentTarget.getAttribute("aria-checked") !== "true";
  e.currentTarget.setAttribute("aria-checked", String(on));
  showcase.dataset.state = on ? "on" : "off";
});

/* ---------- Features: a list, a gliding highlight and a detail panel ---------- */
const list = document.getElementById("feature-list");
const search = document.getElementById("feature-search");
const wrap = document.getElementById("list-wrap");
const glide = wrap?.querySelector(".glide");
const detail = document.querySelector(".feature-detail");
const detailBody = detail?.querySelector(".fd-body");
function detailHtml(f) {
  const plan = f.plan
    ? `<p class="fd-label">This will:</p><dl class="fd-plan">${f.plan.map(([k, v]) => `<dt>${esc(k)}</dt><dd>${esc(v)}</dd>`).join("")}</dl>`
    : `<p class="fd-label">No questions, it runs straight away:</p>`;
  return `<div class="fd-top"><h3>${esc(f.name)}</h3><code>${esc(f.flag)}</code></div>
    <p class="fd-cat">${esc(f.cat)} menu</p>
    <p class="fd-about">${esc(f.about)}</p>
    ${plan}
    <pre class="fd-run">${f.run.map((r) => (r.startsWith("[dry-run]") ? esc(r) : "$ " + esc(r))).join("\n")}</pre>`;
}
if (list) {
  list.innerHTML = ALL.map((f, i) => `
    <li role="option" id="opt-${i}" aria-selected="${i === 0}" data-i="${i}"
        data-text="${esc((f.name + " " + f.flag + " " + f.cat + " " + f.about + " " + f.run.join(" ")).toLowerCase())}">${esc(f.name)}</li>`).join("");
  const visible = () => [...list.children].filter((li) => !li.hidden);
  let current = null;
  const placeGlide = (instant) => {
    if (!current || current.hidden) { glide.style.opacity = 0; return; }
    const w = wrap.getBoundingClientRect(), r = current.getBoundingClientRect();
    glide.style.transition = instant || reduceMotion ? "none" : "";
    glide.style.opacity = 1;
    glide.style.width = `${r.width}px`;
    glide.style.height = `${r.height}px`;
    glide.style.translate = `${r.left - w.left}px ${r.top - w.top}px`;
  };
  const select = (li, instant) => {
    if (!li || li === current) return;
    list.querySelectorAll('[aria-selected="true"]').forEach((x) => x.setAttribute("aria-selected", "false"));
    li.setAttribute("aria-selected", "true");
    current = li;
    search.setAttribute("aria-activedescendant", li.id);
    placeGlide(instant);
    smoothHeight(detail, () => (detailBody.innerHTML = detailHtml(ALL[li.dataset.i])));
    fadeIn(detailBody);
  };
  select(list.children[0], true);
  addEventListener("resize", () => placeGlide(true));
  document.fonts?.ready.then(() => placeGlide(true));
  list.addEventListener("pointerover", (e) => { if (e.pointerType === "mouse") select(e.target.closest("li")); });
  list.addEventListener("click", (e) => select(e.target.closest("li")));
  search.addEventListener("input", () => {
    const q = search.value.trim().toLowerCase();
    smoothHeight(wrap, () => {
      [...list.children].forEach((li) => (li.hidden = q && !li.dataset.text.includes(q)));
      wrap.querySelector(".command-empty").hidden = visible().length > 0;
    });
    const v = visible();
    if (v.length) { if (current?.hidden || !v.includes(current)) { current = null; select(v[0], true); } else placeGlide(true); }
    else glide.style.opacity = 0;
  });
  search.addEventListener("keydown", (e) => {
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault();
    const v = visible(), cur = v.indexOf(current);
    const next = v[(cur + (e.key === "ArrowDown" ? 1 : -1) + v.length) % v.length];
    select(next);
    next?.scrollIntoView({ block: "nearest" });
  });
}

/* ---------- How it works: replay of a real recording ---------- */
const STAGES = [
  { t: 0.2, clause: "First, open the menu" },
  { t: 4.1, clause: "Then, pick a feature" },
  { t: 7.8, clause: "Next, read the plan" },
  { t: 10, clause: "Last, watch it run" },
];
async function startPlayer() {
  const host = document.getElementById("term");
  if (!host) return;
  const XTERM = "https://cdn.jsdelivr.net/npm/@xterm/xterm@5.5.0";
  const css = Object.assign(document.createElement("link"), { rel: "stylesheet", href: `${XTERM}/css/xterm.css` });
  document.head.append(css);
  await new Promise((ok, fail) => document.head.append(Object.assign(document.createElement("script"), { src: `${XTERM}/lib/xterm.js`, onload: ok, onerror: fail })));
  const data = await (await fetch(new URL("session.json", import.meta.url))).json();
  let at = 0;
  const frames = data.frames.map(([d, s]) => ({ t: (at += d), s }));
  const end = at;
  const slider = document.getElementById("stage");
  slider.max = end.toFixed(1);
  const size = () => Math.max(5, Math.min(13, Math.floor((host.clientWidth - 28) / (data.cols * 0.61))));
  const term = new Terminal({ cols: data.cols, rows: 24, fontFamily: '"JetBrains Mono", monospace', fontSize: size(), disableStdin: true, cursorBlink: false, theme: { background: "#283338", foreground: "#e6f2f8", cursor: "#283338" }, scrollback: 0 });
  term.open(host);

  const clause = document.querySelector(".how-clause");
  const names = [...document.querySelectorAll(".stage-names li")];
  const playBtn = document.getElementById("play");
  let pos = 0, written = 0, playing = false, last = 0;

  const showStage = () => {
    const i = STAGES.findLastIndex((s) => pos >= s.t - 0.05);
    const k = Math.max(0, i);
    if (clause.textContent !== STAGES[k].clause) clause.textContent = STAGES[k].clause;
    names.forEach((n, j) => n.classList.toggle("current", j === k));
    slider.value = pos.toFixed(1);
    slider.style.setProperty("--p", `${(pos / end) * 100}%`);
  };
  const writeUpTo = (t) => {
    while (written < frames.length && frames[written].t <= t) term.write(frames[written++].s);
  };
  const seek = (t) => {
    pos = Math.min(Math.max(t, 0), end);
    term.reset(); written = 0; writeUpTo(pos); showStage();
  };
  const setPlaying = (p) => {
    playing = p;
    playBtn.textContent = p ? "Pause" : "Play";
    playBtn.setAttribute("aria-label", p ? "Pause the recording" : "Play the recording");
    last = performance.now();
    if (p) requestAnimationFrame(tick);
  };
  const tick = (now) => {
    if (!playing) return;
    pos += (now - last) / 1000; last = now;
    if (pos >= end + 2) seek(0);
    else { writeUpTo(pos); showStage(); }
    requestAnimationFrame(tick);
  };
  slider.addEventListener("input", () => { setPlaying(false); seek(Number(slider.value)); });
  names.forEach((n) => n.addEventListener("click", () => { setPlaying(false); seek(Number(n.dataset.t)); }));
  playBtn.addEventListener("click", () => { if (pos >= end) seek(0); setPlaying(!playing); });

  seek(STAGES[0].t);
  if (reduceMotion) { setPlaying(false); return; }
  let started = false;
  new IntersectionObserver(([e]) => {
    if (e.isIntersecting && !started) { started = true; setPlaying(true); }
    else if (!e.isIntersecting && playing) setPlaying(false);
    else if (e.isIntersecting && started && !playing && playBtn.dataset.user !== "paused") setPlaying(true);
  }, { threshold: 0.4 }).observe(host);
  playBtn.addEventListener("click", () => (playBtn.dataset.user = playing ? "" : "paused"));
}
// Load xterm.js and the recording only when the section comes near.
const howEl = document.getElementById("how");
if (howEl) {
  const near = new IntersectionObserver(([e]) => { if (e.isIntersecting) { near.disconnect(); startPlayer().catch(() => {}); } }, { rootMargin: "600px" });
  near.observe(howEl);
}

/* ---------- FAQ: index on the left, one answer that follows the screen ---------- */
const bubble = document.querySelector(".faq-bubble");
const faqCard = document.querySelector(".faq-card");
const faqButtons = [...document.querySelectorAll(".faq-list button")];
const wide = () => matchMedia("(min-width: 900px)").matches;
let openBtn = null;
function pick(btn) {
  if (btn === openBtn) return;
  openBtn = btn;
  const show = () => faqButtons.forEach((b) => b.setAttribute("aria-expanded", String(b === btn)));
  if (wide() && bubble) {
    show();
    smoothHeight(bubble, () => {
      bubble.querySelector("h3").textContent = btn.textContent;
      bubble.querySelector("p").innerHTML = btn.nextElementSibling.querySelector("p").innerHTML;
    });
    fadeIn(bubble.querySelector("p"));
  } else {
    smoothHeight(faqCard, show);
    fadeIn(btn.nextElementSibling);
  }
}
faqButtons.forEach((b) => {
  b.addEventListener("click", () => pick(b));
  b.addEventListener("focus", () => wide() && pick(b));
  b.addEventListener("pointerenter", (e) => e.pointerType === "mouse" && wide() && pick(b));
});
if (faqButtons[0]) pick(faqButtons[0]);

/* ---------- Entrances ---------- */
const revealers = document.querySelectorAll(".reveal, .rest");
document.querySelectorAll(".tiles").forEach((g) => [...g.children].forEach((c, i) => c.style.setProperty("--i", i)));
const io = new IntersectionObserver((entries) => entries.forEach((e) => {
  if (e.isIntersecting) { e.target.classList.add("in"); io.unobserve(e.target); }
}), { threshold: 0.15 });
revealers.forEach((el) => io.observe(el));
