const STORAGE_DRAFT = "p_logic:draft:";
const STORAGE_COMPLETE = "p_logic:complete:";

const state = {
  exercises: [],
  availableRules: [],
  ruleEntries: [],
  current: null,
  rows: [],
  activeRow: -1,
  lastCitationInput: null,
  libraryReady: false,
  wasm: null,
  draftTimer: null,
  checkTimer: null,
  generation: 0,
};

const $ = (selector) => document.querySelector(selector);
const elements = {
  catalogView: $("#catalog-view"),
  padView: $("#pad-view"),
  catalogButton: $("#catalog-button"),
  workHeading: $("#work-heading"),
  fullscreenButton: $("#fullscreen-button"),
  wasmStatus: $("#wasm-status"),
  groups: $("#exercise-groups"),
  catalogRules: $("#catalog-rules"),
  ruleCount: $("#rule-count"),
  progress: $("#exercise-progress"),
  lines: $("#proof-lines"),
  checkButton: $("#check-button"),
  proofStatus: $("#proof-status"),
  pageInput: $("#page-input"),
  textbook: $("#textbook-frame"),
};

function parseRuleEntries(text) {
  const entries = [];
  let current = null;
  const flush = () => {
    if (current) entries.push(current);
    current = null;
  };
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    const header = line.match(/^\[(.+)]$/);
    if (header) {
      flush();
      current = { id: header[1], text: "" };
    } else if (!line) {
      flush();
    } else if (current) {
      current.text = current.text ? `${current.text} ${line}` : line;
    }
  }
  flush();
  return entries;
}

function isCompleted(id) {
  return localStorage.getItem(STORAGE_COMPLETE + id) !== null;
}

function completedCount() {
  return state.exercises.filter((exercise) => isCompleted(exercise.id)).length;
}

function jumpToPage(page) {
  const safePage = Math.max(1, Math.min(77, Number(page) || 1));
  elements.pageInput.value = safePage;
  elements.textbook.src = `assets/textbook.pdf#page=${safePage}&zoom=page-width`;
}

function renderRuleCatalog() {
  elements.catalogRules.replaceChildren();
  const allowed = new Set(state.availableRules);
  const visible = state.ruleEntries.filter((entry) => !allowed.size || allowed.has(entry.id));
  for (const entry of visible) {
    const item = document.createElement("div");
    item.className = "catalog-rule";
    const id = document.createElement("strong");
    id.textContent = entry.id;
    item.append(id, document.createTextNode(entry.text));
    elements.catalogRules.append(item);
  }
  elements.ruleCount.textContent = `${visible.length} 条`;
}

function exerciseCard(exercise) {
  const card = document.createElement("div");
  card.className = "exercise-card";
  card.tabIndex = 0;
  card.setAttribute("role", "button");

  const id = document.createElement("span");
  id.className = "exercise-id";
  id.textContent = exercise.id;

  const formula = document.createElement("div");
  formula.className = "exercise-formula";
  const premises = document.createElement("p");
  premises.className = "premise-preview";
  premises.textContent = exercise.premises.join("；");
  const conclusion = document.createElement("p");
  conclusion.textContent = `∴ ${exercise.conclusion}`;
  formula.append(premises, conclusion);

  const meta = document.createElement("div");
  meta.className = "exercise-meta";
  if (isCompleted(exercise.id)) {
    const complete = document.createElement("span");
    complete.className = "complete-mark";
    complete.textContent = "已完成";
    meta.append(complete);
  }
  const page = document.createElement("button");
  page.className = "textbook-link";
  page.textContent = `教材第 ${exercise.page} 页`;
  page.addEventListener("click", (event) => {
    event.stopPropagation();
    jumpToPage(exercise.page);
  });
  meta.append(page);

  card.append(id, formula, meta);
  const open = () => openExercise(exercise.id);
  card.addEventListener("click", open);
  card.addEventListener("keydown", (event) => {
    if (event.key === "Enter" || event.key === " ") {
      event.preventDefault();
      open();
    }
  });
  return card;
}

function renderCatalog() {
  elements.groups.replaceChildren();
  const sections = ["11.1", "11.2", "11.3"];
  for (const section of sections) {
    const group = document.createElement("section");
    group.className = "exercise-group";
    const title = document.createElement("h3");
    title.textContent = `小节 ${section}`;
    const list = document.createElement("div");
    list.className = "exercise-list";
    for (const exercise of state.exercises.filter((item) => item.id.startsWith(section + "."))) {
      list.append(exerciseCard(exercise));
    }
    group.append(title, list);
    elements.groups.append(group);
  }
  elements.progress.textContent = `${completedCount()} / ${state.exercises.length} 已完成`;
}

function initialRows(exercise) {
  return [
    ...exercise.premises.map((body) => ({ body, citation: "" })),
    { body: "", citation: "" },
  ];
}

function loadRows(exercise) {
  const completed = localStorage.getItem(STORAGE_COMPLETE + exercise.id);
  if (completed) {
    try { return JSON.parse(completed).rows; } catch { localStorage.removeItem(STORAGE_COMPLETE + exercise.id); }
  }
  const draft = sessionStorage.getItem(STORAGE_DRAFT + exercise.id);
  if (draft) {
    try { return JSON.parse(draft).rows; } catch { sessionStorage.removeItem(STORAGE_DRAFT + exercise.id); }
  }
  return initialRows(exercise);
}

function saveDraftNow() {
  if (!state.current || isCompleted(state.current.id)) return;
  sessionStorage.setItem(
    STORAGE_DRAFT + state.current.id,
    JSON.stringify({ rows: state.rows }),
  );
}

function scheduleDraftSave() {
  clearTimeout(state.draftTimer);
  state.draftTimer = setTimeout(saveDraftNow, 500);
}

function clearErrors() {
  for (const row of elements.lines.querySelectorAll(".proof-line")) {
    row.classList.remove("error", "success");
    const message = row.querySelector(".line-error");
    if (message) message.remove();
  }
}

function setLineError(rowIndex, message) {
  const row = elements.lines.children[rowIndex];
  if (!row) return;
  row.classList.add("error");
  if (!row.querySelector(".line-error")) {
    const error = document.createElement("div");
    error.className = "line-error";
    error.textContent = message;
    row.append(error);
  }
}

function showStatus(message, kind = "") {
  elements.proofStatus.textContent = message;
  elements.proofStatus.className = `proof-status visible ${kind}`;
}

function collectProof() {
  const lines = [];
  const lineMap = [];
  state.rows.forEach((row, index) => {
    const body = row.body.trim();
    if (!body) return;
    const citation = row.citation.trim();
    lines.push(citation ? `${body} | ${citation}` : body);
    lineMap.push(index);
  });
  return { text: lines.join("\n"), lineMap };
}

function markCompletion() {
  localStorage.setItem(
    STORAGE_COMPLETE + state.current.id,
    JSON.stringify({ rows: state.rows, proof: collectProof().text }),
  );
  sessionStorage.removeItem(STORAGE_DRAFT + state.current.id);
}

function onEdit() {
  if (!state.current) return;
  localStorage.removeItem(STORAGE_COMPLETE + state.current.id);
  state.generation += 1;
  scheduleDraftSave();
  clearTimeout(state.checkTimer);
  state.checkTimer = setTimeout(runPartialCheck, 2200);
}

function createLine(row, index) {
  const container = document.createElement("div");
  container.className = "proof-line";
  container.dataset.index = index;

  const number = document.createElement("span");
  number.className = "line-number";
  number.textContent = index + 1;

  const bodyCell = document.createElement("div");
  bodyCell.className = "body-cell";
  const body = document.createElement("input");
  body.className = "proof-input";
  body.value = row.body;
  body.placeholder = "例如 A→B";
  body.setAttribute("aria-label", `第 ${index + 1} 行正文`);
  bodyCell.append(body);

  const citationCell = document.createElement("div");
  citationCell.className = "citation-cell";
  const citation = document.createElement("input");
  citation.className = "proof-input citation-input";
  citation.value = row.citation;
  citation.placeholder = "例如 1,2,MP";
  citation.setAttribute("aria-label", `第 ${index + 1} 行引用`);
  citationCell.append(citation);

  const remove = document.createElement("button");
  remove.className = "remove-line";
  remove.textContent = "×";
  remove.title = "删除此行";
  remove.setAttribute("aria-label", `删除第 ${index + 1} 行`);

  const activate = () => {
    state.activeRow = index;
    state.lastCitationInput = citation;
    container.classList.add("active");
  };
  body.addEventListener("focus", activate);
  citation.addEventListener("focus", activate);
  const deactivate = () => {
    container.classList.remove("active");
    if (state.activeRow === index) state.activeRow = -1;
    clearTimeout(state.checkTimer);
    state.checkTimer = setTimeout(runPartialCheck, 800);
  };
  body.addEventListener("blur", deactivate);
  citation.addEventListener("blur", deactivate);

  body.addEventListener("input", () => { row.body = body.value; onEdit(); });
  citation.addEventListener("input", () => { row.citation = citation.value; onEdit(); });
  remove.addEventListener("click", () => {
    if (state.rows.length === 1) {
      state.rows[0] = { body: "", citation: "" };
    } else {
      state.rows.splice(index, 1);
    }
    onEdit();
    renderLines();
  });

  container.append(number, bodyCell, citationCell, remove);
  return container;
}

function renderLines() {
  clearTimeout(state.checkTimer);
  elements.lines.replaceChildren();
  state.rows.forEach((row, index) => elements.lines.append(createLine(row, index)));
}

function renderPadRules() {
  const container = $("#pad-rules");
  container.replaceChildren();
  const allowed = new Set(state.availableRules);
  for (const entry of state.ruleEntries.filter((item) => !allowed.size || allowed.has(item.id))) {
    const button = document.createElement("button");
    button.className = "rule-chip";
    button.textContent = entry.id;
    button.title = entry.text;
    button.addEventListener("click", () => {
      const input = state.lastCitationInput && document.contains(state.lastCitationInput)
        ? state.lastCitationInput
        : elements.lines.querySelector(".proof-line:last-child .citation-input");
      if (!input) return;
      const prefix = input.value.trim();
      input.value = prefix ? `${prefix.replace(/,\s*$/, "")}, ${entry.id}` : entry.id;
      input.dispatchEvent(new Event("input", { bubbles: true }));
      input.focus();
    });
    container.append(button);
  }
}

function openExercise(id) {
  saveDraftNow();
  state.current = state.exercises.find((exercise) => exercise.id === id);
  state.rows = loadRows(state.current);
  state.activeRow = -1;
  state.lastCitationInput = null;
  elements.catalogView.hidden = true;
  elements.padView.hidden = false;
  elements.catalogButton.hidden = false;
  elements.workHeading.innerHTML = "<span class='toolbar-kicker'>证明 pad</span><strong>逐行构造并核对证明</strong>";
  $("#pad-exercise-id").textContent = state.current.id;
  $("#pad-premises").textContent = state.current.premises.join("；") || "无";
  $("#pad-conclusion").textContent = state.current.conclusion;
  $("#pad-page-button").onclick = () => jumpToPage(state.current.page);
  elements.proofStatus.className = "proof-status";
  renderPadRules();
  renderLines();
}

function showCatalog() {
  saveDraftNow();
  state.current = null;
  elements.padView.hidden = true;
  elements.catalogView.hidden = false;
  elements.catalogButton.hidden = true;
  elements.workHeading.innerHTML = "<span class='toolbar-kicker'>提取文档</span><strong>名词、规则与习题目录</strong>";
  renderCatalog();
}

function errorLineIndex(result, lineMap) {
  const match = result.match(/Proof line (\d+)/);
  if (!match) return -1;
  const proofLine = Number(match[1]) - 1;
  return lineMap[proofLine] ?? -1;
}

function runPartialCheck() {
  if (!state.libraryReady || !state.current) return;
  const { text, lineMap } = collectProof();
  if (!text) return;
  const generation = state.generation;
  const result = state.wasm.check_proof(text);
  if (generation !== state.generation || result === "证明成立") return;
  const index = errorLineIndex(result, lineMap);
  if (index >= 0 && index !== state.activeRow && state.rows[index].body.trim()) {
    clearErrors();
    setLineError(index, result);
  }
}

function runExplicitCheck() {
  if (!state.libraryReady || !state.current) return;
  clearTimeout(state.checkTimer);
  clearErrors();
  const { text, lineMap } = collectProof();
  if (!text) {
    showStatus("请先输入至少一行公式。", "error");
    return;
  }
  const result = state.wasm.check_proof(text);
  if (result === "证明成立") {
    for (const index of lineMap) elements.lines.children[index]?.classList.add("success");
    markCompletion();
    showStatus("证明成立。本题已标记为完成。", "success");
    return;
  }
  const index = errorLineIndex(result, lineMap);
  if (index >= 0) setLineError(index, result);
  showStatus(result, "error");
  saveDraftNow();
}

function setupSplitter() {
  const splitter = $("#splitter");
  const workspace = $("#workspace");
  splitter.addEventListener("pointerdown", (event) => {
    if (window.innerWidth <= 760 || document.body.classList.contains("work-full")) return;
    splitter.setPointerCapture(event.pointerId);
    splitter.classList.add("dragging");
  });
  splitter.addEventListener("pointermove", (event) => {
    if (!splitter.classList.contains("dragging")) return;
    const rect = workspace.getBoundingClientRect();
    const percent = Math.max(25, Math.min(75, ((event.clientX - rect.left) / rect.width) * 100));
    workspace.style.setProperty("--left-pane", `${percent}%`);
  });
  const stop = () => splitter.classList.remove("dragging");
  splitter.addEventListener("pointerup", stop);
  splitter.addEventListener("pointercancel", stop);
  splitter.addEventListener("keydown", (event) => {
    if (!["ArrowLeft", "ArrowRight"].includes(event.key)) return;
    event.preventDefault();
    const current = parseFloat(getComputedStyle(workspace).getPropertyValue("--left-pane")) || 48;
    const next = current + (event.key === "ArrowLeft" ? -3 : 3);
    workspace.style.setProperty("--left-pane", `${Math.max(25, Math.min(75, next))}%`);
  });
}

async function initWasm(rulesText) {
  try {
    const wasm = await import("../pkg/p_logic.js");
    await wasm.default();
    const result = wasm.load_library(rulesText);
    if (!/^\d+$/.test(result)) throw new Error(result);
    state.wasm = wasm;
    state.libraryReady = true;
    elements.wasmStatus.textContent = `证明内核已就绪，加载 ${result} 条规则。`;
    elements.wasmStatus.className = "wasm-status ready";
    elements.checkButton.disabled = false;
  } catch (error) {
    elements.wasmStatus.textContent = `证明内核加载失败：${error.message || error}`;
    elements.wasmStatus.className = "wasm-status error";
  }
}

async function init() {
  const [exerciseResponse, rulesResponse] = await Promise.all([
    fetch("assets/exercises.json", { cache: "no-store" }),
    fetch("assets/rules.txt", { cache: "no-store" }),
  ]);
  if (!exerciseResponse.ok || !rulesResponse.ok) throw new Error("前端资源加载失败。");
  const exerciseData = await exerciseResponse.json();
  const rulesText = await rulesResponse.text();
  state.exercises = exerciseData.exercises;
  state.availableRules = exerciseData.available_rules || [];
  state.ruleEntries = parseRuleEntries(rulesText);
  renderRuleCatalog();
  renderCatalog();
  setupSplitter();
  await initWasm(rulesText);
}

$("#page-form").addEventListener("submit", (event) => {
  event.preventDefault();
  jumpToPage(elements.pageInput.value);
});
elements.catalogButton.addEventListener("click", showCatalog);
elements.fullscreenButton.addEventListener("click", () => {
  document.body.classList.toggle("work-full");
  elements.fullscreenButton.textContent = document.body.classList.contains("work-full") ? "退出全屏" : "操作区全屏";
});
$("#add-line-button").addEventListener("click", () => {
  state.rows.push({ body: "", citation: "" });
  onEdit();
  renderLines();
  elements.lines.querySelector(".proof-line:last-child .proof-input")?.focus();
});
elements.checkButton.addEventListener("click", runExplicitCheck);
window.addEventListener("beforeunload", saveDraftNow);

init().catch((error) => {
  elements.wasmStatus.textContent = error.message || String(error);
  elements.wasmStatus.className = "wasm-status error";
});
