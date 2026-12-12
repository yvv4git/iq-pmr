const els = {
  intro: document.getElementById("intro"),
  game: document.getElementById("game"),
  result: document.getElementById("result"),
  matrix: document.getElementById("matrix"),
  options: document.getElementById("options"),
  progress: document.getElementById("progress"),
  progressTrack: document.getElementById("progress-track"),
  progressFill: document.getElementById("progress-fill"),
  hint: document.getElementById("score-hint"),
  error: document.getElementById("error"),
  correct: document.getElementById("r-correct"),
  percentile: document.getElementById("r-percentile"),
  iq: document.getElementById("r-iq"),
  start: document.getElementById("start"),
  restart: document.getElementById("restart"),
};

const SUPPORTED = ["ru", "en"];
const DEFAULT_LOCALE = "ru";

let locale = initialLocale();
let messages = {};
let session = null;
let currentView = null;

function initialLocale() {
  const fromQuery = new URLSearchParams(location.search).get("lang");
  if (SUPPORTED.includes(fromQuery)) {
    return fromQuery;
  }

  const match = document.cookie.match(/(?:^|;\s*)pmr_lang=([^;]+)/);
  if (match && SUPPORTED.includes(match[1])) {
    return match[1];
  }

  const preferred = (navigator.language || DEFAULT_LOCALE).slice(0, 2).toLowerCase();
  return SUPPORTED.includes(preferred) ? preferred : DEFAULT_LOCALE;
}

function t(key, params) {
  let text = messages[key] ?? key;
  if (params) {
    for (const [name, value] of Object.entries(params)) {
      text = text.split(`{${name}}`).join(String(value));
    }
  }
  return text;
}

function api(path) {
  return `${path}${path.includes("?") ? "&" : "?"}lang=${locale}`;
}

async function request(url, options) {
  const response = await fetch(url, options);
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(payload.error || `HTTP ${response.status}`);
  }
  return payload;
}

function applyStatic() {
  document.documentElement.lang = locale;
  document.title = t("app.title");

  document.querySelectorAll("[data-i18n]").forEach((element) => {
    element.textContent = t(element.dataset.i18n);
  });

  document.querySelectorAll("[data-i18n-aria]").forEach((element) => {
    element.setAttribute("aria-label", t(element.dataset.i18nAria));
  });

  document.querySelectorAll("[data-lang]").forEach((button) => {
    button.classList.toggle("active", button.dataset.lang === locale);
  });
}

async function loadMessages() {
  messages = await request(`/api/i18n/${locale}`);
  applyStatic();
}

async function switchLocale(next) {
  if (!SUPPORTED.includes(next) || next === locale) {
    return;
  }

  locale = next;
  document.cookie = `pmr_lang=${locale}; path=/; max-age=31536000; samesite=lax`;

  const url = new URL(location.href);
  url.searchParams.set("lang", locale);
  history.replaceState(null, "", url);

  await loadMessages();

  if (currentView) {
    renderSession(currentView);
  } else {
    show(els.intro);
  }
}

function show(section) {
  for (const part of [els.intro, els.game, els.result]) {
    part.classList.toggle("hidden", part !== section);
  }
}

function showError(error) {
  els.error.textContent = error.message;
  els.error.classList.remove("hidden");
}

function clearError() {
  els.error.textContent = "";
  els.error.classList.add("hidden");
}

function renderItem(item) {
  els.matrix.innerHTML = "";
  item.matrix.forEach((svg, index) => {
    const cell = document.createElement("div");
    cell.className = "cell" + (index === item.missing ? " missing" : "");
    if (svg) {
      cell.innerHTML = svg;
    }
    els.matrix.appendChild(cell);
  });

  els.options.innerHTML = "";
  els.options.dataset.count = String(item.options.length);
  item.options.forEach((svg, index) => {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "option";
    button.innerHTML = svg;
    button.addEventListener("click", () => submit(item.number, index));
    els.options.appendChild(button);
  });
}

function renderSession(view) {
  currentView = view;
  session = { id: view.session_id, total: view.total };

  const completed = view.answered;
  const total = view.total;
  const percent = total === 0 ? 0 : Math.round((completed / total) * 100);

  els.progress.textContent = t("game.progress", {
    answered: Math.min(completed + 1, total),
    total,
  });
  els.hint.textContent = t("game.passed", { answered: completed, total });
  els.progressFill.style.width = `${percent}%`;
  els.progressTrack.setAttribute("aria-valuenow", String(completed));
  els.progressTrack.setAttribute("aria-valuemax", String(total));
  els.progressTrack.setAttribute("aria-valuetext", t("game.passed", { answered: completed, total }));

  if (view.finished) {
    loadResult();
    return;
  }

  renderItem(view.item);
  show(els.game);
}

async function start() {
  clearError();
  try {
    const view = await request(api("/api/sessions"), { method: "POST" });
    renderSession(view);
  } catch (error) {
    showError(error);
  }
}

async function submit(number, option) {
  clearError();
  els.options.querySelectorAll("button").forEach((button) => {
    button.disabled = true;
  });

  try {
    const view = await request(api(`/api/sessions/${session.id}/answers`), {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ number, option }),
    });
    renderSession(view);
  } catch (error) {
    showError(error);
  }
}

async function loadResult() {
  try {
    const result = await request(api(`/api/sessions/${session.id}/result`));
    els.correct.textContent = `${result.correct} / ${result.total}`;
    els.percentile.textContent = `${result.percentile}`;
    els.iq.textContent = `${result.iq}`;
    show(els.result);
  } catch (error) {
    showError(error);
  }
}

els.start.addEventListener("click", start);
els.restart.addEventListener("click", start);
document.querySelectorAll("[data-lang]").forEach((button) => {
  button.addEventListener("click", () => switchLocale(button.dataset.lang));
});

loadMessages().catch(showError);
