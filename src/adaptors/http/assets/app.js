const els = {
  intro: document.getElementById("intro"),
  game: document.getElementById("game"),
  result: document.getElementById("result"),
  matrix: document.getElementById("matrix"),
  options: document.getElementById("options"),
  progress: document.getElementById("progress"),
  hint: document.getElementById("score-hint"),
  error: document.getElementById("error"),
  correct: document.getElementById("r-correct"),
  percentile: document.getElementById("r-percentile"),
  iq: document.getElementById("r-iq"),
  start: document.getElementById("start"),
  restart: document.getElementById("restart"),
};

let session = null;

async function request(url, options) {
  const response = await fetch(url, options);
  const payload = await response.json().catch(() => ({}));
  if (!response.ok) {
    throw new Error(payload.error || `HTTP ${response.status}`);
  }
  return payload;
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
  session = { id: view.session_id, total: view.total };
  els.progress.textContent = `Задание ${view.answered + 1} из ${view.total}`;
  els.hint.textContent = "";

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
    const view = await request("/api/sessions", { method: "POST" });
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
    const view = await request(`/api/sessions/${session.id}/answers`, {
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
    const result = await request(`/api/sessions/${session.id}/result`);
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
