import { centerView } from "./centers.js";
import { subscriptionsTitle, subscriptionView } from "./subscriptions.js";
import { badge, button, el, emptyLine, sectionHead } from "./elements.js";
import { monitoringPanel } from "./monitoring.js";
import { createAccountUI } from "./account.js";
import { gauge, icon } from "./icons.js";
import { languages } from "./messages.js";
import {
  checkCount, checks, componentDetails, dateLabel, diagnosticDetails, findingCount, findings, isReport,
  metricCards, reportBadge, reportCoverage, reportRows, reportState, reportText, servicePlan, trendPanel
} from "./reports.js";

const sidebar = document.querySelector("#sidebar");
const toolbar = document.querySelector("#toolbar");
const workspace = document.querySelector("#content");
const page = document.querySelector("#page");
const searchDialog = document.querySelector("#search-dialog");
const repairDialog = document.querySelector("#repair-dialog");
const status = document.querySelector("#status");
const toast = document.querySelector("#toast");
const scheme = window.matchMedia("(prefers-color-scheme: dark)");
const preferenceKey = "systemworks-ui-v1";
const routes = [
  { key: "overview", symbol: "overview", group: "systemNav", view: overview },
  { key: "diagnostics", symbol: "diagnostic", group: "systemNav", view: diagnostics },
  { key: "hardware", symbol: "hardware", group: "systemNav", view: hardware },
  { key: "history", symbol: "history", group: "toolsNav", view: history },
  { key: "recovery", symbol: "recovery", group: "toolsNav", view: recovery },
  { key: "subscriptions", symbol: "credit-card", group: "systemNav", view: subscriptions },
  { key: "settings", symbol: "settings", group: "footer", view: settings }
];
const advancedRoutes = new Set(["hardware", "optimization", "monitoring", "gaming"]);
const centerLabels = {
  fr: {repairs:"Centre de réparation",optimization:"Optimisation",monitoring:"Surveillance",gaming:"Analyse gaming"},
  en: {repairs:"Repair center",optimization:"Optimization",monitoring:"Monitoring",gaming:"Gaming analysis"}
};
let activeFeatures = [];
let accountSnapshot;
let accountLoading = true;
for (const [key, symbol] of Object.entries({repairs:"shield", optimization:"cpu", monitoring:"hardware", gaming:"overview"})) {
  routes.push({ key, symbol, group:"toolsNav", view: () => centerView({
    route:key, lang:preferences.language, features:activeFeatures, invoke, report:state.reports[0],show,
    trial: accountSnapshot?.trial, reloadAccount
  }) });
}
const views = new Map(routes.map(({ key, view }) => [key, view]));
views.set("report", reportPage);

const dashboardMessages = {
  fr: {
    welcome: "Bienvenue dans SystemWorks", welcomeName: name => `Bienvenue, ${name}`,
    health: "Santé du système", coverage: "Contrôles aboutis",
    checkedOf: (checked, total) => `${checked} sur ${total}`
  },
  en: {
    welcome: "Welcome to SystemWorks", welcomeName: name => `Welcome, ${name}`,
    health: "System health", coverage: "Completed checks",
    checkedOf: (checked, total) => `${checked} of ${total}`
  }
};

function readPreferences() {
  let saved = {};
  try {
    saved = JSON.parse(localStorage.getItem(preferenceKey)) ?? {};
  } catch {
    // Keep defaults if the browser profile is unavailable or the data was invalid.
  }
  return {
    language: saved.language === "en" ? "en" : "fr",
    theme: ["dark", "light", "system"].includes(saved.theme) ? saved.theme : "dark",
    mode: saved.mode === "advanced" ? "advanced" : "simple",
    collapsed: saved.collapsed === true,
    reduceMotion: saved.reduceMotion === true
  };
}

const preferences = readPreferences();
let accountName = "";
const accountUI = createAccountUI({
  async invoke(command, args) {
    try {
      const account = await invoke(command, args);
      const nextFeatures = Array.isArray(account?.features) ? account.features : [];
      const accessChanged = nextFeatures.length !== activeFeatures.length ||
        nextFeatures.some(feature => !activeFeatures.includes(feature)) ||
        accountSnapshot?.trial?.status !== account?.trial?.status;
      accountSnapshot = account;
      activeFeatures = nextFeatures;
      accountName = account?.signedIn === true && typeof account.name === "string" ? account.name.trim() : "";
      if (accessChanged && (Object.hasOwn(centerLabels[preferences.language], state.route) ||
          (preferences.mode === "advanced" && ["overview", "diagnostics", "hardware"].includes(state.route)))) render();
      const welcome = document.getElementById("dashboard-welcome");
      if (welcome) {
        welcome.textContent = welcomeText();
        welcome.hidden = preferences.mode === "simple" && !accountName;
      }
      return account;
    } finally {
      accountLoading = false;
      if (state.route === "subscriptions") render();
    }
  },
  showSettings: fieldId => {
    show("settings", null, !fieldId);
    if (fieldId) document.getElementById(fieldId)?.focus();
  },
  showSubscriptions: () => show("subscriptions")
});
const state = {
  route: "overview", reports: [], report: null, recovery: null,
  historyReadable: false, activity: "initialize", error: null, toastTimer: null, toastKey: null
};

function invoke(command, args) {
  const core = window.__TAURI__?.core;
  if (!core?.invoke) throw new Error("desktop-runtime");
  return core.invoke(command, args);
}

function copy() {
  return {...languages[preferences.language], ...centerLabels[preferences.language],
    subscriptions: subscriptionsTitle(preferences.language)};
}

function reloadAccount() {
  accountLoading = true;
  if (state.route === "subscriptions") render();
  return accountUI.load();
}

function subscriptions() {
  return subscriptionView({ language: preferences.language, account: accountSnapshot, loading: accountLoading,
    retry: reloadAccount, show, activate: accountUI.openActivation });
}

function welcomeText() {
  const t = dashboardMessages[preferences.language];
  return accountName ? t.welcomeName(accountName) : t.welcome;
}

function reportSnippet(entry, key, fallback = "") {
  const language = preferences.language;
  const text = reportText(entry, key, language);
  const lang = language === "fr" && typeof text === "string" && text && text !== entry.fr?.[key]
    ? "en" : null;
  return { text: text || fallback, lang };
}

function setTheme() {
  const theme = preferences.theme === "system" ? (scheme.matches ? "dark" : "light") : preferences.theme;
  document.documentElement.dataset.theme = theme;
}

function changePreference(key, value, focusId) {
  preferences[key] = value;
  try {
    localStorage.setItem(preferenceKey, JSON.stringify(preferences));
  } catch {
    notify("preferenceUnavailable");
  }
  render();
  if (focusId) document.getElementById(focusId)?.focus();
}

function notify(key) {
  clearTimeout(state.toastTimer);
  state.toastKey = key;
  status.textContent = copy()[key];
  toast.hidden = false;
  syncToast(copy());
  state.toastTimer = setTimeout(() => {
    toast.hidden = true;
    state.toastKey = null;
  }, 4500);
}

function syncToast(t) {
  if (state.toastKey) {
    const symbol = state.toastKey === "preferenceUnavailable" ? "info" : "check";
    toast.replaceChildren(icon(symbol), el("span", {}, t[state.toastKey]));
  }
}

function errorBanner(t) {
  if (!state.error) return null;
  const { key, detail } = state.error;
  return el("aside", { className: "notice danger", role: "alert" },
    icon("warning"), el("div", {},
      el("strong", {}, t[key]),
      detail ? el("details", {},
        el("summary", {}, t.showDetails), el("p", {}, detail)
      ) : null
    ),
    button(t.close, "close", () => { state.error = null; render(); focusPage(); }, { kind: "quiet", iconOnly: true })
  );
}

function fail(error, key) {
  const message = typeof error === "string" ? error : error?.message;
  const detail = typeof message === "string" ? message.slice(0, 1200) : undefined;
  if (detail === "desktop-runtime") {
    state.error = { key: "disconnected" };
  } else {
    state.error = { key, detail };
  }
}

function show(route, report = null, focus = true) {
  state.route = route;
  state.report = report;
  render();
  workspace.scrollTop = 0;
  if (focus) focusPage();
}

function focusPage() {
  page.querySelector("h1")?.focus({ preventScroll: true });
}

function showDetail(id) {
  show("diagnostics", null, false);
  const detail = document.getElementById(id);
  if (!detail) return focusPage();
  detail.open = true;
  detail.querySelector("summary")?.focus();
}

function showReport(report) {
  show("report", report);
}

function returnToHistory(report) {
  const originalIndex = state.reports.indexOf(report);
  const index = originalIndex >= 0 ? originalIndex
    : state.reports.findIndex(entry => entry.timestamp === report.timestamp);
  show("history", null, false);
  const row = document.getElementById(`report-row-${index}`);
  if (row) row.focus();
  else focusPage();
}

function toggleSidebar() {
  changePreference("collapsed", !preferences.collapsed, "sidebar-toggle");
}

function sidebarUI(t) {
  const makeNav = ({ key, symbol }) => {
    const active = state.route === key || (key === "history" && state.route === "report");
    return el("button", {
      type: "button", className: "nav-button", title: t[key], "aria-label": t[key],
      "aria-current": active ? "page" : null, onClick: () => show(key)
    }, icon(symbol, 19), el("span", { className: "nav-label" }, t[key]));
  };
  const group = name => routes.filter(({ key, group }) => group === name &&
    (preferences.mode === "advanced" || key === state.route || (!advancedRoutes.has(key) && key !== "subscriptions"))).map(makeNav);

  sidebar.replaceChildren(
    el("button", { type: "button", className: "brand", "aria-label": "SystemWorks", onClick: () => show("overview") },
      el("img", { src: "logo.svg", width: 33, height: 33, alt: "" }),
      el("span", { className: "brand-name" }, "System", el("strong", {}, "Works"))
    ),
    el("div", { className: "rail-scroll" },
    el("nav", { className: "nav-group", "aria-label": t.systemNav },
      el("p", { className: "nav-group-label", "aria-hidden": "true" }, t.systemNav),
      group("systemNav")
    ),
    el("nav", { className: "nav-group workspace-nav", "aria-label": t.toolsNav },
      el("p", { className: "nav-group-label", "aria-hidden": "true" }, t.toolsNav),
      group("toolsNav")
    )),
    el("div", { className: "sidebar-foot" }, group("footer"),
      el("div", { className: "local-note", title: t.local },
        icon("shield", 17), el("span", { className: "nav-label" }, t.local)
      ),
      accountUI.render(preferences.language)
    )
  );
}

function toolbarUI(t) {
  const isCollapsed = preferences.collapsed;
  const location = state.route === "report" ? t.history : t[state.route];
  const toggle = button(isCollapsed ? t.expandSidebar : t.collapseSidebar, "panel", toggleSidebar,
    { kind: "quiet", iconOnly: true, id: "sidebar-toggle", "aria-pressed": isCollapsed ? "true" : "false" });
  const modeSwitch = el("div", { className: "mode-switch", role: "group", "aria-label": t.displayMode },
    ["simple", "advanced"].map(mode => el("button", {
      type: "button", id: "mode-" + mode, "aria-pressed": String(preferences.mode === mode),
      onClick: () => {
        if (preferences.mode === mode) return;
        if (mode === "simple" && advancedRoutes.has(state.route)) {
          state.route = "overview";
          workspace.scrollTop = 0;
        }
        changePreference("mode", mode, "mode-" + mode);
      }
    }, mode === "simple" ? t.simpleMode : t.advancedMode)));
  toolbar.replaceChildren(
    toggle,
    el("div", { className: "toolbar-trail" },
      el("span", {}, "SystemWorks"), icon("chevron", 13), el("strong", {}, location)
    ),
    modeSwitch,
    el("button", { type: "button", className: "search-trigger", title: "Ctrl+K", "aria-label": t.search,
      "aria-keyshortcuts": "Control+k", onClick: openSearch },
      icon("search", 17), el("span", {}, t.search), el("kbd", { "aria-hidden": "true" }, "Ctrl K")
    ),
    button(t.settings, "settings", () => show("settings"), { kind: "toolbar-settings", iconOnly: true })
  );
}

function heading(title, subtitle, action) {
  return el("div", { className: "page-heading" },
    el("div", {}, el("h1", { tabindex: -1 }, title), el("p", {}, subtitle)), action);
}

let scanLevel = "standard";
const scanGroups = new Set(["services", "network"]);
function scanButton(t, kind = "primary") {
  const scanning = state.activity === "scan";
  const fr = preferences.language === "fr";
  const run = button(scanning ? t.scanRunning : t.scanNow, scanning ? "spin" : "diagnostic", runScan,
    { kind: `${kind}${scanning ? " is-busy" : ""}`, disabled: state.activity !== null });
  if (preferences.mode === "simple") return run;
  const deep = activeFeatures.includes("diagnostics.deep");
  const full = activeFeatures.includes("diagnostics.advanced");
  if (!full && ["full","custom"].includes(scanLevel)) scanLevel = "standard";
  if (!deep && scanLevel === "deep") scanLevel = "standard";
  const picker = el("select", {"aria-label": fr ? "Niveau d’analyse" : "Scan level", disabled: state.activity !== null},
    el("option", {value:"quick"}, fr ? "Rapide" : "Quick"),
    el("option", {value:"standard"}, "Standard"),
    deep ? el("option", {value:"deep"}, fr ? "Approfondie" : "Deep") : null,
    full ? el("option", {value:"full"}, fr ? "Complète" : "Full") : null,
    full ? el("option", {value:"custom"}, fr ? "Personnalisée" : "Custom") : null);
  picker.value = scanLevel;
  const groups = el("fieldset", {hidden: scanLevel !== "custom"}, el("legend", {}, fr ? "Contrôles supplémentaires" : "Additional checks"));
  for (const [key,label] of Object.entries({services:"Services",network:fr?"Réseau":"Network",events:fr?"Événements":"Events",devices:fr?"Périphériques":"Devices"})) {
    const box = el("input", {type:"checkbox",checked:scanGroups.has(key)});
    box.addEventListener("change", () => {
      if (box.checked) scanGroups.add(key);
      else if (scanGroups.size > 1) scanGroups.delete(key);
      else box.checked = true;
    });
    groups.append(el("label", {},box,label));
  }
  picker.addEventListener("change", () => { scanLevel = picker.value; groups.hidden = scanLevel !== "custom"; });
  return el("div", {className:"scan-actions"}, picker, groups, run);
}

function healthPanel(t, labels, report, rows) {
  const key = reportState(report);
  const [title, description, symbol] = {
    pending: ["noScanTitle", "noScanDescription", "pulse"],
    clear: ["clearTitle", "clearDescription", "shield"],
    review: ["reviewTitle", "reviewDescription", "warning"],
    partial: ["partialTitle", "partialDescription", "info"]
  }[key];
  const checkRows = checks(report);
  const alert = rows.find(entry => ["critical", "error", "warning"].includes(entry.severity));
  const review = checkRows.find(check => check.status === "review");
  const reason = alert ? reportSnippet(alert, "title") : review && reportSnippet(review, "name");
  const { completed, total } = reportCoverage(report);
  const coverage = total ? labels.checkedOf(completed, total) : t.unknown;
  const date = report ? el("time", { datetime: report.timestamp }, dateLabel(report.timestamp, preferences.language)) : t.noSavedScan;
  const temperature = report?.hardware.temperature_c;
  const temperatureText = Number.isFinite(temperature)
    ? new Intl.NumberFormat(preferences.language, { style: "unit", unit: "celsius", maximumFractionDigits: 1 })
      .format(temperature)
    : t.unknown;
  return el("section", { className: `card health-panel ${key}`, "aria-labelledby": "health-title" },
    el("div", { className: "health-heading" },
      el("span", { className: "health-symbol" }, icon(symbol, 23)), el("h3", { id: "health-title" }, labels.health)),
    el("div", { className: "health-state" }, el("strong", {}, t[title]),
      el("p", { lang: reason?.lang }, reason?.text || t[description])),
    el("dl", { className: "health-facts" },
      el("div", {}, el("dt", {}, t.lastScan), el("dd", {}, date)),
      el("div", {}, el("dt", {}, labels.coverage), el("dd", {}, coverage)),
      el("div", {}, el("dt", {}, t.temperature), el("dd", {}, temperatureText))
    )
  );
}

function dashboardCards(report, t) {
  const cards = metricCards(report, t, preferences.language);
  const hardware = report?.hardware;
  const usage = hardware?.gpu_percent;
  const measured = Number.isFinite(usage) && usage >= 0 && usage <= 100;
  const percent = measured
    ? new Intl.NumberFormat(preferences.language, { style: "percent", maximumFractionDigits: 1 }).format(usage / 100)
    : "—";
  cards.append(el("article", { className: "card metric gpu" },
    el("div", { className: "metric-heading" },
      el("span", { className: "tile-icon" }, icon("hardware")), el("h3", {}, t.gpu)),
    el("div", { className: "metric-body" },
      el("div", { className: "metric-readout" },
        el("strong", { className: measured ? "" : "metric-dash" }, percent),
        el("span", {}, measured ? t.cpuUsed : t.unknown)), gauge(measured ? usage : null)),
    el("p", { className: "metric-detail" }, hardware?.gpu_name || t.gpuDetail)));
  const components = Array.from(cards.children);
  cards.replaceChildren(components[0], components[3], components[1], components[2]);
  const detailLabel = preferences.language === "fr" ? "Détails" : "Details";
  for (const card of cards.children) {
    const label = card.querySelector("h3").textContent;
    const component = [...card.classList].find(name => ["cpu", "gpu", "memory", "disk"].includes(name));
    card.append(button(detailLabel, "arrow", () => {
      show("hardware", null, false);
      const target = page.querySelector(component === "gpu" ? ".component-row" : ".metric." + component);
      target?.setAttribute("tabindex", "-1");
      target?.focus();
    }, { kind: "link", "aria-label": label + " · " + detailLabel }));
  }
  return cards;
}

function incidentsPanel(t, report, rows) {
  const list = rows.slice(0, 2).map(entry => {
    const title = reportSnippet(entry, "title");
    const recommendation = reportSnippet(entry, "recommendation", t.noRecommendation);
    return el("li", {},
      el("button", { type: "button", className: "incident-row", onClick: () => showDetail(`finding-${entry.index}`) },
        el("span", { className: `tile-icon ${entry.severity === "info" ? "info-tile" : "warn-tile"}` },
          icon(entry.severity === "info" ? "info" : "warning")),
        el("span", { className: "incident-text" }, el("strong", { lang: title.lang }, title.text),
          el("span", { lang: recommendation.lang }, recommendation.text)), icon("chevron", 16)
      )
    );
  });
  if (!list.length) {
    const index = checks(report).findIndex(check => check.status === "review");
    if (index >= 0) {
      const name = reportSnippet(checks(report)[index], "name");
      list.push(el("li", {}, button(name.text, "warning", () => showDetail(`check-${index}`), { lang: name.lang })));
    }
  }
  const services = servicePlan(report)?.items ?? [];
  if (services.length) {
    list.push(el("li", {}, button(t.serviceEvidence + " · " + services.map(item => item.service).join(", "),
      "shield", () => show("repairs"), { kind: "link" })));
  }
  const content = list.length ? el("ul", { className: "incident-list" }, list)
    : emptyLine("info", report ? (reportState(report) === "partial" ? t.checksFailed : t.noFindings) : t.firstScanFindings);
  return el("section", { className: "card panel dashboard-panel" },
    sectionHead(t.incidents, button(t.diagnosticsLink, "arrow", () => show("diagnostics"), { kind: "link" })),
    content
  );
}

function repairAction(report) {
  const fr = preferences.language === "fr";
  if (state.recovery?.can_repair) {
    return button(fr ? "Réparer l’historique" : "Repair history", "recovery", () => show("recovery"));
  }
  if (servicePlan(report)?.items.length) return button(fr ? "Examiner les services" : "Review services", "shield", () => show("repairs"));
  if (!report?.diagnostics?.procedures?.some(row => row?.mode === "manual")) return null;
  return button(fr ? "Voir les réparations guidées" : "View guided repairs", "shield", () => show("repairs"));
}
function simpleOverview(t, report, rows, attention) {
  const header = heading(t.dashboardTitle, el("span", { id: "dashboard-welcome", hidden: !accountName }, welcomeText()));
  const loading = state.activity === "initialize";
  const unreadable = !loading && !state.historyReadable;
  const canShowReport = !loading && !unreadable && !!report;
  const key = reportState(canShowReport ? report : null);
  const [title, detail, symbol] = {
    pending: [t.firstScan, t.firstScanDetail, "diagnostic"],
    review: [t.reviewTitle, t.reviewDescription, "warning"],
    clear: [t.clearTitle, t.clearDescription, "shield"],
    partial: [t.partialTitle, t.partialDescription, "info"]
  }[key];
  const historyAction = button(t.recoveryLink, "recovery", () => show("recovery"));
  const finding = canShowReport && rows.find(row => ["critical", "error", "warning"].includes(row.severity));
  const priority = finding ? reportSnippet(finding, "title") : null;
  const actions = el("div", { className: "brief-actions" });
  if (unreadable) {
    actions.append(button(t.retryHistory, "history", refresh, { kind: "primary", disabled: !!state.activity }), historyAction);
  } else {
    const next = repairAction(canShowReport ? report : null);
    if (next) actions.append(next);
    else if (attention) actions.append(historyAction);
    else if (priority) actions.append(button(t.viewEvidence, "arrow", () => showDetail(`finding-${finding.index}`), { kind: "primary" }));
    actions.append(scanButton(t, priority && !next && !attention ? "secondary" : "primary"));
  }
  const { completed, total } = reportCoverage(canShowReport ? report : null);
  const incomplete = canShowReport && (!checks(report).length || completed < total);
  const labels = dashboardMessages[preferences.language];
  const hero = el("section", { className: "pc-brief", "aria-labelledby": "brief-title" },
    el("div", { className: "brief-copy" },
      el("p", { className: "brief-label" }, icon("hardware", 17), t.pcReport),
      el("h2", { id: "brief-title" }, loading ? t.initializing : unreadable ? t.historyUnavailable : title),
      !loading && !unreadable ? el("p", { className: "brief-detail", lang: priority?.lang }, priority?.text || detail) : null,
      actions),
    el("div", { className: "brief-art", "aria-hidden": "true" }, el("img", { src: "logo.svg", alt: "" })));
  if (canShowReport) {
    hero.append(el("div", { className: "brief-facts" },
      el("span", {}, icon("clock", 16), t.lastScan, el("time", { datetime: report.timestamp }, dateLabel(report.timestamp, preferences.language))),
      el("span", {}, icon(symbol, 16), labels.coverage, el("strong", {}, total ? labels.checkedOf(completed, total) : t.unknown))));
  }
  if (loading || unreadable) return [header, hero];
  if (!report) {
    const scope = [["hardware", t.windowsScope, t.windowsScopeDetail], ["cpu", t.hardwareScope, t.hardwareScopeDetail],
      ["history", t.storageScope, t.storageScopeDetail]];
    return [header, hero, el("section", { className: "scan-scope" }, sectionHead(t.firstScope),
      el("ul", {}, scope.map(([iconName, name, description]) => el("li", {}, icon(iconName, 20),
        el("div", {}, el("h3", {}, name), el("p", {}, description))))))];
  }
  return [header, hero,
    incomplete && key === "review" ? el("p", { className: "coverage-note" }, icon("info", 17), t.checksFailed) : null,
    incidentsPanel(t, report, rows),
    el("section", { className: "simple-history" },
      sectionHead(t.recent, button(t.historyLink, "arrow", () => show("history"), { kind: "link" })),
      reportRows(state.reports.slice(0, 2), t, preferences.language, showReport, true))
  ];
}

function overview(t) {
  const latest = state.reports[0];
  const rows = findings(latest);
  const labels = dashboardMessages[preferences.language];
  const attention = state.recovery && (state.recovery.can_repair || ["corrupt", "unrecoverable"].includes(state.recovery.state));
  if (preferences.mode === "simple") return simpleOverview(t, latest, rows, attention);
  const welcome = el("span", { id: "dashboard-welcome" }, welcomeText());
  const header = heading(t.dashboardTitle, welcome, el("div", { className: "scan-actions" }, repairAction(latest), scanButton(t)));
  header.classList.add("dashboard-heading");
  return [
    header,
    attention ? el("aside", { className: "notice caution" }, icon("warning"), el("strong", {}, t.repairNeeded),
      button(t.recoveryLink, "arrow", () => show("recovery"), { kind: "link" })) : null,
    el("section", { className: "resource-section dashboard-resources" },
      sectionHead(t.resources, button(t.hardwareLink, "arrow", () => show("hardware"), { kind: "link" })),
      el("div", { className: "dashboard-snapshot" }, healthPanel(t, labels, latest, rows), dashboardCards(latest, t))),
    el("div", {className:"dashboard-shortcuts"},
      ["repairs","optimization","gaming"].map(key => button(t[key], "arrow", () => show(key), {kind:"secondary"}))),
    el("div", { className: "dashboard-grid" },
      incidentsPanel(t, latest, rows),
      el("section", { className: "card panel dashboard-panel" },
        sectionHead(t.recent, button(t.historyLink, "arrow", () => show("history"), { kind: "link" })),
        reportRows(state.reports.slice(0, 2), t, preferences.language, showReport, true)))
  ];
}

function stabilityPanel(report) {
  const evidence = report?.diagnostics?.stability;
  if (!evidence) return null;
  const fr = preferences.language === "fr";
  const pairs = evidence.associations ?? [];
  return el("section", {className:"card panel"}, sectionHead(fr ? "Arrêts et écrans bleus" : "Restarts and bug checks"),
    el("p", {}, !evidence.available ? (fr ? "Journal indisponible." : "Event log unavailable.") :
      (fr ? "Événements examinés sur sept jours" : "Events examined over seven days") + " · " + evidence.records),
    evidence.available && !pairs.length ? el("p", {}, fr ? "Aucune association temporelle observée." : "No temporal association observed.") : null,
    ...pairs.map(pair => el("p", {}, (fr ? "Proximité temporelle, confiance faible" : "Temporal proximity, low confidence") +
      " · #" + pair.restart_record + " / #" + pair.bugcheck_record + " · " + pair.separation_ms + " ms")));
}

function diagnostics(t) {
  const report = state.reports[0];
  return [
    heading(t.diagnostics, t.diagnosticsSubtitle, el("div", { className: "scan-actions" }, repairAction(report), scanButton(t))),
    report ? reportSummary(t, report) : null,
    stabilityPanel(report),
    report ? diagnosticDetails(report, t, preferences.language)
      : el("section", { className: "card panel" }, emptyLine("diagnostic", t.diagnosticsEmpty))
  ];
}

function reportSummary(t, report) {
  return el("div", { className: "report-summary" },
    reportBadge(reportState(report), t),
    el("span", {}, icon("clock", 16), el("time", { datetime: report.timestamp }, dateLabel(report.timestamp, preferences.language))),
    el("span", {}, icon("list", 16), checkCount(t, checks(report).length)),
    el("span", {}, icon("info", 16), findingCount(t, findings(report).length))
  );
}

function hardware(t) {
  const latest = state.reports[0];
  return [
    heading(t.hardware, t.hardwareSubtitle, scanButton(t)),
    el("section", { className: "resource-section" },
      sectionHead(t.resources, latest
        ? el("time", { className: "section-date", datetime: latest.timestamp }, dateLabel(latest.timestamp, preferences.language)) : null),
      metricCards(latest, t, preferences.language)),
    componentDetails(latest, t, preferences.language),
    trendPanel(state.reports, t, preferences.language)
  ];
}

function history(t) {
  return [heading(t.history, t.historySubtitle),
    el("section", { className: "card panel" },
      sectionHead(t.reportHistory, null),
      reportRows(state.reports, t, preferences.language, showReport)
    )];
}

function reportPage(t) {
  const report = state.report;
  if (!report) return history(t);
  return [
    heading(t.reportTitle, t.reportSubtitle, button(t.back, "back", () => returnToHistory(report))),
    reportSummary(t, report),
    metricCards(report, t, preferences.language),
    diagnosticDetails(report, t, preferences.language)
  ];
}

function recovery(t) {
  const health = state.recovery;
  const recoveryKey = health?.state ?? "recoveryUnknown";
  const healthy = recoveryKey === "healthy";
  const usesBackup = health?.can_repair === true;
  const description = recoveryKey === "missing" && !usesBackup ? t.recoverMissingDetail : t[`${recoveryKey}Detail`];
  return [
    heading(t.recovery, t.recoverySubtitle,
      button(t.checkAgain, state.activity === "refresh" ? "spin" : "recovery", refresh,
        { disabled: state.activity !== null, kind: state.activity === "refresh" ? "secondary is-busy" : "secondary" })),
    el("section", { className: "card panel" }, sectionHead(t.recoveryStatus, null),
      el("div", { className: "recovery-state" }, icon(healthy ? "shield" : "info", 27), el("div", {},
        badge(t[recoveryKey], healthy ? "good" : usesBackup ? "caution" : "neutral"), el("p", {}, description)))),
    el("section", { className: "card panel" },
      sectionHead(usesBackup ? t.repairAvailable : t.repairUnavailable, null,
        usesBackup ? t.repairAvailableDetail : t.repairUnavailableDetail),
      usesBackup ? button(state.activity === "repair" ? t.repairRunning : t.repairTitle,
        state.activity === "repair" ? "spin" : "recovery", askRepair, {
          kind: state.activity === "repair" ? "primary is-busy" : "primary", disabled: state.activity !== null
        }) : null)
  ];
}

function preferenceRow(label, description, input) {
  return el("div", { className: "preference-row" },
    el("div", {}, el("label", { for: input.id }, label), description ? el("p", {}, description) : null),
    input);
}

function selectPreference(key, choices) {
  const select = el("select", { id: `preference-${key}` },
    choices.map(([value, text]) => el("option", { value, selected: preferences[key] === value }, text)));
  select.addEventListener("change", () => changePreference(key, select.value, select.id));
  return select;
}

function settings(t) {
  const lang = selectPreference("language", [["fr", "Français"], ["en", "English"]]);
  const theme = selectPreference("theme", [["dark", t.dark], ["light", t.light], ["system", t.system]]);
  const motion = el("input", { id: "preference-motion", type: "checkbox", checked: preferences.reduceMotion });
  motion.addEventListener("change", () => changePreference("reduceMotion", motion.checked, motion.id));
  return [
    heading(t.settings, t.settingsSubtitle),
    el("section", { className: "card panel" }, sectionHead(t.appearance, null),
      preferenceRow(t.theme, t.themeDescription, theme),
      preferenceRow(t.interfaceLanguage, null, lang),
      preferenceRow(t.animations, t.animationDescription, motion)),
    monitoringPanel({ language: preferences.language, invoke, openPlans: () => show("subscriptions") })
  ];
}

function render() {
  const t = copy();
  syncToast(t);
  document.documentElement.lang = preferences.language;
  document.documentElement.dataset.mode = preferences.mode;
  document.documentElement.dataset.reduceMotion = String(preferences.reduceMotion);
  document.querySelector("#shell").classList.toggle("sidebar-collapsed", preferences.collapsed);
  document.querySelector("#skip-link").textContent = t.skip;
  setTheme();
  sidebarUI(t);
  toolbarUI(t);
  const body = views.get(state.route)(t);
  page.replaceChildren(...[body[0], errorBanner(t),
    state.activity === "initialize" ? el("p", { className: "notice initial-info", role: "status" }, icon("spin", 17), t.initializing) : null,
    ...body.slice(1)].filter(Boolean));
}

function normalize(text) {
  return text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

function openSearch() {
  const t = copy();
  const latest = state.reports[0];
  const searchInput = el("input", { type: "search", id: "search-query", placeholder: t.searchPlaceholder, "aria-label": t.search, autofocus: true });
  const results = el("div", { className: "search-results" });
  const groups = [
    [t.searchPages, routes.map(({ key, symbol }) => [{ text: t[key] }, symbol, () => show(key)])],
    [t.searchReport, [
      ...findings(latest).map(entry => [reportSnippet(entry, "title"), "warning",
        () => showDetail(`finding-${entry.index}`)]),
      ...checks(latest).map((entry, index) => [reportSnippet(entry, "name"), "list",
        () => showDetail(`check-${index}`)])
    ]]
  ];
  const update = () => {
    const term = normalize(searchInput.value.trim());
    const groupedResults = groups.map(([label, items]) => {
      const matches = items.filter(([snippet]) => normalize(snippet.text).includes(term));
      if (!matches.length) return null;
      return el("section", {}, el("h3", {}, label),
        matches.map(([snippet, symbol, action]) =>
          button(snippet.text, symbol, () => { searchDialog.close(); action(); },
            { kind: "search-result", lang: snippet.lang })));
    });
    results.replaceChildren(...(groupedResults.some(Boolean) ? groupedResults.filter(Boolean) : [emptyLine("search", t.searchEmpty)]));
  };
  searchInput.addEventListener("input", update);
  searchInput.addEventListener("keydown", event => {
    const first = results.querySelector("button");
    if (!first) return;
    if (event.key === "Enter") {
      event.preventDefault();
      first.click();
    } else if (event.key === "ArrowDown") {
      event.preventDefault();
      first.focus();
    }
  });
  results.addEventListener("keydown", event => {
    if (!["ArrowDown", "ArrowUp"].includes(event.key)) return;
    const choices = Array.from(results.querySelectorAll("button"));
    const step = event.key === "ArrowDown" ? 1 : -1;
    const currentIndex = choices.indexOf(document.activeElement);
    if (currentIndex < 0) return;
    event.preventDefault();
    (choices[currentIndex + step] ?? searchInput).focus();
  });
  searchDialog.setAttribute("aria-labelledby", "search-title");
  searchDialog.replaceChildren(el("header", { className: "dialog-head" },
    el("h2", { id: "search-title" }, t.search),
    button(t.close, "close", () => searchDialog.close(), { kind: "quiet", iconOnly: true })),
    el("div", { className: "search-field" }, icon("search", 19), searchInput),
    results);
  update();
  searchDialog.showModal();
}

function askRepair() {
  if (state.activity !== null || state.recovery?.can_repair !== true) return;
  const t = copy();
  repairDialog.setAttribute("aria-labelledby", "repair-title");
  repairDialog.setAttribute("aria-describedby", "repair-description");
  repairDialog.replaceChildren(
    el("header", { className: "dialog-head" }, el("h2", { id: "repair-title" }, t.repairTitle)),
    el("p", { id: "repair-description" }, t.repairConsent),
    el("div", { className: "dialog-actions" },
      button(t.cancel, null, () => repairDialog.close(), { autofocus: true }),
      button(t.repairConfirm, "recovery", () => { repairDialog.close(); void repairHistory(); }, { kind: "primary" })));
  repairDialog.showModal();
}

function recoveryResult(result) {
  if (!result || !["healthy", "missing", "corrupt", "unrecoverable"].includes(result.state) ||
      typeof result.can_repair !== "boolean") throw new Error(copy().renderError);
  return result;
}

async function loadData() {
  const [historyResult, integrityResult] = await Promise.allSettled([
    Promise.resolve().then(() => invoke("history")),
    Promise.resolve().then(() => invoke("recovery_status"))
  ]);
  let error;
  try {
    if (integrityResult.status === "rejected") throw integrityResult.reason;
    state.recovery = recoveryResult(integrityResult.value);
  } catch (cause) {
    state.recovery = null;
    error = cause;
  }
  try {
    if (historyResult.status === "rejected") throw historyResult.reason;
    if (!Array.isArray(historyResult.value) || !historyResult.value.every(isReport)) throw new Error(copy().renderError);
    state.reports = historyResult.value;
    state.historyReadable = true;
  } catch (cause) {
    state.historyReadable = false;
    error ??= cause;
  }
  if (error !== undefined) throw error;
}

async function refresh() {
  if (state.activity !== null) return;
  state.activity = "refresh";
  state.error = null;
  render();
  try {
    await loadData();
  } catch (error) {
    fail(error, "refreshError");
  } finally {
    state.activity = null;
    render();
    if (state.route === "recovery") focusPage();
  }
}

async function runScan() {
  if (state.activity !== null) return;
  state.activity = "scan";
  state.error = null;
  status.textContent = copy().scanStartStatus;
  render();
  try {
    const level = preferences.mode === "advanced" ? scanLevel : "standard";
    const report = await invoke("scan", { level, groups: level === "custom" ? [...scanGroups] : [] });
    if (!isReport(report)) throw new Error(copy().renderError);
    state.reports = [report, ...state.reports.filter(item => item.timestamp !== report.timestamp)];
    notify("scanSuccess");
    try {
      await loadData();
    } catch (error) {
      fail(error, "refreshError");
    }
  } catch (error) {
    try {
      state.recovery = recoveryResult(await invoke("recovery_status"));
    } catch {
      // The scan error remains the primary failure.
    }
    fail(error, "scanError");
  } finally {
    state.activity = null;
    render();
    if (["overview", "hardware", "diagnostics"].includes(state.route)) focusPage();
  }
}

async function repairHistory() {
  if (state.activity !== null || state.recovery?.can_repair !== true) return;
  state.activity = "repair";
  state.error = null;
  status.textContent = copy().repairRunning;
  render();
  try {
    state.recovery = recoveryResult(await invoke("repair_history", { confirmed: true }));
    if (state.recovery.state !== "healthy") throw new Error(copy()[`${state.recovery.state}Detail`]);
    notify("repairDone");
    try {
      await loadData();
    } catch (error) {
      fail(error, "refreshError");
    }
  } catch (error) {
    try {
      state.recovery = recoveryResult(await invoke("recovery_status"));
    } catch {
      state.recovery = null;
    }
    fail(error, "repairError");
  } finally {
    state.activity = null;
    render();
    if (state.route === "recovery") focusPage();
  }
}

scheme.addEventListener("change", setTheme);
document.addEventListener("keydown", event => {
  if (event.ctrlKey && event.key.toLowerCase() === "k" && !document.querySelector("dialog[open]")) {
    event.preventDefault();
    openSearch();
  }
});

render();
void accountUI.load();
try {
  await loadData();
} catch (error) {
  fail(error, "bootError");
} finally {
  state.activity = null;
  render();
}
