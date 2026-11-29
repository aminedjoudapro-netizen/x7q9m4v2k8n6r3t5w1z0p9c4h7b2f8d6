import { badge, button, el, sectionHead } from "./elements.js";

const copy = {
  fr: {
    title: "Surveillance en arrière-plan", help: "Relevés CPU et GPU locaux. Le dernier relevé est conservé sur cet appareil.",
    disabled: "Désactivée", running: "Active", paused: "En pause", restricted: "Édition requise", unavailable: "Indisponible",
    tray: "Réduire dans la zone de notification à la fermeture", startup: "Démarrer après l’ouverture de session Windows",
    interval: "Intervalle entre les relevés", cadence: seconds => `${seconds} s`,
    start: "Démarrer", pause: "Pause", resume: "Reprendre", stop: "Arrêter la surveillance", plans: "Voir les abonnements",
    last: "Dernier relevé", noSample: "Aucun relevé disponible", noData: "Compteurs indisponibles", processors: "Processeurs logiques", gpu: "GPU",
    busy: "La surveillance est ouverte dans un autre processus SystemWorks.",
    invalid: "Le chemin de lancement dépasse la limite de Windows.",
    failed: "Le réglage ou la surveillance est actuellement indisponible.",
  },
  en: {
    title: "Background monitoring", help: "Local CPU and GPU readings. The latest sample stays on this device.",
    disabled: "Disabled", running: "Running", paused: "Paused", restricted: "Eligible plan required", unavailable: "Unavailable",
    tray: "Minimize to the notification area on close", startup: "Start after signing in to Windows",
    interval: "Time between readings", cadence: seconds => `${seconds} s`,
    start: "Start", pause: "Pause", resume: "Resume", stop: "Stop monitoring", plans: "View plans",
    last: "Latest reading", noSample: "No reading available", noData: "Counters unavailable", processors: "Logical processors", gpu: "GPU",
    busy: "Monitoring is open in another SystemWorks process.", invalid: "The startup path exceeds the Windows limit.",
    failed: "The setting or monitoring is currently unavailable.",
  },
};

export function monitoringPanel({ language, invoke, openPlans }) {
  const t = copy[language] ?? copy.fr;
  const hint = el("p", { className: "monitoring-reading", role: "status" }, t.noSample);
  const error = el("p", { className: "monitoring-feedback", role: "alert", hidden: true });
  const state = el("div", { className: "monitoring-badge" }, badge(t.unavailable, "neutral"));
  const closeToTray = el("input", { id: "monitoring-close-to-tray", type: "checkbox", disabled: true });
  const autoStart = el("input", { id: "monitoring-startup", type: "checkbox", disabled: true });
  const interval = el("select", { id: "monitoring-interval", disabled: true },
    [30, 60, 120].map(seconds => el("option", { value: String(seconds) }, t.cadence(seconds))));
  const toggle = button(t.start, "pulse", () => void action(toggle.dataset.action || "start"), { kind: "primary", disabled: true });
  const stop = button(t.stop, "close", () => void action("stop"), { kind: "secondary", disabled: true });
  const plans = button(t.plans, "arrow", openPlans, { kind: "link", hidden: true });
  const row = (label, control) => el("div", { className: "preference-row" }, el("label", { for: control.id }, label), control);
  const panel = el("section", { className: "card panel monitoring-panel" },
    sectionHead(t.title, state, t.help), row(t.tray, closeToTray), row(t.startup, autoStart), row(t.interval, interval),
    el("div", { className: "monitoring-actions" }, toggle, stop, plans), hint, error);
  let model = null;
  let pending = false;

  function render() {
    const status = model?.state ?? "unavailable";
    const entitled = model?.canStart === true;
    const nextStatus = t[status] ? status : "unavailable";
    state.replaceChildren(badge(t[nextStatus], status === "running" ? "good" : "neutral"));
    closeToTray.checked = model?.closeToTray === true;
    autoStart.checked = model?.autoStart === true;
    interval.value = String(model?.intervalSeconds ?? 30);
    closeToTray.disabled = pending || !model;
    autoStart.disabled = pending || !model || (!entitled && !autoStart.checked);
    interval.disabled = pending || !model || !entitled;
    toggle.disabled = pending || !model || !entitled;
    stop.disabled = pending || !model || status === "disabled";
    plans.hidden = !model || entitled;
    toggle.dataset.action = status === "running" ? "pause" : ["paused", "restricted", "unavailable"].includes(status) ? "resume" : "start";
    const label = t[toggle.dataset.action];
    toggle.setAttribute("aria-label", label);
    toggle.lastElementChild.textContent = label;
    const reading = model?.lastSample;
    if (reading?.timestamp) {
      const date = new Date(reading.timestamp);
      const parts = Number.isNaN(date.getTime()) ? [] : [new Intl.DateTimeFormat(language, { dateStyle: "short", timeStyle: "medium" }).format(date)];
      if (Array.isArray(reading.cpu_cores)) parts.push(`${t.processors} ${reading.cpu_cores.length}`);
      if (Number.isFinite(reading.gpu_percent)) parts.push(`${t.gpu} ${new Intl.NumberFormat(language, { style: "percent", maximumFractionDigits: 1 }).format(reading.gpu_percent / 100)}`);
      if (!Array.isArray(reading.cpu_cores) && !Number.isFinite(reading.gpu_percent)) parts.push(t.noData);
      hint.textContent = `${t.last} · ${parts.join(" · ")}`;
    } else hint.textContent = t.noSample;
  }

  async function action(name, details = {}) {
    if (pending) return;
    pending = true;
    render();
    error.hidden = true;
    try {
      model = await invoke("monitoring", { request: { action: name, ...details } });
      if (name === "status" && model.language !== language) {
        model = await invoke("monitoring", { request: { action: "preferences", language } });
      }
    } catch (reason) {
      const code = String(reason);
      error.textContent = code.includes("edition_required") ? t.restricted
        : code.includes("monitoring_busy") ? t.busy
        : code.includes("monitoring_startup_path_too_long") ? t.invalid : t.failed;
      error.hidden = false;
    } finally {
      pending = false;
      if (panel.isConnected) render();
    }
  }

  closeToTray.addEventListener("change", () => void action("preferences", { closeToTray: closeToTray.checked }));
  autoStart.addEventListener("change", () => void action("preferences", { autoStart: autoStart.checked }));
  interval.addEventListener("change", () => void action("preferences", { intervalSeconds: Number(interval.value) }));
  async function poll() {
    if (!panel.isConnected) return;
    if (!document.hidden) await action("status");
    if (panel.isConnected) setTimeout(() => void poll(), 5000);
  }
  queueMicrotask(() => void poll());
  return panel;
}
