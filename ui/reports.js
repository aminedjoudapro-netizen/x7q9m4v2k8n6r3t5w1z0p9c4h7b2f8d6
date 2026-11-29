import { badge, el, emptyLine, sectionHead } from "./elements.js";
import { gauge, icon, svg } from "./icons.js";

const issueSeverities = new Set(["critical", "error", "warning"]);
const severityRank = { critical: 0, error: 1, warning: 2, info: 3 };
const tones = {
  critical: "danger", error: "danger", warning: "caution", info: "neutral",
  ok: "good", review: "caution", unavailable: "neutral", partial: "caution"
};

export const metrics = [
  { id: "cpu", icon: "cpu", label: "cpu", usage: "cpuUsed" },
  { id: "memory", icon: "ram", label: "memory", usage: "memoryUsed" },
  { id: "disk", icon: "disk", label: "disk", usage: "storageUsed" }
];

export function isReport(report) {
  return report && typeof report.timestamp === "string" &&
    !Number.isNaN(Date.parse(report.timestamp)) &&
    report.hardware && Array.isArray(report.diagnostics?.findings) &&
    Array.isArray(report.diagnostics?.checks);
}

export function findings(report) {
  return (report?.diagnostics.findings ?? [])
    .filter(finding => finding && typeof finding.title === "string")
    .map((finding, index) => ({ ...finding, index }))
    .sort((left, right) => (severityRank[left.severity] ?? 4) - (severityRank[right.severity] ?? 4));
}

export function checks(report) {
  return (report?.diagnostics.checks ?? [])
    .filter(check => check && typeof check.name === "string");
}

function translatedText(entry, key, language) {
  const localized = language === "fr" ? entry.fr?.[key] : undefined;
  return typeof localized === "string" && localized ? localized : undefined;
}

export function reportText(entry, key, language) {
  return translatedText(entry, key, language) ?? entry[key];
}

function reportField(tag, entry, key, language, { fallback, ...attributes } = {}) {
  const translated = translatedText(entry, key, language);
  const original = entry[key];
  const lang = language === "fr" && !translated && typeof original === "string" && original ? "en" : null;
  return el(tag, { ...attributes, lang }, translated ?? (original || fallback));
}

export function servicePlan(report) {
  const plan = report?.diagnostics?.service_plan;
  if (plan == null) return null;
  const rows = Array.isArray(plan.items) ? plan.items : [];
  const items = rows.filter(item => typeof item?.service === "string" && item.service &&
    Number.isInteger(item.exit) && item.exit > 0);
  const incomplete = !Array.isArray(plan.items) || items.length !== rows.length ||
    !Array.isArray(plan.unavailable) || plan.unavailable.length > 0;
  return { items, incomplete };
}

export function reportCoverage(report) {
  const statuses = checks(report).map(check => check.status);
  const plan = servicePlan(report);
  if (plan) statuses.push(plan.incomplete ? "partial" : "ok");
  const stability = report?.diagnostics?.stability;
  if (stability != null) statuses.push(stability.available === true ? "ok" : "unavailable");
  return { completed: statuses.filter(status => status === "ok" || status === "review").length,
    total: statuses.length };
}

export function reportState(report) {
  if (!report) return "pending";
  if (findings(report).some(finding => issueSeverities.has(finding.severity)) ||
      checks(report).some(check => check.status === "review") || servicePlan(report)?.items.length) return "review";
  const { completed, total } = reportCoverage(report);
  return !checks(report).length || completed < total ? "partial" : "clear";
}

export function reportBadge(state, t) {
  const options = {
    pending: ["statusPending", "neutral"],
    review: ["statusReview", "caution"],
    clear: ["statusClear", "good"],
    partial: ["statusPartial", "caution"]
  };
  const [label, tone] = options[state];
  return badge(t[label], tone);
}

export function findingCount(t, count) {
  return count === 1 ? t.singularFinding : t.pluralFindings(count);
}

export function checkCount(t, count) {
  return count === 1 ? t.singularCheck : t.pluralChecks(count);
}

export function dateLabel(timestamp, language) {
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" })
    .format(new Date(timestamp));
}

function toPercent(numerator, denominator) {
  if (Number.isFinite(numerator) && Number.isFinite(denominator) &&
      denominator > 0 && numerator >= 0 && numerator <= denominator) {
    return numerator / denominator * 100;
  }
  return null;
}

function snapshotValue(hardware, metric) {
  if (!hardware) return null;
  switch (metric) {
    case "cpu":
      return Number.isFinite(hardware.cpu_percent) && hardware.cpu_percent >= 0 &&
        hardware.cpu_percent <= 100 ? hardware.cpu_percent : null;
    case "memory":
      return toPercent(hardware.memory_used_bytes, hardware.memory_total_bytes);
    case "disk":
      if (!Number.isFinite(hardware.disk_free_bytes)) return null;
      return toPercent(hardware.disk_total_bytes - hardware.disk_free_bytes, hardware.disk_total_bytes);
    default:
      return null;
  }
}

function percentText(value, language) {
  return new Intl.NumberFormat(language, { style: "percent", maximumFractionDigits: 1 })
    .format(value / 100);
}

function sizeText(bytes, language) {
  const sizes = language === "fr" ? ["o", "Kio", "Mio", "Gio", "Tio"] : ["B", "KiB", "MiB", "GiB", "TiB"];
  let unit = 0;
  let quantity = bytes;
  while (quantity >= 1024 && unit < sizes.length - 1) {
    quantity /= 1024;
    unit += 1;
  }
  return new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(quantity) + "\u00a0" + sizes[unit];
}

function metricDetail(hardware, metric, measured, t, language) {
  if (metric === "cpu") return hardware?.cpu_name || t.cpuUsed;
  if (metric === "disk") {
    if (measured === null) return t.windowsVolume;
    return t.freeOf(sizeText(hardware.disk_free_bytes, language), sizeText(hardware.disk_total_bytes, language));
  }
  if (measured === null) return t.memoryUsed;
  return t.usedOf(sizeText(hardware.memory_used_bytes, language), sizeText(hardware.memory_total_bytes, language));
}

export function metricCards(report, t, language) {
  return el("div", { className: "metrics" }, metrics.map(metric => {
    const value = snapshotValue(report?.hardware, metric.id);
    return el("article", { className: `card metric ${metric.id}` },
      el("div", { className: "metric-heading" },
        el("span", { className: "tile-icon" }, icon(metric.icon)),
        el("h3", {}, t[metric.label])
      ),
      el("div", { className: "metric-body" },
        el("div", { className: "metric-readout" },
          el("strong", { className: value === null ? "metric-dash" : "" },
            value === null ? "—" : percentText(value, language)),
          el("span", {}, value === null ? t.unknown : t[metric.usage])
        ), gauge(value)
      ),
      el("p", { className: "metric-detail" }, metricDetail(report?.hardware, metric.id, value, t, language))
    );
  }));
}

export function diagnosticDetails(report, t, language) {
  const rows = findings(report);
  const checkRows = checks(report);
  const findingPanel = el("section", { className: "card panel" }, sectionHead(t.findingSection, null),
    rows.length ? el("div", { className: "detail-list" }, rows.map(entry => {
      const severity = t[entry.severity] ?? t.unknown;
      const impact = reportText(entry, "impact", language);
      return el("details", { className: "detail-row", id: `finding-${entry.index}` },
        el("summary", {}, reportField("span", entry, "title", language, { className: "detail-label" }),
          badge(severity, tones[entry.severity] ?? "neutral"), icon("chevron", 16)),
        el("dl", { className: "evidence" },
          el("dt", {}, t.evidence), reportField("dd", entry, "evidence", language, { fallback: t.unknown }),
          el("dt", {}, t.confidence), el("dd", {}, t[entry.confidence] ?? t.unknown),
          impact ? [el("dt", {}, t.impact), reportField("dd", entry, "impact", language)] : null,
          entry.cause === "undetermined" ? [el("dt", {}, t.cause), el("dd", {}, t.undetermined)] : null,
          el("dt", {}, t.recommendation),
          reportField("dd", entry, "recommendation", language, { fallback: t.noRecommendation })
        )
      );
    })) : emptyLine("info", t.noFindings));
  const checkPanel = el("section", { className: "card panel" }, sectionHead(t.checksSection, null),
    checkRows.length ? el("div", { className: "detail-list" }, checkRows.map((entry, index) =>
      el("details", { className: "detail-row", id: `check-${index}` },
        el("summary", {}, reportField("span", entry, "name", language, { className: "detail-label" }),
          badge(t[entry.status] ?? t.unknown, tones[entry.status] ?? "neutral"), icon("chevron", 16)),
        reportField("p", entry, "detail", language, { className: "evidence", fallback: t.unknown })
      ))) : emptyLine("list", t.noChecks));
  return el("div", { className: "section-stack" }, findingPanel, checkPanel,
    el("p", { className: "technical-note" }, icon("info", 16), t.technicalLanguage));
}

export function reportRows(reports, t, language, onOpen, compact = false) {
  if (!reports.length) return emptyLine("history", t.recentEmpty);
  return el("ul", { className: `report-list ${compact ? "compact" : ""}` },
    reports.map((report, index) => el("li", {},
      el("button", { type: "button", className: "report-row", id: `report-row-${index}`, onClick: () => onOpen(report) },
        el("span", { className: "tile-icon" }, icon("history", compact ? 16 : 20)),
        el("span", { className: "report-row-text" },
          el("time", { datetime: report.timestamp }, dateLabel(report.timestamp, language)),
          el("span", {}, findingCount(t, findings(report).length))
        ),
        compact ? null : reportBadge(reportState(report), t),
        icon("chevron", 17)
      )
    ))
  );
}

export function componentDetails(report, t, language) {
  const value = report?.hardware.temperature_c;
  const temperature = Number.isFinite(value)
    ? new Intl.NumberFormat(language, { style: "unit", unit: "celsius", maximumFractionDigits: 1 }).format(value)
    : t.unknown;
  const rows = [
    ["hardware", t.gpu, report?.hardware.gpu_name || t.unknown, t.gpuDetail],
    ["temp", t.temperature, temperature, t.tempDetail],
    ["disk", t.disk, t.windowsVolume, t.storageDetail]
  ];
  return el("section", { className: "card panel" }, sectionHead(t.hardwareDetails, null),
    el("dl", { className: "component-list" }, rows.map(([symbol, label, reading, description]) =>
      el("div", { className: "component-row" },
        el("span", { className: "tile-icon" }, icon(symbol)),
        el("dt", {}, label, el("span", {}, description)),
        el("dd", {}, reading)
      )
    ))
  );
}

export function trendPanel(reports, t, language) {
  const recent = reports.slice(0, 20).reverse();
  const firstMetric = metrics.find(metric =>
    recent.filter(report => snapshotValue(report.hardware, metric.id) !== null).length >= 2);
  if (!firstMetric) {
    return el("section", { className: "card panel" }, sectionHead(t.trendTitle, null),
      emptyLine("pulse", t.trendEmpty));
  }
  const choices = el("select", { id: "trend-metric" },
    metrics.map(metric => el("option", { value: metric.id, selected: metric.id === firstMetric.id }, t[metric.label])));
  const label = el("label", { className: "sr-only", for: "trend-metric" }, t.trendSelect);
  const content = el("div", { className: "trend-content" });

  function draw() {
    const values = recent.map(report => snapshotValue(report.hardware, choices.value));
    if (values.filter(value => value !== null).length < 2) {
      content.replaceChildren(emptyLine("pulse", t.trendEmpty));
      return;
    }

    const art = svg("svg", { class: "trend-graph", viewBox: "0 0 720 156", "aria-hidden": "true", preserveAspectRatio: "none" });
    const x = index => 16 + index * 688 / (values.length - 1);
    const y = value => 141 - value * 1.26;
    const points = values.map((value, index) => value === null ? null : [x(index), y(value)]);
    for (const level of [0, 25, 50, 75, 100]) {
      art.append(svg("line", { class: "chart-grid", x1: 16, x2: 704, y1: y(level), y2: y(level) }));
    }
    for (const [index, point] of points.entries()) {
      if (!point) continue;
      const [cx, cy] = point;
      const previous = points[index - 1];
      if (previous) {
        art.append(svg("line", { class: "chart-series", x1: previous[0], x2: cx, y1: previous[1], y2: cy }));
      }
      art.append(svg("circle", { class: "chart-dot", cx, cy, r: 3.5 }));
    }

    const marker = svg("circle", { class: "chart-marker", r: 6 });
    art.append(marker);
    const current = el("output", { for: "trend-point", className: "chart-output" });
    const slider = el("input", { type: "range", id: "trend-point", min: 0, max: values.length - 1, step: 1,
      value: values.length - 1, "aria-label": t.trendPoints });
    const showPoint = () => {
      const index = Number(slider.value);
      const value = values[index];
      const point = points[index];
      const label = value === null ? t.chartUnavailable : percentText(value, language);
      const date = dateLabel(recent[index].timestamp, language);
      current.replaceChildren(el("strong", {}, label), el("span", {}, date));
      slider.setAttribute("aria-valuetext", `${date} · ${label}`);
      marker.setAttribute("visibility", point ? "visible" : "hidden");
      if (point) {
        marker.setAttribute("cx", point[0]);
        marker.setAttribute("cy", point[1]);
      }
    };
    slider.addEventListener("input", showPoint);
    showPoint();
    const chartLabels = el("div", { className: "chart-labels", "aria-hidden": "true" },
      [100, 50, 0].map(value => el("span", {}, percentText(value, language))));
    content.replaceChildren(el("div", { className: "chart" }, chartLabels, art),
      el("div", { className: "chart-controls" }, slider, current));
  }

  choices.addEventListener("change", draw);
  draw();
  return el("section", { className: "card panel" },
    sectionHead(t.trendTitle, el("div", {}, label, choices), t.trendSubtitle), content);
}
