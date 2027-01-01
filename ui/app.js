/* Murmur v0.3.0 — Grok Bot style UI Runtime */
const $ = (id) => document.getElementById(id);

const hasTauri = !!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);
const invoke = hasTauri
  ? (cmd, args) => window.__TAURI__.core.invoke(cmd, args)
  : async () => null;
const listen = (window.__TAURI__ && window.__TAURI__.event && window.__TAURI__.event.listen)
  ? (ev, cb) => window.__TAURI__.event.listen(ev, cb)
  : async () => () => {};

let appState = {
  settings: {
    mic_device: null,
    hotkey: "raw_copilot",
    notes_hotkey: "ctrl_alt_n",
    start_with_windows: false,
    custom_names: [],
    theme: "dark",
    accent: "red",
    onboarding_done: true,
    insert_method: "clipboard",
    solo_hold_ms: 250,
    debug_key_log: false,
  },
  notes: [],
  history: [],
  mics: [],
  engine: { ready: false, loading: true, error: null },
  data_dir: "",
  log_path: "",
};

let activeTab = "notes";
let activeNoteId = null;
let saveTimer = null;
let probeActive = false;
let lastProbe = null;
let micTestActive = false;
let notesRecording = false;
let notesProcessing = false;
let noteDictActive = false;
let noteDictBefore = "";
let noteDictAfter = "";
let notesTimerInterval = null;
let notesStartedAt = 0;
let welcomeStep = 1;
let customNamesDraft = [];
let toastTimer = null;

const SVG = {
  mic: '<svg width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="5.5" y="2" width="5" height="7.5" rx="2.5"/><path d="M3.2 7.8a4.8 4.8 0 0 0 9.6 0M8 12.6V14.5"/></svg>',
  copy: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="5.5" y="5.5" width="7.5" height="7.5" rx="1.5"/><path d="M3.5 10.5H3a1.5 1.5 0 0 1-1.5-1.5V3A1.5 1.5 0 0 1 3 1.5h6A1.5 1.5 0 0 1 10.5 3v.5"/></svg>',
  reinsert: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M10.5 3.5L13.5 6.5L10.5 9.5"/><path d="M13.5 6.5H6a3.5 3.5 0 0 0 0 7h1.5"/></svg>',
  trash: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 4.5h10M6 4.5V3a1 1 0 0 1 1-1h2a1 1 0 0 1 1 1v1.5M4.5 4.5l.6 8.3a1 1 0 0 0 1 .9h3.8a1 1 0 0 0 1-.9l.6-8.3"/></svg>',
  check: '<svg width="15" height="15" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3.5 8.5L6.5 11.5L12.5 5"/></svg>',
  lock: '<svg width="11" height="11" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><rect x="3.5" y="7" width="9" height="6.5" rx="1.5"/><path d="M5.5 7V5a2.5 2.5 0 0 1 5 0v2"/></svg>',
};

function escapeHtml(s) {
  return String(s || "")
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

const ALERT_ICON = '<svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="8" cy="8" r="6"/><path d="M8 5v3.5M8 11h.01"/></svg>';

function showToast(msg, isError) {
  const el = $("toast");
  const text = String(msg == null ? "" : msg);
  const err = isError === true || /fail|error|could not|couldn't|unable/i.test(text);
  el.classList.toggle("error", err);
  if (err) {
    // Errors always show an icon plus the reason text, never colour alone.
    el.innerHTML = '<span class="error-line">' + ALERT_ICON + "<span></span></span>";
    el.querySelector(".error-line span").textContent = text;
  } else {
    el.textContent = text;
  }
  el.classList.add("visible");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => el.classList.remove("visible"), 2200);
}

/* ---------------------------------------------------------------- Theme */
function resolvedTheme(theme) {
  if (theme === "light" || theme === "dark") return theme;
  return window.matchMedia && window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function applyTheme(theme) {
  const t = (theme === "light" || theme === "dark" || theme === "system") ? theme : "dark";
  document.documentElement.setAttribute("data-theme", t);
  const res = resolvedTheme(t);
  const iconSrc = res === "light" ? "icons/murmur-app-icon-light-48.png" : "icons/murmur-app-icon-48.png";
  if ($("brandIcon")) $("brandIcon").src = iconSrc;
  if ($("welcomeBrandIcon")) $("welcomeBrandIcon").src = iconSrc;

  document.querySelectorAll("#themeSegmented .seg-btn").forEach((btn) => {
    const active = btn.dataset.themeVal === t;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-checked", active ? "true" : "false");
  });
}

if (window.matchMedia) {
  window.matchMedia("(prefers-color-scheme: light)").addEventListener("change", () => {
    if (document.documentElement.getAttribute("data-theme") === "system") {
      applyTheme("system");
    }
  });
}

function applyAccent(accent) {
  const a = accent === "mono" ? "mono" : "red";
  document.documentElement.setAttribute("data-accent", a);
  document.querySelectorAll("#accentSegmented .seg-btn").forEach((btn) => {
    const active = btn.dataset.accentVal === a;
    btn.classList.toggle("active", active);
    btn.setAttribute("aria-checked", active ? "true" : "false");
  });
}

/* Make the note body grow with its text so the editor pane (not the textarea) scrolls,
   letting the top and bottom edge fades work on long notes. */
function autosizeNoteEditor() {
  const el = $("noteEditor");
  if (!el) return;
  el.style.height = "auto";
  el.style.height = Math.max(260, el.scrollHeight) + "px";
}

/* ---------------------------------------------------------------- Helpers */
function hotkeyDisplayName(hk) {
  if (typeof hk === "object" && hk && hk.custom_vk != null) {
    return "Custom (0x" + Number(hk.custom_vk).toString(16).toUpperCase() + ")";
  }
  switch (hk) {
    case "raw_copilot": return "Copilot key";
    case "right_ctrl_alone": return "Right Ctrl";
    case "left_ctrl_alone": return "Left Ctrl";
    case "ctrl_shift_space": return "Ctrl+Shift+Space";
    case "ctrl_win": return "Ctrl+Win";
    default: return "Copilot key";
  }
}

function notesHotkeyDisplay(nhk) {
  switch (nhk) {
    case "ctrl_alt_n": return "Ctrl+Alt+N";
    case "ctrl_shift_n": return "Ctrl+Shift+N";
    case "alt_shift_n": return "Alt+Shift+N";
    case "disabled": return "Disabled";
    default: return "Ctrl+Alt+N";
  }
}

function formatRelDate(ms) {
  const d = new Date(ms);
  const now = new Date();
  const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const startYesterday = startToday - 86400000;
  if (ms >= startToday) {
    return d.toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
  }
  if (ms >= startYesterday) return "Yesterday";
  return d.toLocaleDateString([], { month: "short", day: "numeric" });
}

function historyDateGroup(ms) {
  const now = new Date();
  const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
  const startYesterday = startToday - 86400000;
  if (ms >= startToday) return "Today";
  if (ms >= startYesterday) return "Yesterday";
  return "Older";
}

function countWords(text) {
  const trimmed = (text || "").trim();
  return trimmed ? trimmed.split(/\s+/).length : 0;
}

function splitNoteContent(content) {
  const raw = content || "";
  const nl = raw.indexOf("\n");
  if (nl === -1) return { title: raw, body: "" };
  return { title: raw.slice(0, nl), body: raw.slice(nl + 1) };
}

function joinNoteContent(title, body) {
  const t = (title || "").replace(/\r?\n/g, " ");
  if (!body) return t;
  return t + "\n" + body;
}

function composeNoteWithDictation(before, spoken, after) {
  const needSpaceBefore = before.length > 0 && !/[\s\n(]$/.test(before);
  const needSpaceAfter = after.length > 0 && !/^[\s\n.,!?;:)]/.test(after);
  const prefix = before + (needSpaceBefore ? " " : "");
  const suffix = (needSpaceAfter ? " " : "") + after;
  const value = prefix + spoken + suffix;
  return { value, caret: (prefix + spoken).length };
}

/* ---------------------------------------------------------------- Navigation */
function switchTab(tab) {
  if (!["notes", "history", "settings"].includes(tab)) return;
  if (activeTab === "settings" && tab !== "settings") {
    stopMicTestUI();
    stopProbeUI();
  }
  activeTab = tab;
  document.querySelectorAll(".nav-item").forEach((b) => {
    b.classList.toggle("active", b.dataset.tab === tab);
  });
  document.querySelectorAll(".panel").forEach((p) => {
    p.classList.toggle("active", p.id === "panel-" + tab);
  });
  $("sidebarNotesBlock").classList.toggle("hidden", tab !== "notes");
  $("sidebarShortcutsBlock").classList.toggle("hidden", tab === "notes");
}
window.__murmurNavigate = switchTab;

/* ---------------------------------------------------------------- Engine Status */
function renderEngineStatus(status) {
  appState.engine = status || appState.engine;
  const dot = $("engineDot");
  const txt = $("engineText");
  const aboutDot = $("aboutModelDot");
  const aboutTxt = $("aboutModelText");

  dot.className = "status-dot";
  aboutDot.className = "status-dot";

  if (appState.engine.error) {
    dot.classList.add("error");
    txt.textContent = "Error";
    aboutDot.classList.add("error");
    aboutTxt.textContent = "Model error";
  } else if (appState.engine.ready) {
    txt.textContent = "Ready";
    aboutTxt.textContent = "Model loaded";
  } else {
    dot.classList.add("loading");
    txt.textContent = "Loading…";
    aboutDot.classList.add("loading");
    aboutTxt.textContent = "Loading…";
  }
}

/* ---------------------------------------------------------------- Notes */
function renderNotesList(notes) {
  const list = $("notesList");
  $("notesCountBadge").textContent = String(appState.notes.length);
  list.innerHTML = "";

  if (!notes.length) {
    const empty = document.createElement("div");
    empty.style.cssText = "padding: 14px 8px; font-size: 12px; color: var(--text-muted); text-align: center;";
    empty.textContent = $("noteSearch").value.trim() ? "No matching notes" : "No notes yet";
    list.appendChild(empty);
  } else {
    notes.forEach((n) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "note-row" + (n.id === activeNoteId ? " selected" : "");
      btn.setAttribute("role", "option");
      btn.setAttribute("aria-selected", n.id === activeNoteId ? "true" : "false");
      const { body } = splitNoteContent(n.content);
      const snippet = (body || n.content || "Empty note").replace(/\s+/g, " ").trim();
      btn.innerHTML =
        '<div class="note-row-top">' +
        '<span class="note-row-title">' + escapeHtml(n.title || "Untitled note") + "</span>" +
        '<span class="note-row-date">' + escapeHtml(formatRelDate(n.updated_at)) + "</span>" +
        "</div>" +
        '<div class="note-row-snippet">' + escapeHtml(snippet) + "</div>";
      btn.addEventListener("click", () => selectNote(n.id));
      list.appendChild(btn);
    });
  }

  const hasAny = appState.notes.length > 0 || activeNoteId !== null;
  $("notesEmptyState").classList.toggle("hidden", hasAny);
  $("notesEditorScroll").classList.toggle("hidden", !hasAny);
  const dock = document.querySelector("#panel-notes .dictate-dock");
  if (dock) dock.classList.toggle("hidden", !hasAny);
  $("copyNoteBtn").disabled = !hasAny;
  $("exportNoteBtn").disabled = !hasAny;
  $("deleteNoteBtn").disabled = !hasAny;
}

function updateNoteHeaderMeta() {
  const title = $("noteTitleInput").value.trim() || "Untitled note";
  const full = joinNoteContent($("noteTitleInput").value, $("noteEditor").value);
  const words = countWords(full);
  $("noteTitleDisplay").textContent = title;
  $("noteMetaDisplay").textContent = "Saved · " + words + (words === 1 ? " word" : " words");
}

function selectNote(id) {
  const note = appState.notes.find((n) => n.id === id);
  if (!note) return;
  activeNoteId = note.id;
  const { title, body } = splitNoteContent(note.content);
  $("noteTitleInput").value = title;
  $("noteEditor").value = body;
  autosizeNoteEditor();
  updateNoteHeaderMeta();
  renderNotesList(appState.notes);
}

async function createBlankNote(focusTitle = true) {
  if (hasTauri) {
    const created = await invoke("save_note", { id: null, content: "" });
    if (created) {
      appState.notes.unshift(created);
      selectNote(created.id);
    }
  } else {
    const created = { id: "note-" + Date.now(), title: "Untitled note", content: "", created_at: Date.now(), updated_at: Date.now() };
    appState.notes.unshift(created);
    selectNote(created.id);
  }
  if (focusTitle) $("noteTitleInput").focus();
}

function scheduleNoteSave() {
  $("noteMetaDisplay").textContent = "Saving…";
  clearTimeout(saveTimer);
  saveTimer = setTimeout(persistCurrentNote, 320);
}

async function persistCurrentNote() {
  clearTimeout(saveTimer);
  const content = joinNoteContent($("noteTitleInput").value, $("noteEditor").value);
  if (!hasTauri) {
    const idx = appState.notes.findIndex((n) => n.id === activeNoteId);
    if (idx >= 0) {
      appState.notes[idx].content = content;
      appState.notes[idx].title = $("noteTitleInput").value.trim() || "Untitled note";
      appState.notes[idx].updated_at = Date.now();
    }
    updateNoteHeaderMeta();
    renderNotesList(appState.notes);
    return;
  }
  try {
    const saved = await invoke("save_note", { id: activeNoteId, content });
    if (saved) {
      activeNoteId = saved.id;
      const idx = appState.notes.findIndex((n) => n.id === saved.id);
      if (idx >= 0) appState.notes[idx] = saved;
      else appState.notes.unshift(saved);
      appState.notes.sort((a, b) => b.updated_at - a.updated_at);
      updateNoteHeaderMeta();
      renderNotesList(appState.notes);
    }
  } catch (e) {
    showToast("Save failed: " + e);
  }
}

function updateNotesDictateUI(phase) {
  const btn = $("notesMicBtn");
  const icon = $("notesMicBtnIcon");
  const label = $("notesMicLabel");
  const timer = $("notesTimer");
  const banner = $("notesLiveBanner");
  const bWave = $("notesBannerWave");
  const bSpin = $("notesBannerSpinner");
  const bTitle = $("notesBannerTitle");
  const bSub = $("notesBannerSub");

  btn.classList.remove("idle", "listening", "processing");
  btn.disabled = false;

  if (phase === "listening") {
    btn.classList.add("listening");
    icon.innerHTML = '<div class="mini-wave"><span style="height:5px"></span><span style="height:12px"></span><span style="height:8px"></span></div>';
    label.textContent = "Stop dictating";
    timer.classList.remove("hidden");
    banner.classList.remove("hidden");
    bWave.classList.remove("hidden");
    bSpin.classList.add("hidden");
    bTitle.textContent = "Listening…";
    bSub.textContent = "Speaking directly at your cursor";
    if (!notesTimerInterval) {
      notesStartedAt = Date.now();
      timer.textContent = "0:00";
      notesTimerInterval = setInterval(() => {
        const sec = Math.floor((Date.now() - notesStartedAt) / 1000);
        const m = Math.floor(sec / 60);
        const s = String(sec % 60).padStart(2, "0");
        timer.textContent = m + ":" + s;
      }, 500);
    }
  } else if (phase === "processing") {
    btn.classList.add("processing");
    btn.disabled = true;
    icon.innerHTML = '<div class="inline-spinner"></div>';
    label.textContent = "Transcribing…";
    timer.classList.add("hidden");
    banner.classList.remove("hidden");
    bWave.classList.add("hidden");
    bSpin.classList.remove("hidden");
    bTitle.textContent = "Transcribing…";
    bSub.textContent = "Polishing punctuation before inserting";
    clearInterval(notesTimerInterval);
    notesTimerInterval = null;
  } else {
    btn.classList.add("idle");
    icon.innerHTML = SVG.mic;
    label.textContent = "Dictate into note";
    timer.classList.add("hidden");
    banner.classList.add("hidden");
    clearInterval(notesTimerInterval);
    notesTimerInterval = null;
  }
}

/* ---------------------------------------------------------------- History */
function renderHistory(items) {
  const q = ($("historySearch").value || "").trim().toLowerCase();
  const filtered = q
    ? items.filter((h) => h.text.toLowerCase().includes(q) || (h.target_app && h.target_app.toLowerCase().includes(q)))
    : items;

  $("historyCountBadge").textContent = String(items.length);
  $("historyMetaDisplay").textContent = items.length + (items.length === 1 ? " item" : " items") + " · Stored locally";
  $("clearHistoryBtn").disabled = items.length === 0;

  const col = $("historyColumn");
  col.innerHTML = "";

  const isEmpty = filtered.length === 0;
  $("historyScroll").classList.toggle("hidden", isEmpty);
  $("historyEmptyState").classList.toggle("hidden", !isEmpty);
  if (isEmpty) return;

  const groups = { Today: [], Yesterday: [], Older: [] };
  filtered.forEach((h) => {
    groups[historyDateGroup(h.timestamp)].push(h);
  });

  ["Today", "Yesterday", "Older"].forEach((gName) => {
    const arr = groups[gName];
    if (!arr.length) return;
    const sec = document.createElement("section");
    sec.className = "settings-section";
    sec.innerHTML = '<div class="date-group-label">' + gName + "</div>";

    arr.forEach((h) => {
      const card = document.createElement("div");
      card.className = "history-card";
      const timeStr = new Date(h.timestamp).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
      const durStr = ((h.duration_ms || 0) / 1000).toFixed(1) + " s";
      const appChip = h.target_app ? '<span class="app-chip">' + escapeHtml(h.target_app) + "</span>" : "";
      const hfChip = h.mode === "hands_free"
        ? '<span class="mode-chip">' + SVG.lock + "<span>Hands-free</span></span>"
        : (h.mode === "notes" ? '<span class="app-chip">Notes</span>' : "");

      card.innerHTML =
        '<div class="history-text">' + escapeHtml(h.text) + "</div>" +
        '<div class="history-footer">' +
        '  <div class="history-meta"><span>' + escapeHtml(timeStr) + " · " + escapeHtml(durStr) + "</span>" + appChip + hfChip + "</div>" +
        '  <div class="history-actions">' +
        '    <button class="btn hist-copy" type="button">' + SVG.copy + "<span>Copy</span></button>" +
        '    <button class="btn hist-reinsert" type="button">' + SVG.reinsert + "<span>Re-insert</span></button>" +
        '    <button class="btn btn-icon btn-danger-ghost hist-del" title="Delete" aria-label="Delete history item" type="button">' + SVG.trash + "</button>" +
        "  </div>" +
        "</div>";

      card.querySelector(".hist-copy").addEventListener("click", async () => {
        if (hasTauri) await invoke("copy_text", { text: h.text });
        else if (navigator.clipboard) await navigator.clipboard.writeText(h.text).catch(() => {});
        showToast("Copied to clipboard");
      });
      card.querySelector(".hist-reinsert").addEventListener("click", async () => {
        if (hasTauri) {
          await invoke("reinsert_history_text", { text: h.text });
          showToast("Re-inserting into previous app…");
        }
      });
      card.querySelector(".hist-del").addEventListener("click", async () => {
        if (hasTauri) {
          const updated = await invoke("delete_history_item", { id: h.id });
          if (updated) appState.history = updated;
        } else {
          appState.history = appState.history.filter((x) => x.id !== h.id);
        }
        renderHistory(appState.history);
      });

      sec.appendChild(card);
    });

    col.appendChild(sec);
  });
}

/* ---------------------------------------------------------------- Mic Meter */
function buildMeterSegments(container, count) {
  container.innerHTML = "";
  for (let i = 0; i < count; i++) {
    const seg = document.createElement("div");
    seg.className = "meter-seg";
    container.appendChild(seg);
  }
}

function updateMeter(container, level) {
  const segs = container.children;
  const total = segs.length;
  const lit = Math.round(Math.max(0, Math.min(1, level)) * total);
  container.setAttribute("aria-valuenow", String(Math.round(level * 100)));
  for (let i = 0; i < total; i++) {
    segs[i].classList.toggle("active", i < lit);
    segs[i].classList.toggle("hot", i < lit && i >= Math.floor(total * 0.78));
  }
}

async function startMicTestUI(deviceName) {
  if (micTestActive) return;
  micTestActive = true;
  $("micTestBtn").textContent = "Stop test";
  if (hasTauri) {
    try {
      await invoke("start_mic_test", { device: deviceName || null });
    } catch (e) {
      micTestActive = false;
      $("micTestBtn").textContent = "Test mic";
      showToast("Mic test failed: " + e);
    }
  }
}

async function stopMicTestUI() {
  if (!micTestActive) return;
  micTestActive = false;
  $("micTestBtn").textContent = "Test mic";
  updateMeter($("settingsMicMeter"), 0);
  updateMeter($("welcomeMicMeter"), 0);
  if (hasTauri) {
    await invoke("stop_mic_test").catch(() => {});
  }
}

/* ---------------------------------------------------------------- Custom Names Chips */
function renderCustomNamesChips() {
  const wrap = $("customNamesChips");
  wrap.innerHTML = "";
  customNamesDraft.forEach((name, idx) => {
    const chip = document.createElement("span");
    chip.className = "chip";
    chip.innerHTML = "<span>" + escapeHtml(name) + '</span><button class="chip-remove" type="button" aria-label="Remove ' + escapeHtml(name) + '">×</button>';
    chip.querySelector("button").addEventListener("click", () => {
      customNamesDraft.splice(idx, 1);
      renderCustomNamesChips();
      markSettingsDirty();
    });
    wrap.appendChild(chip);
  });
}

function addCustomNameFromInput() {
  const input = $("customNameInput");
  const val = input.value.trim();
  if (!val) return;
  if (!customNamesDraft.includes(val)) {
    customNamesDraft.push(val);
    renderCustomNamesChips();
    markSettingsDirty();
  }
  input.value = "";
}

/* ---------------------------------------------------------------- Settings */
function markSettingsDirty() {
  $("settingsSaveMeta").textContent = "Unsaved changes";
}

function setToggleEl(el, on) {
  el.classList.toggle("on", !!on);
  el.setAttribute("aria-checked", on ? "true" : "false");
}

function isToggleOn(el) {
  return el.getAttribute("aria-checked") === "true";
}

function populateMics(mics, selected) {
  [$("micSelect"), $("welcomeMic")].forEach((sel) => {
    sel.innerHTML = "";
    const defOpt = document.createElement("option");
    defOpt.value = "";
    defOpt.textContent = "System Default Microphone";
    sel.appendChild(defOpt);
    (mics || []).forEach((m) => {
      const opt = document.createElement("option");
      opt.value = m;
      opt.textContent = m;
      sel.appendChild(opt);
    });
    sel.value = selected || "";
  });
}

function populateSettingsUI(s) {
  populateMics(appState.mics, s.mic_device);

  if (typeof s.hotkey === "object" && s.hotkey && s.hotkey.custom_vk != null) {
    $("customVkOption").hidden = false;
    $("customVkOption").textContent = "Custom key (0x" + Number(s.hotkey.custom_vk).toString(16).toUpperCase() + ")";
    $("hotkeySelect").value = "custom_vk";
  } else {
    $("hotkeySelect").value = s.hotkey || "raw_copilot";
  }
  $("notesHotkeySelect").value = s.notes_hotkey || "ctrl_alt_n";
  $("insertMethodSelect").value = s.insert_method || "clipboard";
  setToggleEl($("startWithWindowsToggle"), !!s.start_with_windows);
  setToggleEl($("debugKeyLogToggle"), !!s.debug_key_log);

  customNamesDraft = Array.isArray(s.custom_names) ? [...s.custom_names] : [];
  renderCustomNamesChips();

  applyTheme(s.theme || "dark");
  applyAccent(s.accent || "red");
  updateHotkeyLabels(s);

  if (appState.data_dir) $("dataDirText").textContent = appState.data_dir;
  $("settingsSaveMeta").textContent = "All changes saved";
}

function updateHotkeyLabels(s) {
  const hkLabel = hotkeyDisplayName(s.hotkey);
  const notesLabel = notesHotkeyDisplay(s.notes_hotkey);
  $("hotkeySummary").textContent = hkLabel;
  $("shortcutPttKbd").textContent = hkLabel === "Copilot key" ? "Copilot" : hkLabel;
  $("shortcutNotesKbd").textContent = notesLabel;
  $("dockHotkeyKbd").textContent = hkLabel === "Copilot key" ? "Copilot" : hkLabel;
  $("historyEmptyKbd").textContent = "Hold " + hkLabel;
}

function collectSettingsFromUI() {
  const hkVal = $("hotkeySelect").value;
  let hotkey = hkVal;
  if (hkVal === "custom_vk") {
    const vk = (lastProbe && lastProbe.vk) ||
      (typeof appState.settings.hotkey === "object" && appState.settings.hotkey.custom_vk) || 0x86;
    hotkey = { custom_vk: vk };
  }
  const activeThemeBtn = document.querySelector("#themeSegmented .seg-btn.active");
  const theme = activeThemeBtn ? activeThemeBtn.dataset.themeVal : "dark";
  const activeAccentBtn = document.querySelector("#accentSegmented .seg-btn.active");
  const accent = activeAccentBtn ? activeAccentBtn.dataset.accentVal : "red";
  return {
    ...appState.settings,
    mic_device: $("micSelect").value || null,
    hotkey,
    notes_hotkey: $("notesHotkeySelect").value || "ctrl_alt_n",
    custom_names: [...customNamesDraft],
    insert_method: $("insertMethodSelect").value || "clipboard",
    start_with_windows: isToggleOn($("startWithWindowsToggle")),
    debug_key_log: isToggleOn($("debugKeyLogToggle")),
    theme,
    accent,
  };
}

async function saveSettingsNow() {
  const next = collectSettingsFromUI();
  appState.settings = next;
  applyTheme(next.theme);
  applyAccent(next.accent);
  updateHotkeyLabels(next);
  if (hasTauri) {
    try {
      const saved = await invoke("save_settings", { settings: next });
      if (saved) appState.settings = saved;
      $("settingsSaveMeta").textContent = "All changes saved";
      showToast("Settings saved");
    } catch (e) {
      showToast("Failed to save settings: " + e);
    }
  } else {
    $("settingsSaveMeta").textContent = "All changes saved";
    showToast("Settings saved");
  }
}

/* ---------------------------------------------------------------- Key Probe */
async function setProbeActive(on) {
  probeActive = !!on;
  $("probeToggleBtn").textContent = probeActive ? "Stop listening" : "Press your key";
  $("welcomeProbeBtn").textContent = probeActive ? "Listening…" : "Test key";
  if (probeActive) {
    $("probeBox").classList.remove("detected");
    $("probeStatus").innerHTML = "<span>Press your key now…</span>";
    $("welcomeProbeBox").classList.remove("detected");
    $("welcomeProbeStatus").innerHTML = "<span>Press your key now…</span>";
  }
  if (hasTauri) {
    await invoke("set_key_probe", { enabled: probeActive }).catch(() => {});
  }
}

function stopProbeUI() {
  if (probeActive) setProbeActive(false);
}

/* ---------------------------------------------------------------- Welcome 3-Step Modal */
function renderWelcomeStep(step) {
  welcomeStep = step;
  [$("wPill1"), $("wPill2"), $("wPill3")].forEach((p, i) => {
    const n = i + 1;
    p.className = "step-pill" + (n < step ? " done" : n === step ? " current" : "");
  });
  $("wStepLabel").textContent = "Step " + step + " of 3";
  $("welcomeStep1").classList.toggle("hidden", step !== 1);
  $("welcomeStep2").classList.toggle("hidden", step !== 2);
  $("welcomeStep3").classList.toggle("hidden", step !== 3);
  $("welcomeBackBtn").classList.toggle("hidden", step === 1);

  if (step === 1) {
    $("welcomeTitle").textContent = "Welcome to Murmur";
    $("welcomeSub").textContent = "Offline voice typing & notes on your PC. Nothing leaves your device.";
    $("welcomeNextBtn").textContent = "Next: Choose key";
    stopProbeUI();
    startMicTestUI($("welcomeMic").value || null);
  } else if (step === 2) {
    $("welcomeTitle").textContent = "Pick your push-to-talk key";
    $("welcomeSub").textContent = "Hold to speak in any app, release to type. Double-tap for hands-free.";
    $("welcomeNextBtn").textContent = "Next: Try it";
    stopMicTestUI();
  } else {
    $("welcomeTitle").textContent = "Try dictating right now";
    $("welcomeSub").textContent = "Click below, hold your push-to-talk key, say a sentence, and let go.";
    $("welcomeNextBtn").textContent = "Start using Murmur";
    stopMicTestUI();
    stopProbeUI();
    setTimeout(() => $("welcomeTryBox").focus(), 40);
  }
}

function openWelcomeModal(step = 1) {
  $("welcomeModal").classList.add("visible");
  renderWelcomeStep(step);
}

async function finishWelcome(applyChoices) {
  stopMicTestUI();
  stopProbeUI();
  $("welcomeModal").classList.remove("visible");
  const next = {
    ...appState.settings,
    onboarding_done: true,
  };
  if (applyChoices) {
    next.mic_device = $("welcomeMic").value || null;
    next.hotkey = $("welcomeHotkey").value || "raw_copilot";
    next.start_with_windows = isToggleOn($("welcomeStartupToggle"));
  }
  appState.settings = next;
  populateSettingsUI(next);
  if (hasTauri) {
    await invoke("save_settings", { settings: next }).catch(() => {});
  }
}

/* ---------------------------------------------------------------- Wire Events */
function bindUIEvents() {
  document.querySelectorAll(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.dataset.tab));
  });
  $("quickHistoryBtn").addEventListener("click", () => switchTab("history"));
  $("quickSettingsBtn").addEventListener("click", () => switchTab("settings"));

  // Notes actions
  $("newNoteBtn").addEventListener("click", () => createBlankNote(true));
  $("emptyBlankBtn").addEventListener("click", () => createBlankNote(true));
  $("emptyDictateBtn").addEventListener("click", async () => {
    await createBlankNote(false);
    $("noteEditor").focus();
    if (hasTauri) await invoke("start_notes_dictation").catch((e) => showToast(String(e)));
  });

  $("noteTitleInput").addEventListener("input", () => {
    updateNoteHeaderMeta();
    scheduleNoteSave();
  });
  $("noteEditor").addEventListener("input", () => {
    autosizeNoteEditor();
    updateNoteHeaderMeta();
    scheduleNoteSave();
  });

  $("noteSearch").addEventListener("input", async (ev) => {
    const q = ev.target.value;
    if (hasTauri) {
      const hits = await invoke("search_notes", { query: q });
      if (hits) renderNotesList(hits);
    } else {
      const low = q.trim().toLowerCase();
      renderNotesList(low ? appState.notes.filter((n) => (n.title + n.content).toLowerCase().includes(low)) : appState.notes);
    }
  });

  $("copyNoteBtn").addEventListener("click", async () => {
    const full = joinNoteContent($("noteTitleInput").value, $("noteEditor").value);
    if (hasTauri) await invoke("copy_text", { text: full });
    else if (navigator.clipboard) await navigator.clipboard.writeText(full).catch(() => {});
    showToast("Note copied");
  });

  $("exportNoteBtn").addEventListener("click", () => {
    const title = ($("noteTitleInput").value.trim() || "note").replace(/[^a-z0-9\-_ ]/gi, "").trim() || "note";
    const full = "# " + ($("noteTitleInput").value.trim() || "Untitled note") + "\n\n" + $("noteEditor").value;
    const blob = new Blob([full], { type: "text/markdown;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = title + ".md";
    a.click();
    URL.revokeObjectURL(url);
    showToast("Exported " + title + ".md");
  });

  $("deleteNoteBtn").addEventListener("click", async () => {
    if (!activeNoteId) return;
    if (hasTauri) {
      const remaining = await invoke("delete_note", { id: activeNoteId });
      appState.notes = remaining || [];
    } else {
      appState.notes = appState.notes.filter((n) => n.id !== activeNoteId);
    }
    if (appState.notes.length) {
      selectNote(appState.notes[0].id);
    } else {
      activeNoteId = null;
      $("noteTitleInput").value = "";
      $("noteEditor").value = "";
      $("noteTitleDisplay").textContent = "Notes";
      $("noteMetaDisplay").textContent = "0 notes";
      renderNotesList([]);
    }
    showToast("Note deleted");
  });

  $("notesMicBtn").addEventListener("click", async () => {
    if (!activeNoteId && appState.notes.length === 0) {
      await createBlankNote(false);
    }
    if (notesRecording) {
      if (hasTauri) await invoke("stop_notes_dictation").catch(() => {});
    } else {
      if (hasTauri) {
        try {
          await invoke("start_notes_dictation");
        } catch (e) {
          showToast(String(e));
        }
      }
    }
  });

  // History actions
  $("historySearch").addEventListener("input", () => renderHistory(appState.history));
  $("clearHistoryBtn").addEventListener("click", async () => {
    if (hasTauri) await invoke("clear_history").catch(() => {});
    appState.history = [];
    renderHistory([]);
    showToast("History cleared");
  });

  // Settings actions
  $("saveSettingsBtn").addEventListener("click", saveSettingsNow);
  $("refreshMicsBtn").addEventListener("click", async () => {
    if (hasTauri) {
      const mics = await invoke("list_mics");
      if (mics) {
        appState.mics = mics;
        populateMics(mics, $("micSelect").value);
        showToast("Microphones refreshed");
      }
    }
  });
  $("micTestBtn").addEventListener("click", () => {
    if (micTestActive) stopMicTestUI();
    else startMicTestUI($("micSelect").value || null);
  });
  $("micSelect").addEventListener("change", () => {
    markSettingsDirty();
    if (micTestActive) {
      stopMicTestUI().then(() => startMicTestUI($("micSelect").value || null));
    }
  });
  $("hotkeySelect").addEventListener("change", markSettingsDirty);
  $("notesHotkeySelect").addEventListener("change", markSettingsDirty);
  $("insertMethodSelect").addEventListener("change", markSettingsDirty);

  $("startWithWindowsToggle").addEventListener("click", () => {
    setToggleEl($("startWithWindowsToggle"), !isToggleOn($("startWithWindowsToggle")));
    markSettingsDirty();
  });
  $("debugKeyLogToggle").addEventListener("click", () => {
    setToggleEl($("debugKeyLogToggle"), !isToggleOn($("debugKeyLogToggle")));
    markSettingsDirty();
  });
  $("welcomeStartupToggle").addEventListener("click", () => {
    setToggleEl($("welcomeStartupToggle"), !isToggleOn($("welcomeStartupToggle")));
  });

  document.querySelectorAll("#accentSegmented .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      applyAccent(btn.dataset.accentVal);
      markSettingsDirty();
    });
  });

  document.querySelectorAll("#themeSegmented .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      applyTheme(btn.dataset.themeVal);
      markSettingsDirty();
    });
  });

  $("addCustomNameBtn").addEventListener("click", addCustomNameFromInput);
  $("customNameInput").addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") {
      ev.preventDefault();
      addCustomNameFromInput();
    }
  });

  $("probeToggleBtn").addEventListener("click", () => setProbeActive(!probeActive));
  $("probeUseBtn").addEventListener("click", () => {
    if (!lastProbe) return;
    if (lastProbe.vk === 0x86) {
      $("hotkeySelect").value = "raw_copilot";
    } else if (lastProbe.vk === 0xA3) {
      $("hotkeySelect").value = "right_ctrl_alone";
    } else if (lastProbe.vk === 0xA2) {
      $("hotkeySelect").value = "left_ctrl_alone";
    } else {
      $("customVkOption").hidden = false;
      $("customVkOption").textContent = "Custom key (" + lastProbe.name + " · 0x" + lastProbe.vk.toString(16).toUpperCase() + ")";
      $("hotkeySelect").value = "custom_vk";
    }
    setProbeActive(false);
    markSettingsDirty();
    showToast("Key selected — click Save changes");
  });

  $("testOverlayBtn").addEventListener("click", () => {
    if (hasTauri) invoke("test_overlay").catch(() => {});
  });

  $("openLogFolderBtn").addEventListener("click", () => {
    if (hasTauri) invoke("open_folder", { kind: "logs" }).catch((e) => showToast(String(e)));
  });
  $("openDataFolderBtn").addEventListener("click", () => {
    if (hasTauri) invoke("open_folder", { kind: "data" }).catch((e) => showToast(String(e)));
  });

  // Welcome modal actions
  $("welcomeSkipBtn").addEventListener("click", () => finishWelcome(false));
  $("welcomeBackBtn").addEventListener("click", () => {
    if (welcomeStep > 1) renderWelcomeStep(welcomeStep - 1);
  });
  $("welcomeNextBtn").addEventListener("click", () => {
    if (welcomeStep < 3) renderWelcomeStep(welcomeStep + 1);
    else finishWelcome(true);
  });
  $("welcomeProbeBtn").addEventListener("click", () => setProbeActive(!probeActive));
  $("welcomeMic").addEventListener("change", () => {
    if (welcomeStep === 1 && micTestActive) {
      stopMicTestUI().then(() => startMicTestUI($("welcomeMic").value || null));
    }
  });

  // Global keyboard shortcuts inside main window
  window.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && $("welcomeModal").classList.contains("visible")) {
      finishWelcome(false);
    } else if ((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "n" && activeTab === "notes" && !$("welcomeModal").classList.contains("visible")) {
      ev.preventDefault();
      createBlankNote(true);
    }
  });
}

/* ---------------------------------------------------------------- Tauri Events */
async function setupTauriListeners() {
  if (!hasTauri) return;
  try {
    await listen("engine-status", (ev) => renderEngineStatus(ev.payload));
    await listen("navigate-tab", (ev) => switchTab(ev.payload));
    await listen("history-updated", (ev) => {
      appState.history = ev.payload || [];
      renderHistory(appState.history);
    });
    await listen("mic-level", (ev) => {
      const lvl = Number(ev.payload) || 0;
      updateMeter($("settingsMicMeter"), lvl);
      updateMeter($("welcomeMicMeter"), lvl);
      if ($("welcomeModal").classList.contains("visible") && welcomeStep === 1) {
        $("welcomeMicStatus").textContent = lvl > 0.08 ? "Receiving audio" : "Say a word…";
        $("welcomeMicStatus").style.color = lvl > 0.08 ? "var(--text-primary)" : "var(--text-secondary)";
      }
    });

    await listen("hotkey-probe", (ev) => {
      const p = ev.payload;
      lastProbe = p;
      const mods = [p.ctrl && "Ctrl", p.shift && "Shift", p.alt && "Alt", p.win && "Win"].filter(Boolean);
      const keyName = p.vk === 0x86 ? "Copilot Key" : p.name;
      const combo = [...mods, p.name].join(" + ");
      const html = '<span style="color:var(--text-primary);display:grid;place-items:center;">' + SVG.check + "</span>" +
        "<span>Detected <strong>" + escapeHtml(keyName) + '</strong> <span class="kbd">' + escapeHtml(combo) + "</span></span>";

      $("probeBox").classList.add("detected");
      $("probeStatus").innerHTML = html;
      $("probeToggleBtn").textContent = "Test again";
      $("probeUseBtn").classList.remove("hidden");

      $("welcomeProbeBox").classList.add("detected");
      $("welcomeProbeStatus").innerHTML = html;
      $("welcomeProbeBtn").textContent = "Test again";

      if (p.vk === 0x86) $("welcomeHotkey").value = "raw_copilot";
      else if (p.vk === 0xA3) $("welcomeHotkey").value = "right_ctrl_alone";
      else if (p.vk === 0xA2) $("welcomeHotkey").value = "left_ctrl_alone";
    });

    await listen("notes-live", (ev) => {
      const d = ev.payload;
      const editor = $("noteEditor");
      notesRecording = !!d.active && d.phase !== "processing";
      notesProcessing = !!d.active && d.phase === "processing";

      if (d.error) {
        noteDictActive = false;
        updateNotesDictateUI("idle");
        showToast(d.error, true);
        return;
      }

      if (d.active) {
        switchTab("notes");
        updateNotesDictateUI(d.phase === "processing" ? "processing" : "listening");

        if (!noteDictActive) {
          noteDictActive = true;
          if (!activeNoteId && appState.notes.length === 0) {
            createBlankNote(false);
          }
          const start = editor.selectionStart ?? editor.value.length;
          const end = editor.selectionEnd ?? editor.value.length;
          noteDictBefore = editor.value.slice(0, start);
          noteDictAfter = editor.value.slice(end);
        }

        const bars = $("notesBannerWave").children;
        for (let i = 0; i < bars.length; i++) {
          const v = (d.bars && d.bars[i]) || 0.12;
          bars[i].style.height = Math.max(4, Math.round(4 + v * 16)) + "px";
        }

        const live = (d.live_text || "").trim();
        if (live) {
          const next = composeNoteWithDictation(noteDictBefore, live, noteDictAfter);
          editor.value = next.value;
          editor.selectionStart = editor.selectionEnd = next.caret;
          autosizeNoteEditor();
          updateNoteHeaderMeta();
        }
      } else {
        updateNotesDictateUI("idle");
        if (noteDictActive) {
          const finalText = (d.final_text || "").trim();
          if (finalText) {
            const next = composeNoteWithDictation(noteDictBefore, finalText, noteDictAfter);
            editor.value = next.value;
            editor.selectionStart = editor.selectionEnd = next.caret;
            autosizeNoteEditor();
          } else if (d.final_text === null) {
            editor.value = noteDictBefore + noteDictAfter;
            editor.selectionStart = editor.selectionEnd = noteDictBefore.length;
          }
          autosizeNoteEditor();
          noteDictActive = false;
          updateNoteHeaderMeta();
          persistCurrentNote();
        }
      }
    });
  } catch (e) {
    console.error("event listen setup failed:", e);
  }
}

/* ---------------------------------------------------------------- Demo Mode (for headless verification) */
function loadDemoData() {
  const params = new URLSearchParams(location.search);
  const now = Date.now();
  appState = {
    settings: {
      mic_device: "Default — Microphone Array (Realtek Audio)",
      hotkey: "raw_copilot",
      notes_hotkey: "ctrl_alt_n",
      start_with_windows: true,
      custom_names: ["Alex Morgan", "Murmur", "TinyASR", "WebView2", "Tauri"],
      theme: params.get("theme") || "dark",
      accent: params.get("accent") || "red",
      onboarding_done: params.get("tab") !== "welcome",
      insert_method: "clipboard",
      solo_hold_ms: 250,
      debug_key_log: false,
    },
    notes: params.get("state") === "empty" ? [] : [
      {
        id: "n1",
        title: "Weekend project ideas",
        content: "Weekend project ideas\nBuild a small offline app for collecting ideas and keeping track of reading lists.\n\n1. Sketch a simple layout for notes.\n2. Add search and export options.\n3. Try the app with a few examples and simplify anything confusing.",
        created_at: now - 3600000,
        updated_at: now - 600000,
      },
      {
        id: "n2",
        title: "Murmur release checklist",
        content: "Murmur release checklist\nVerify monochrome theme, live mic meter in Settings, and Copilot key suppression on Windows 11.",
        created_at: now - 90000000,
        updated_at: now - 90000000,
      },
      {
        id: "n3",
        title: "TinyASR custom names test",
        content: "TinyASR custom names test\nAlex Morgan, Murmur, TinyASR, WebView2, Tauri.",
        created_at: now - 200000000,
        updated_at: now - 200000000,
      },
    ],
    history: params.get("state") === "empty" ? [] : [
      { id: "h1", text: "Let's ship the new Murmur build tonight and try the floating dictation pill.", timestamp: now - 300000, duration_ms: 4200, mode: "dictation", target_app: "VS Code" },
      { id: "h2", text: "Hey, are we still meeting for lunch on Tuesday?", timestamp: now - 1800000, duration_ms: 2800, mode: "hands_free", target_app: "WhatsApp" },
      { id: "h3", text: "cargo test --workspace && git tag v0.3.0", timestamp: now - 95000000, duration_ms: 1900, mode: "dictation", target_app: "Terminal" },
    ],
    mics: ["Default — Microphone Array (Realtek Audio)", "Headset Microphone (WH-1000XM4)"],
    engine: { ready: true, loading: false, error: null },
    data_dir: "%APPDATA%\\com.fidalshad.murmur",
    log_path: "%APPDATA%\\Murmur\\logs\\keys.log",
  };
}

/* ---------------------------------------------------------------- Init */
async function init() {
  buildMeterSegments($("settingsMicMeter"), 24);
  buildMeterSegments($("welcomeMicMeter"), 20);
  bindUIEvents();

  const params = new URLSearchParams(location.search);
  if (hasTauri) {
    try {
      const snap = await invoke("get_app_state");
      if (snap) appState = snap;
    } catch (e) {
      console.error("get_app_state failed:", e);
    }
    await setupTauriListeners();
  } else {
    loadDemoData();
  }

  renderEngineStatus(appState.engine);
  populateSettingsUI(appState.settings);
  renderHistory(appState.history);

  if (appState.notes.length > 0) {
    selectNote(appState.notes[0].id);
  } else {
    renderNotesList([]);
  }

  const reqTab = params.get("tab");
  if (reqTab === "welcome") {
    openWelcomeModal(Number(params.get("step") || "1"));
    if (Number(params.get("step") || "1") === 1) {
      updateMeter($("welcomeMicMeter"), 0.62);
      $("welcomeMicStatus").textContent = "Receiving audio";
      $("welcomeMicStatus").style.color = "var(--text-primary)";
    }
  } else if (reqTab && ["notes", "history", "settings"].includes(reqTab)) {
    switchTab(reqTab);
    if (reqTab === "settings") {
      updateMeter($("settingsMicMeter"), 0.58);
    }
    if (reqTab === "notes" && params.get("state") === "listening") {
      updateNotesDictateUI("listening");
    } else if (reqTab === "notes" && params.get("state") === "processing") {
      updateNotesDictateUI("processing");
    }
  } else if (!appState.settings.onboarding_done) {
    openWelcomeModal(1);
  }
}

window.addEventListener("DOMContentLoaded", init);
