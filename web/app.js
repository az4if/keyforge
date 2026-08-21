// Keyforge frontend. No build step: this is loaded directly as an ES
// module by index.html and talks to the wasm module in ./pkg/, which
// wasm-pack generates from the Rust core (see README.md).

const HISTORY_KEY = "keyforge:history:v1";
const HISTORY_LIMIT = 50;

const TYPE_LABELS = {
  password: "Password",
  passphrase: "Passphrase",
  username: "Username",
};

const TYPE_LABELS_SHORT = {
  password: "PW",
  passphrase: "PP",
  username: "UN",
};

// ---- DOM references --------------------------------------------------

const tabs = Array.from(document.querySelectorAll(".tab"));
const panels = {
  password: document.getElementById("panel-password"),
  passphrase: document.getElementById("panel-passphrase"),
  username: document.getElementById("panel-username"),
};

const output = document.getElementById("output");
const copyBtn = document.getElementById("copy-btn");
const generateBtn = document.getElementById("generate-btn");
const errorBox = document.getElementById("error");
const meterLabel = document.getElementById("meter-label");
const pins = Array.from(document.querySelectorAll(".pin"));
const tumblerMeter = document.getElementById("tumbler-meter");
const toast = document.getElementById("toast");
const historyList = document.getElementById("history-list");
const clearHistoryBtn = document.getElementById("clear-history");

const pwLength = document.getElementById("pw-length");
const pwLengthValue = document.getElementById("pw-length-value");
const pwLengthHint = document.getElementById("pw-length-hint");
const pwUpper = document.getElementById("pw-upper");
const pwLower = document.getElementById("pw-lower");
const pwDigits = document.getElementById("pw-digits");
const pwSpecial = document.getElementById("pw-special");
const pwMinNumbers = document.getElementById("pw-min-numbers");
const pwMinSpecial = document.getElementById("pw-min-special");
const pwAvoidAmbiguous = document.getElementById("pw-avoid-ambiguous");

const ppWords = document.getElementById("pp-words");
const ppWordsValue = document.getElementById("pp-words-value");
const ppWordsHint = document.getElementById("pp-words-hint");
const ppSeparator = document.getElementById("pp-separator");
const ppCapitalize = document.getElementById("pp-capitalize");
const ppIncludeNumber = document.getElementById("pp-include-number");

const unStyle = document.getElementById("un-style");
const unCapitalize = document.getElementById("un-capitalize");
const unIncludeNumber = document.getElementById("un-include-number");
const unBaseEmail = document.getElementById("un-base-email");
const unDomain = document.getElementById("un-domain");
const unAliasService = document.getElementById("un-alias-service");
const unSite = document.getElementById("un-site");
const unGroups = Array.from(document.querySelectorAll("[data-un-group]"));

const PLACEHOLDER_TEXT = "tap forge to begin";

let currentTab = "password";
let currentValue = null; // { value, entropyBits, strength }

// ---- wasm module -------------------------------------------------------

let wasm = null;
let wasmError = null;

const FORGE_BTN_LABEL = generateBtn.innerHTML;

function setForgeBtnLoading(isLoading) {
  if (isLoading) {
    generateBtn.disabled = true;
    generateBtn.setAttribute("aria-busy", "true");
    generateBtn.textContent = "Loading engine…";
  } else {
    generateBtn.disabled = false;
    generateBtn.removeAttribute("aria-busy");
    generateBtn.innerHTML = FORGE_BTN_LABEL;
  }
}

async function loadWasm() {
  setForgeBtnLoading(true);
  try {
    const mod = await import("./pkg/keyforge.js");
    await mod.default();
    wasm = mod;
    setForgeBtnLoading(false);
    // No auto-generate: the plate stays empty until the person hits
    // "Forge new" themselves.
  } catch (err) {
    wasmError = err;
    showError(
      "Couldn't load the wasm module. Build it first with " +
        "`wasm-pack build --release --target web --out-dir web/pkg`, " +
        "or push to GitHub for the included Actions workflow to build it."
    );
    generateBtn.disabled = true;
    generateBtn.removeAttribute("aria-busy");
    generateBtn.innerHTML = FORGE_BTN_LABEL;
    console.error(err);
  }
}

// ---- option readers ----------------------------------------------------

function readPasswordOptions() {
  return {
    length: Number(pwLength.value),
    useUpper: pwUpper.checked,
    useLower: pwLower.checked,
    useDigits: pwDigits.checked,
    useSpecial: pwSpecial.checked,
    minNumbers: Number(pwMinNumbers.value) || 0,
    minSpecial: Number(pwMinSpecial.value) || 0,
    avoidAmbiguous: pwAvoidAmbiguous.checked,
  };
}

function readPassphraseOptions() {
  return {
    numWords: Number(ppWords.value),
    separator: ppSeparator.value,
    capitalize: ppCapitalize.checked,
    includeNumber: ppIncludeNumber.checked,
  };
}

function readUsernameOptions() {
  return {
    style: unStyle.value,
    capitalize: unCapitalize.checked,
    includeNumber: unIncludeNumber.checked,
    baseEmail: unBaseEmail.value,
    domain: unDomain.value,
    site: unSite.value,
    aliasService: unAliasService.value,
  };
}

// ---- generation ----------------------------------------------------------

function generate() {
  if (!wasm) return;
  hideError();

  try {
    let result;
    if (currentTab === "password") {
      result = wasm.genPassword(readPasswordOptions());
    } else if (currentTab === "passphrase") {
      result = wasm.genPassphrase(readPassphraseOptions());
    } else {
      result = wasm.genUsername(readUsernameOptions());
    }
    currentValue = result;
    renderValue(result);
    pushHistory(currentTab, result);
  } catch (err) {
    // Errors from the Rust side arrive as plain strings.
    showError(typeof err === "string" ? err : "Something went wrong generating that.");
  }
}

const STRENGTH_CLASSES = ["is-weak", "is-fair", "is-strong"];

function strengthClass(strength) {
  if (strength === "weak") return "is-weak";
  if (strength === "fair") return "is-fair";
  return "is-strong"; // "strong" and "very strong"
}

function renderValue(result) {
  output.textContent = result.value;
  output.classList.remove("is-placeholder");
  copyBtn.disabled = false;
  updateMeter(result.entropyBits, result.strength);
}

function resetPlate() {
  currentValue = null;
  output.textContent = PLACEHOLDER_TEXT;
  output.classList.add("is-placeholder");
  copyBtn.disabled = true;
  resetMeter();
}

function resetMeter() {
  pins.forEach((pin) => {
    pin.classList.remove("is-lit", "is-weak", "is-strong");
  });
  tumblerMeter.setAttribute("aria-label", "Entropy strength meter");
  meterLabel.classList.remove(...STRENGTH_CLASSES);
  meterLabel.textContent = "Forge one to see its strength";
}

function updateMeter(bits, strength) {
  // Guard against non-finite values ever reaching the display — no more
  // "NaN bits of entropy".
  const safeBits = Number.isFinite(bits) ? bits : 0;
  const lit = Math.max(safeBits > 0 ? 1 : 0, Math.min(10, Math.round(safeBits / 10)));
  const cls = strengthClass(strength);
  pins.forEach((pin, i) => {
    pin.classList.toggle("is-lit", i < lit);
    pin.classList.toggle("is-weak", i < lit && cls === "is-weak");
    pin.classList.toggle("is-strong", i < lit && cls === "is-strong");
  });
  tumblerMeter.setAttribute("aria-label", `Entropy strength: ${strength}, about ${Math.round(safeBits)} bits`);
  meterLabel.classList.remove(...STRENGTH_CLASSES);
  meterLabel.classList.add(cls);
  meterLabel.textContent = `${Math.round(safeBits)} bits of entropy — ${strength}`;
}

function showError(message) {
  errorBox.textContent = message;
  errorBox.hidden = false;
}

function hideError() {
  errorBox.hidden = true;
  errorBox.textContent = "";
}

// ---- tabs ----------------------------------------------------------------

function selectTab(name) {
  currentTab = name;
  tabs.forEach((tab) => {
    const selected = tab.dataset.tab === name;
    tab.setAttribute("aria-selected", String(selected));
    tab.tabIndex = selected ? 0 : -1;
  });
  Object.entries(panels).forEach(([key, panel]) => {
    panel.hidden = key !== name;
  });
  hideError();
  resetPlate();
}

tabs.forEach((tab) => {
  tab.addEventListener("click", () => selectTab(tab.dataset.tab));
});

// Arrow-key navigation between tabs, per standard tablist behavior.
document.querySelector(".tabs").addEventListener("keydown", (event) => {
  if (!["ArrowLeft", "ArrowRight"].includes(event.key)) return;
  const currentIndex = tabs.findIndex((t) => t.dataset.tab === currentTab);
  const nextIndex =
    event.key === "ArrowRight"
      ? (currentIndex + 1) % tabs.length
      : (currentIndex - 1 + tabs.length) % tabs.length;
  tabs[nextIndex].focus();
  selectTab(tabs[nextIndex].dataset.tab);
});

// ---- live hints & value outputs -------------------------------------------

// Drives the brass "fill" on range inputs — native range styling has no
// concept of a filled track, so we paint one via a CSS custom property.
function updateRangeFill(input) {
  const min = Number(input.min) || 0;
  const max = Number(input.max) || 100;
  const pct = ((Number(input.value) - min) / (max - min)) * 100;
  input.style.setProperty("--range-progress", `${pct}%`);
}

function updatePasswordHint() {
  const len = Number(pwLength.value);
  pwLengthValue.textContent = String(len);
  pwLengthHint.textContent =
    len < 14
      ? "Use 14 characters or more to generate a strong password."
      : `${len} characters is a solid length.`;
  updateRangeFill(pwLength);
}

function updatePassphraseHint() {
  const words = Number(ppWords.value);
  ppWordsValue.textContent = String(words);
  ppWordsHint.textContent =
    words < 6
      ? "Use 6 words or more to generate a strong passphrase."
      : `${words} words is a solid length.`;
  updateRangeFill(ppWords);
}

pwLength.addEventListener("input", updatePasswordHint);
ppWords.addEventListener("input", updatePassphraseHint);

// Keep typed values inside the field's declared min/max — the number
// spinner enforces this, but typing (or pasting) doesn't.
function clampNumberInput(input) {
  if (input.value === "") return;
  const min = Number(input.min);
  const max = Number(input.max);
  const val = Number(input.value);
  if (Number.isNaN(val)) return;
  input.value = String(Math.min(max, Math.max(min, val)));
}

[pwMinNumbers, pwMinSpecial].forEach((input) => {
  input.addEventListener("change", () => clampNumberInput(input));
});

// Username: which fields matter depends on the selected style (an email
// field for plus-addressed, a domain for catch-all, a service picker for
// forwarded aliases, capitalize only for the two word-based styles).
function updateUsernameFieldVisibility() {
  const style = unStyle.value;
  unGroups.forEach((el) => {
    const styles = el.dataset.unGroup.split(" ");
    el.hidden = !styles.includes(style);
  });
}

unStyle.addEventListener("change", () => {
  updateUsernameFieldVisibility();
  hideError();
  resetPlate();
});

generateBtn.addEventListener("click", generate);

// Enter anywhere in an options panel forges a new value, so keyboard users
// don't have to tab all the way down to the button every time.
Object.values(panels).forEach((panel) => {
  panel.addEventListener("keydown", (event) => {
    if (event.key !== "Enter") return;
    if (event.target.tagName === "TEXTAREA") return;
    event.preventDefault();
    generate();
  });
});

// ---- copy to clipboard -----------------------------------------------------

async function copyText(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    // Fallback for browsers/contexts without Clipboard API access.
    const textarea = document.createElement("textarea");
    textarea.value = text;
    textarea.style.position = "fixed";
    textarea.style.opacity = "0";
    document.body.appendChild(textarea);
    textarea.select();
    const ok = document.execCommand("copy");
    document.body.removeChild(textarea);
    return ok;
  }
}

let toastTimer = null;
function showToast(message) {
  toast.textContent = message;
  toast.classList.add("is-visible");
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => toast.classList.remove("is-visible"), 1800);
}

const CHECK_ICON_SVG =
  '<svg viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg"><path d="M4.5 10.5l3.5 3.5 7.5-8" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>';

// Briefly swaps a copy button's icon to a checkmark so the confirmation
// isn't color-only (helps anyone who can't easily tell brass from teal).
function flashCopied(button) {
  const original = button.innerHTML;
  button.innerHTML = CHECK_ICON_SVG;
  button.classList.add("is-copied");
  setTimeout(() => {
    button.innerHTML = original;
    button.classList.remove("is-copied");
  }, 1200);
}

copyBtn.addEventListener("click", async () => {
  if (!currentValue) return;
  const ok = await copyText(currentValue.value);
  if (ok) {
    flashCopied(copyBtn);
    showToast("Copied to clipboard");
  } else {
    showToast("Couldn't copy — select and copy manually");
  }
});

// ---- history ----------------------------------------------------------------

function loadHistory() {
  try {
    const raw = localStorage.getItem(HISTORY_KEY);
    return raw ? JSON.parse(raw) : [];
  } catch {
    return [];
  }
}

function saveHistory(entries) {
  try {
    localStorage.setItem(HISTORY_KEY, JSON.stringify(entries));
  } catch {
    // Storage may be unavailable (private browsing, quota, etc). History
    // is a convenience feature, so fail silently rather than block
    // generation.
  }
}

function pushHistory(type, result) {
  const entries = loadHistory();
  entries.unshift({
    id: `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
    type,
    value: result.value,
    bits: result.entropyBits,
    createdAt: Date.now(),
  });
  saveHistory(entries.slice(0, HISTORY_LIMIT));
  renderHistory();
}

function deleteHistoryEntry(id) {
  const entries = loadHistory().filter((e) => e.id !== id);
  saveHistory(entries);
  renderHistory();
}

function formatTime(ts) {
  const d = new Date(ts);
  return d.toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
}

function renderHistory() {
  const entries = loadHistory();
  historyList.innerHTML = "";

  if (entries.length === 0) {
    const li = document.createElement("li");
    li.className = "history-empty";
    li.textContent =
      "Nothing forged yet — your generated values will collect here, stored only on this device.";
    historyList.appendChild(li);
    return;
  }

  for (const entry of entries) {
    const li = document.createElement("li");
    li.className = "history-item";

    const badge = document.createElement("span");
    badge.className = "history-badge";
    badge.textContent = TYPE_LABELS[entry.type] || entry.type;
    badge.dataset.short = TYPE_LABELS_SHORT[entry.type] || (entry.type || "").slice(0, 2).toUpperCase();

    const value = document.createElement("span");
    value.className = "history-value";
    value.textContent = entry.value;
    value.title = entry.value;

    const time = document.createElement("span");
    time.className = "history-time";
    time.textContent = formatTime(entry.createdAt);

    const actions = document.createElement("span");
    actions.className = "history-actions";

    const copyEntryBtn = document.createElement("button");
    copyEntryBtn.type = "button";
    copyEntryBtn.title = "Copy";
    copyEntryBtn.innerHTML =
      '<svg viewBox="0 0 20 20" fill="none"><rect x="7.25" y="7.25" width="9.5" height="9.5" rx="1.5" stroke="currentColor" stroke-width="1.4"/><path d="M4.75 12.75H4A1.25 1.25 0 0 1 2.75 11.5V4A1.25 1.25 0 0 1 4 2.75h7.5A1.25 1.25 0 0 1 12.75 4v.75" stroke="currentColor" stroke-width="1.4"/></svg>';
    copyEntryBtn.addEventListener("click", async () => {
      const ok = await copyText(entry.value);
      if (ok) flashCopied(copyEntryBtn);
      showToast(ok ? "Copied to clipboard" : "Couldn't copy — select and copy manually");
    });

    const deleteBtn = document.createElement("button");
    deleteBtn.type = "button";
    deleteBtn.className = "delete";
    deleteBtn.title = "Delete";
    deleteBtn.innerHTML =
      '<svg viewBox="0 0 20 20" fill="none"><path d="M4.5 6h11M8.25 6V4.75a1 1 0 0 1 1-1h1.5a1 1 0 0 1 1 1V6M6 6l.6 8.4a1 1 0 0 0 1 .93h4.8a1 1 0 0 0 1-.93L14 6" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round"/></svg>';
    deleteBtn.addEventListener("click", () => deleteHistoryEntry(entry.id));

    actions.appendChild(copyEntryBtn);
    actions.appendChild(deleteBtn);

    li.appendChild(badge);
    li.appendChild(value);
    li.appendChild(time);
    li.appendChild(actions);
    historyList.appendChild(li);
  }
}

clearHistoryBtn.addEventListener("click", () => {
  saveHistory([]);
  renderHistory();
});

// ---- init ----------------------------------------------------------------

updatePasswordHint();
updatePassphraseHint();
updateUsernameFieldVisibility();
resetPlate();
renderHistory();
loadWasm();

// ---- pwa: service worker registration -------------------------------------
// Registered after load so it never competes with the wasm module for the
// initial paint. Fails silently (e.g. served over plain http, or the
// browser doesn't support it) since the app works fully without it.
if ("serviceWorker" in navigator) {
  window.addEventListener("load", () => {
    navigator.serviceWorker.register("sw.js").catch((err) => {
      console.error("Service worker registration failed:", err);
    });
  });
}
