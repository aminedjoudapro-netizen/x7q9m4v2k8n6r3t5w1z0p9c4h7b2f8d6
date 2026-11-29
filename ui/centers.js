import {cleanupPanel} from "./cleanup.js";
import {serviceRepairPanel} from "./service-repair.js";
import { badge, button, el, emptyLine, sectionHead } from "./elements.js";
import { icon, svg } from "./icons.js";

const copy = {
  fr: {
    repairs: ["Réparations", "Examinez les preuves et choisissez une intervention adaptée."],
    optimization: ["Optimisation", "Identifiez les consommations élevées avant de changer vos habitudes."],
    monitoring: ["Surveillance", "Observez la charge de chaque processeur logique et du moteur graphique le plus actif."],
    gaming: ["Gaming", "Relevez la charge de Windows pendant une session de jeu."],
    plan: "Offre minimale", subscriptions: "Voir les abonnements",
    trialStart: "Essayer gratuitement", trialStarting: "Démarrage de l’essai…",
    trialError: "L’essai n’a pas pu démarrer. Vérifiez votre éligibilité.",
    trialTerms: minutes => `Essai unique sur ce poste · ${minutes} min · mesures en lecture seule`,
    unavailable: "Indisponible", start: "Démarrer la session", stop: "Arrêter la session",
    ready: "Jusqu’à 10 relevés pendant 30 secondes. La session s’arrête à la fermeture de cette vue.",
    running: "Collecte en cours…", finished: "Session terminée.", stopped: "Session arrêtée.",
    namedCount: n => n + (n === 1 ? " relevé" : " relevés"),
    noSample: "Aucun relevé pour cette session.", cpu: "CPU moyen", gpu: "Moteur GPU le plus actif",
    time: "Heure", duration: "Fenêtre de mesure", latest: "Dernier relevé",
    cores: "Processeurs logiques", group: n => "Groupe " + n, logical: n => "CPU " + n,
    readings: "Historique de la session",
    fps: "Images par seconde", frameTime: "Temps d’image",
    gameScope: "Activité globale de Windows. Les images par seconde et les temps d’image du jeu sont indisponibles.",
    sampleInvalid: "Les données reçues ne constituent pas un relevé.",
    busy: "Une mesure précédente se termine. Réessayez dans un instant.",
    samplesMissing: "Windows n’a fourni aucune mesure de charge pour ce relevé.",
    snapshot: "Relever la mémoire", resnapshot: "Actualiser le relevé", pending: "Relevé en cours…",
    memory: "Mémoire physique", used: "Utilisée", available: "Disponible", total: "Totale",
    processes: "Processus par mémoire résidente", process: "Processus", footprint: "Mémoire résidente",
    readable: n => n + (n === 1 ? " processus lisible" : " processus lisibles"),
    missed: n => n + " indisponibles", emptyProcesses: "Aucun processus lisible pour ce relevé.",
    optimizationEmpty: "Lancez un relevé pour obtenir les chiffres de ce poste.",
    shared: "Des pages partagées peuvent figurer dans plusieurs lignes. Leur somme ne mesure pas la mémoire globale.",
    procedures: "Investigations guidées", manual: "Manuelle", lowRisk: "Risque faible",
    evidence: "Preuve observée", confidence: "Confiance dans le constat",
    high: "Élevée", medium: "Moyenne", low: "Faible", unknown: "Indéterminée",
    cause: "Cause", risk: "Risque", preconditions: "Préconditions", steps: "Étapes", verification: "Vérification",
    noProcedures: "Le dernier rapport ne contient aucune investigation guidée.",
    noReport: "Consultez un rapport d’analyse pour voir les investigations appuyées par des preuves.",
    diagnostics: "Ouvrir les diagnostics",
    dnsTitle: "Vider le cache DNS de Windows",
    dnsDescription: "Windows doit pouvoir lire le cache local avant l’intervention. Les prochaines résolutions peuvent être plus lentes et dépendent du serveur DNS configuré.",
    rollback: "Les entrées supprimées ne peuvent pas être restaurées. Le cache se reconstitue lors des requêtes suivantes.",
    dnsConsent: "Autorisez le vidage du cache DNS local sur ce poste.",
    dnsConfirm: "Confirmer le vidage", cancel: "Annuler",
    before: "Entrées avant", after: "Entrées après",
    verified: "Cache vide vérifié", already_clear: "Cache déjà vide", partial: "Résultat partiel", failed: "Intervention échouée",
    empty_cache_observed: "Une lecture indépendante a observé un cache vide.",
    no_cache_entries: "La lecture initiale n’a trouvé aucune entrée.",
    cache_entries_observed: "Des entrées étaient présentes lors du second relevé. Elles peuvent réapparaître pendant la collecte.",
    verification_unavailable: "La lecture indépendante n’a pas abouti.",
    execution_unconfirmed: "La fin du vidage n’a pas pu être confirmée.",
    precheck_unavailable: "Windows n’a pas pu lire le cache. Le vidage n’a pas démarré.",
    could_not_start: "La commande Windows n’a pas pu démarrer.",
    windows_rejected: "La commande Windows a renvoyé une erreur.",
    edition_required: "La licence actuelle ne donne pas accès à cette action.",
    dns_repair_busy: "Un vidage est déjà en cours.", repair_busy: "Une intervention est déjà en cours.",
    sample_busy: "Windows traite déjà une mesure.",
    error: "L’action n’a pas pu aboutir. Réessayez."
  },
  en: {
    repairs: ["Repairs", "Review the evidence and choose an appropriate intervention."],
    optimization: ["Optimization", "Identify high resource use before changing how you work."],
    monitoring: ["Monitoring", "Observe the load on each logical processor and the busiest graphics engine."],
    gaming: ["Gaming", "Measure Windows resource use during a gaming session."],
    plan: "Minimum plan", subscriptions: "View subscriptions",
    trialStart: "Try for free", trialStarting: "Starting trial…",
    trialError: "The trial could not start. Check your eligibility.",
    trialTerms: minutes => `One trial on this device · ${minutes} min · read-only measurements`,
    unavailable: "Unavailable", start: "Start session", stop: "Stop session",
    ready: "Up to 10 readings in 30 seconds. The session stops when you leave this view.",
    running: "Collecting readings…", finished: "Session complete.", stopped: "Session stopped.",
    namedCount: n => n + (n === 1 ? " reading" : " readings"),
    noSample: "No readings for this session yet.", cpu: "Average CPU", gpu: "Busiest GPU engine",
    time: "Time", duration: "Sampling window", latest: "Latest reading",
    cores: "Logical processors", group: n => "Group " + n, logical: n => "CPU " + n,
    readings: "Session history",
    fps: "Frames per second", frameTime: "Frame time",
    gameScope: "System-wide Windows activity. Game frames per second and frame times are unavailable.",
    sampleInvalid: "The engine did not return a valid reading.",
    busy: "A previous reading is finishing. Try again in a moment.",
    samplesMissing: "Windows did not return load data for this reading.",
    snapshot: "Measure memory", resnapshot: "Refresh reading", pending: "Collecting reading…",
    memory: "Physical memory", used: "Used", available: "Available", total: "Total",
    processes: "Processes by working set", process: "Process", footprint: "Working set",
    readable: n => n + (n === 1 ? " readable process" : " readable processes"),
    missed: n => n + " unavailable", emptyProcesses: "No readable processes for this snapshot.",
    optimizationEmpty: "Take a reading to see this device’s measurements.",
    shared: "Shared pages may appear in several rows. Adding them does not measure system-wide memory use.",
    procedures: "Guided investigations", manual: "Manual", lowRisk: "Low risk",
    evidence: "Observed evidence", confidence: "Confidence in finding",
    high: "High", medium: "Medium", low: "Low", unknown: "Undetermined",
    cause: "Cause", risk: "Risk", preconditions: "Prerequisites", steps: "Steps", verification: "Verification",
    noProcedures: "The latest report contains no guided investigations.",
    noReport: "Open a scan report to see investigations supported by evidence.",
    diagnostics: "Open diagnostics",
    dnsTitle: "Clear the Windows DNS cache",
    dnsDescription: "Windows must be able to read the local cache before clearing it. The next lookups may be slower and depend on the configured DNS server.",
    rollback: "Removed entries cannot be restored. The cache repopulates as lookups are made.",
    dnsConsent: "Allow Windows to clear the local DNS cache on this device.",
    dnsConfirm: "Confirm clear", cancel: "Cancel",
    before: "Entries before", after: "Entries after",
    verified: "Verified empty cache", already_clear: "Cache already empty", partial: "Partial result", failed: "Intervention failed",
    empty_cache_observed: "An independent check observed an empty cache.",
    no_cache_entries: "The initial check found no entries.",
    cache_entries_observed: "Entries were present at the second reading. The cache can repopulate during collection.",
    verification_unavailable: "The independent check did not complete.",
    execution_unconfirmed: "Completion of the clear operation could not be confirmed.",
    precheck_unavailable: "Windows could not read the cache. The clear operation did not start.",
    could_not_start: "The Windows command could not start.",
    windows_rejected: "The Windows command returned an error.",
    edition_required: "Your current license does not include this action.",
    dns_repair_busy: "A clear operation is already running.", repair_busy: "An intervention is already running.",
    sample_busy: "Windows is already taking a reading.",
    error: "The action could not be completed. Try again."
  }
};

function text(value, fallback = "") {
  return typeof value === "string" && value ? value : fallback;
}

function featureAvailable(features, name) {
  return features instanceof Set ? features.has(name) : Array.isArray(features) && features.includes(name);
}

function errorText(error, t) {
  const key = typeof error === "string" ? error : error?.message;
  return Object.hasOwn(t, key) && typeof t[key] === "string" ? t[key] : t.error;
}

function localizedValue(row, key, lang) {
  return lang === "fr" ? row.fr?.[key] ?? row[key] : row[key];
}

function statusLine() {
  return el("p", { className: "center-status", role: "status", "aria-live": "polite" });
}

function errorLine() {
  return el("p", { className: "center-error", role: "alert", hidden: true });
}

function showError(target, text) {
  target.textContent = text;
  target.hidden = !text;
}

function accessNote({ t, show, trial, invoke, reloadAccount }, feature) {
  const eligible = trial?.status === "eligible" && Array.isArray(trial.options) && trial.options.includes(feature) &&
    Number.isInteger(trial.durationSeconds) && trial.durationSeconds >= 60;
  const error = errorLine();
  const startTrial = eligible ? button(t.trialStart, "clock", async () => {
    startTrial.disabled = true;
    const label = startTrial.querySelector("span");
    label.textContent = t.trialStarting;
    showError(error, "");
    try {
      const result = await invoke("trial", { request: { action: "start", feature } });
      if (result?.status !== "active" || result.feature !== feature) {
        showError(error, t.trialError);
        return;
      }
      await reloadAccount();
    } catch {
      showError(error, t.trialError);
    } finally {
      label.textContent = t.trialStart;
      startTrial.disabled = false;
    }
  }, { kind: "secondary" }) : null;
  const locked = svg("svg", { class: "icon", width: 18, height: 18, viewBox: "0 0 24 24",
    "aria-hidden": "true", fill: "none", stroke: "currentColor", "stroke-width": 1.7 });
  locked.append(svg("rect", { x: 5, y: 10, width: 14, height: 10, rx: 2 }),
    svg("path", { d: "M8 10V7a4 4 0 1 1 8 0v3m-4 4v2" }));
  return el("div", { className: "center-locked" },
    el("div", { className: "center-access" }, locked, el("p", {}, t.plan + " · Standard"),
      button(t.subscriptions, "arrow", () => show("subscriptions"), { kind: "link" }), startTrial),
    eligible ? el("p", { className: "center-muted" }, t.trialTerms(Math.floor(trial.durationSeconds / 60))) : null,
    error);
}

function datum(label, value) {
  return el("div", { className: "center-datum" }, el("dt", {}, label), el("dd", {}, value));
}

function cards(...items) {
  return el("dl", { className: "center-data" }, items);
}

function integer(value, t, lang) {
  return Number.isSafeInteger(value) && value >= 0 ? value.toLocaleString(lang) : t.unavailable;
}

function percentage(value, t, lang) {
  return Number.isFinite(value) && value >= 0 && value <= 100
    ? new Intl.NumberFormat(lang, { style: "percent", maximumFractionDigits: 1 }).format(value / 100)
    : t.unavailable;
}

function bytes(value, t, lang) {
  if (!Number.isSafeInteger(value) || value < 0) return t.unavailable;
  const units = lang === "fr" ? ["o", "Kio", "Mio", "Gio", "Tio"] : ["B", "KiB", "MiB", "GiB", "TiB"];
  const unit = value > 0 ? Math.min(units.length - 1, Math.floor(Math.log(value) / Math.log(1024))) : 0;
  return new Intl.NumberFormat(lang, { maximumFractionDigits: 1 }).format(value / 1024 ** unit) + " " + units[unit];
}

function panel(title, ...content) {
  return el("section", { className: "card panel center-panel" }, sectionHead(title, null), content);
}

function listing(items, ordered) {
  if (!Array.isArray(items)) return null;
  return el(ordered ? "ol" : "ul", { className: "center-list" },
    items.filter(item => typeof item === "string").map(item => el("li", {}, item)));
}

function manualProcedure(row, t, lang) {
  const value = key => localizedValue(row, key, lang);
  return el("details", { className: "detail-row center-procedure" },
    el("summary", {}, el("span", { className: "detail-label" }, text(value("title"), t.procedures)),
      badge(t.manual, "neutral"), icon("chevron", 16)),
    el("div", { className: "center-evidence" },
      el("p", { className: "center-label" }, t.evidence),
      el("p", { className: "center-observation" }, text(value("evidence"), t.unavailable)),
      cards(datum(t.confidence, t[row.confidence] ?? t.unknown), datum(t.cause, t.unknown),
        datum(t.risk, row.risk === "low" ? t.lowRisk : t.unknown)),
      el("p", { className: "center-label" }, t.preconditions), listing(value("preconditions"), false),
      el("p", { className: "center-label" }, t.steps), listing(value("steps"), true),
      el("p", { className: "center-label" }, t.verification),
      el("p", {}, text(value("verification"), t.unavailable))));
}

function dnsOutcome(result, t, lang) {
  const state = ["verified", "already_clear", "partial", "failed"].includes(result?.state) ? result.state : null;
  if (!state) return el("p", { className: "center-error", role: "alert" }, t.error);
  const tone = { verified: "good", already_clear: "neutral", partial: "caution", failed: "danger" };
  return el("div", { className: "center-result" },
    badge(t[state], tone[state]),
    el("p", {}, typeof t[result.reason] === "string" ? t[result.reason] : t.error),
    cards(datum(t.before, integer(result.beforeCount, t, lang)), datum(t.after, integer(result.afterCount, t, lang))));
}

function repairs(context) {
  const { t, lang, features, invoke, report, show } = context;
  const procedures = Array.isArray(report?.diagnostics?.procedures)
    ? report.diagnostics.procedures.filter(row => row?.mode === "manual") : [];
  const diagnosticLink = button(t.diagnostics, "arrow", () => show("diagnostics"), { kind: "link" });
  const guided = el("section", { className: "card panel center-panel" },
    sectionHead(t.procedures, diagnosticLink),
    procedures.length ? procedures.map(row => manualProcedure(row, t, lang))
      : emptyLine("list", report ? t.noProcedures : t.noReport));
  const unlocked = featureAvailable(features, "repairs.dns");
  const result = el("div", { role: "status", "aria-live": "polite", className: "center-output" });
  const error = errorLine();
  const run = button(t.dnsTitle, "recovery", askConsent, { kind: "primary" });
  const confirmation = el("dialog", { className: "dialog center-consent", "aria-labelledby": "center-dns-title",
    "aria-describedby": "center-dns-description" });
  const cancel = button(t.cancel, null, () => confirmation.close(), { autofocus: true });
  const consent = button(t.dnsConfirm, "check", async () => {
    confirmation.close();
    run.disabled = true;
    showError(error, "");
    result.textContent = t.pending;
    try {
      const outcome = await invoke("dns_repair", { confirmed: true });
      if (run.isConnected) result.replaceChildren(dnsOutcome(outcome, t, lang));
    } catch (cause) {
      result.textContent = "";
      showError(error, errorText(cause, t));
    } finally {
      run.disabled = false;
      if (run.isConnected && document.activeElement === document.body) run.focus();
    }
  }, { kind: "primary" });
  confirmation.append(el("header", { className: "dialog-head" }, el("h2", { id: "center-dns-title" }, t.dnsTitle)),
    el("p", { id: "center-dns-description" }, t.dnsConsent + " " + t.rollback),
    el("div", { className: "dialog-actions" }, cancel, consent));

  function askConsent() {
    if (unlocked && !run.disabled) confirmation.showModal();
  }

  return el("div", { className: "center-stack" }, serviceRepairPanel(context), guided,
    panel(t.dnsTitle,
      el("p", { className: "center-muted" }, t.dnsDescription),
      el("p", { className: "center-muted" }, t.rollback),
      unlocked ? el("div", { className: "center-actions" }, run) : accessNote(context, "repairs.dns"),
      error, result, confirmation));
}

function table(headers, rows, label) {
  return el("div", { className: "center-table-wrap" },
    el("table", { className: "center-table", "aria-label": label },
      el("thead", {}, el("tr", {}, headers.map(title => el("th", { scope: "col" }, title)))),
      el("tbody", {}, rows.map(row => el("tr", {}, row.map(cell => el("td", {}, cell)))))));
}

function optimization(context) {
  const { t, features, invoke, lang } = context;
  const details = el("div", { className: "center-stack" },
    el("p", { className: "center-muted" }, t.optimizationEmpty));
  if (!featureAvailable(features, "optimization.snapshot")) {
    return panel(t.memory, el("p", { className: "center-muted" }, t.optimization[1]),
      accessNote(context, "optimization.snapshot"));
  }
  const error = errorLine();
  const status = statusLine();
  const request = button(t.snapshot, "ram", async () => {
    request.disabled = true;
    showError(error, "");
    status.textContent = t.pending;
    try {
      const sample = await invoke("optimization_snapshot");
      if (!request.isConnected) return;
      if (!Array.isArray(sample?.top)) throw new Error("sampleInvalid");
      const memory = sample.memory;
      const rollup = cards(datum(t.used, bytes(memory?.used_bytes, t, lang)),
        datum(t.available, bytes(memory?.available_bytes, t, lang)),
        datum(t.total, bytes(memory?.total_bytes, t, lang)),
        datum(t.memory, percentage(memory?.load_percent, t, lang)));
      const rows = sample.top.slice(0, 5).filter(row => typeof row?.name === "string").map(row =>
        [row.name, bytes(row.working_set_bytes, t, lang)]);
      const coverage = [
        Number.isInteger(sample.readable) ? t.readable(sample.readable) : null,
        Number.isInteger(sample.unavailable) ? t.missed(sample.unavailable) : null
      ].filter(Boolean).join(" · ");
      const notice = text(sample.working_set_notice?.[lang], t.shared);
      const recommendation = text(sample.recommendation?.[lang]);
      details.replaceChildren(...[rollup,
        recommendation ? el("p", { className: "center-note" }, icon("info"), recommendation) : null,
        panel(t.processes, coverage ? el("p", { className: "center-muted" }, coverage) : null,
          rows.length ? table([t.process, t.footprint], rows, t.processes) : emptyLine("info", t.emptyProcesses),
          el("p", { className: "center-muted" }, notice))].filter(Boolean));
      request.querySelector("span").textContent = t.resnapshot;
    } catch (cause) {
      showError(error, errorText(cause, t));
    } finally {
      request.disabled = false;
      status.textContent = "";
    }
  }, { kind: "primary" });
  return el("div", { className: "center-stack" },
    panel(t.memory, el("div", { className: "center-actions" }, request, status), error, details), cleanupPanel(context));
}

const SESSION_MS = 30_000;
const MAX_SAMPLES = 10;
const NEXT_SAMPLE_MS = 2_000;
let samplePending = false;

function reading(raw) {
  if (!raw || typeof raw !== "object" || !Object.hasOwn(raw, "cpu_cores") || !Object.hasOwn(raw, "gpu_percent")) {
    throw new Error("sampleInvalid");
  }
  const valid = value => Number.isFinite(value) && value >= 0 && value <= 100;
  const cores = Array.isArray(raw.cpu_cores) ? raw.cpu_cores.filter(core =>
    core && Number.isInteger(core.group) && core.group >= 0 &&
    Number.isInteger(core.index) && core.index >= 0 && valid(core.percent)) : [];
  const cpu = cores.length ? cores.reduce((sum, core) => sum + core.percent, 0) / cores.length : null;
  return {
    cpu, cores, gpu: valid(raw.gpu_percent) ? raw.gpu_percent : null,
    duration: Number.isSafeInteger(raw.sample_window_ms) && raw.sample_window_ms > 0 ? raw.sample_window_ms : null,
    time: new Date()
  };
}

function loadChart(items) {
  if (items.filter(item => item.cpu !== null || item.gpu !== null).length < 2) return null;
  const chart = svg("svg", { class: "center-load-chart", viewBox: "0 0 640 102", "aria-hidden": "true",
    preserveAspectRatio: "none" });
  const y = percent => 94 - percent * .86;
  for (const grid of [0, 25, 50, 75, 100]) {
    chart.append(svg("line", { class: "center-gridline", x1: 6, y1: y(grid), x2: 634, y2: y(grid) }));
  }
  for (const series of ["cpu", "gpu"]) {
    let previous;
    for (const [index, item] of items.entries()) {
      const value = item[series];
      const current = value === null ? null : [6 + index * 628 / (items.length - 1), y(value)];
      if (current && previous) {
        chart.append(svg("line", { class: "center-series " + series,
          x1: previous[0], y1: previous[1], x2: current[0], y2: current[1] }));
      }
      if (current) chart.append(svg("circle", { class: "center-point " + series, cx: current[0], cy: current[1], r: 2.5 }));
      previous = current;
    }
  }
  return chart;
}

function sessionDetails(readings, game, t, lang) {
  if (!readings.length) return [emptyLine("pulse", t.noSample)];
  const last = readings.at(-1);
  const rows = readings.slice().reverse().map(row => [
    row.time.toLocaleTimeString(lang), percentage(row.cpu, t, lang), percentage(row.gpu, t, lang)
  ]);
  const metrics = cards(
    datum(t.cpu, percentage(last.cpu, t, lang)), datum(t.gpu, percentage(last.gpu, t, lang)),
    datum(t.duration, last.duration === null ? t.unavailable : integer(last.duration, t, lang) + " ms")
  );
  const coreRows = last.cores.length && !game
    ? panel(t.cores, table([t.cores, t.cpu], last.cores.map(core => [
      t.group(core.group) + " · " + t.logical(core.index), percentage(core.percent, t, lang)
    ]), t.cores)) : null;
  return [panel(t.latest, metrics,
    last.cpu === null && last.gpu === null ? el("p", { className: "center-muted" }, t.samplesMissing) : null),
  coreRows,
  panel(t.readings, loadChart(readings), table([t.time, t.cpu, t.gpu], rows, t.readings))].filter(Boolean);
}

function boundedSession(context) {
  const { t, route, features, invoke, lang } = context;
  const game = route === "gaming";
  const feature = game ? "gaming.session" : "monitoring.session";
  const available = featureAvailable(features, feature);
  const result = el("div", { className: "center-stack" }, sessionDetails([], game, t, lang));
  const status = statusLine();
  const error = errorLine();
  const start = button(t.start, "pulse", startSession, { kind: "primary" });
  const stop = button(t.stop, "close", () => {
    stopSession(t.stopped);
    start.focus();
  }, { disabled: true });
  let session = null;
  let readings = [];

  function stopSession(message) {
    if (!session) return;
    const restoreFocus = document.activeElement === stop;
    clearTimeout(session.next);
    clearTimeout(session.deadlineTimer);
    session.observer.disconnect();
    session = null;
    start.disabled = false;
    stop.disabled = true;
    status.textContent = message;
    if (restoreFocus) start.focus();
  }

  function startSession() {
    if (session) return;
    showError(error, "");
    if (samplePending) {
      showError(error, t.busy);
      return;
    }
    const token = {
      deadline: performance.now() + SESSION_MS,
      observer: new MutationObserver(() => {
        if (!start.isConnected && token === session) stopSession(t.stopped);
      })
    };
    token.observer.observe(document.body, { childList: true, subtree: true });
    token.deadlineTimer = setTimeout(() => {
      if (token === session) stopSession(t.finished);
    }, SESSION_MS);
    session = token;
    readings = [];
    result.replaceChildren(...sessionDetails(readings, game, t, lang));
    start.disabled = true;
    stop.disabled = false;
    stop.focus();
    status.textContent = t.running;
    void nextReading(token);
  }

  async function nextReading(token) {
    if (session !== token || !start.isConnected) return;
    if (performance.now() >= token.deadline) {
      stopSession(t.finished);
      return;
    }

    samplePending = true;
    try {
      const raw = await invoke("performance_sample", { scope: game ? "gaming" : "monitoring" });
      if (session !== token || !start.isConnected) return;
      if (performance.now() >= token.deadline) {
        stopSession(t.finished);
        return;
      }
      readings.push(reading(raw));
      result.replaceChildren(...sessionDetails(readings, game, t, lang));
      if (readings.length >= MAX_SAMPLES) {
        stopSession(t.finished);
      } else {
        status.textContent = t.running + " " + t.namedCount(readings.length) + ".";
        token.next = setTimeout(() => void nextReading(token), NEXT_SAMPLE_MS);
      }
    } catch (cause) {
      if (session === token && start.isConnected) {
        stopSession(t.stopped);
        showError(error, errorText(cause, t));
      }
    } finally {
      samplePending = false;
    }
  }

  const summary = game ? panel(t.gaming[0],
    el("p", { className: "center-muted" }, t.gameScope),
    cards(datum(t.fps, t.unavailable), datum(t.frameTime, t.unavailable))) : null;
  return el("div", { className: "center-stack" },
    summary, panel(t.readings,
      available ? el("p", { className: "center-muted" }, t.ready) : accessNote(context, feature),
      available ? el("div", { className: "center-actions" }, start, stop) : null,
      status, error),
    available ? result : null);
}

export function centerView({ route, lang, features, invoke, report, show, trial, reloadAccount }) {
  const language = lang === "en" ? "en" : "fr";
  const t = copy[language];
  const [title, subtitle] = t[route];
  const content = { repairs, optimization, monitoring: boundedSession, gaming: boundedSession }[route];
  const heading = el("div", { className: "page-heading center-heading" },
    el("div", {}, el("h1", { tabindex: -1 }, title), el("p", {}, subtitle)));
  return [heading, content({ t, lang: language, route, features, invoke, report, show, trial, reloadAccount })];
}
