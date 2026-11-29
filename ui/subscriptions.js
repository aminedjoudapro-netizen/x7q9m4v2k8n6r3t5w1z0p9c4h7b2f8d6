import { badge, button, el } from "./elements.js";
import { icon } from "./icons.js";

const plans = {
  Free: ["Comprenez l’état de votre PC grâce aux diagnostics essentiels.", "Understand your PC’s health with essential diagnostics."],
  Standard: ["Entretenez facilement votre ordinateur et corrigez les problèmes courants.", "Maintain your computer and resolve common issues."],
  Advanced: ["Améliorez la fiabilité et surveillez les performances de votre PC.", "Improve reliability and monitor your PC’s performance."],
  Professional: ["Exploitez des outils avancés pour diagnostiquer et entretenir vos systèmes.", "Use advanced tools to diagnose and maintain your systems."],
  "Business Standard": ["Analysez et entretenez le poste sur lequel la licence est activée.", "Analyze and maintain the PC where the license is activated."],
  "Business Premium": ["Consultez le diagnostic avancé et la surveillance locale du poste.", "Use advanced diagnostics and local monitoring on the licensed PC."],
  Enterprise: ["Offre sur devis pour les organisations. Les fonctions disponibles s’exécutent sur ce poste.", "Custom pricing for organizations. Available tools run on this device."]
};

const features = [
  { keys: ["diagnostics.basic"], labels: ["Diagnostics essentiels et rapports locaux", "Essential diagnostics and local reports"], base: true },
  { keys: ["repairs.guided"], labels: ["Récupération de l’historique et investigations guidées", "History recovery and guided investigations"], base: true },
  { keys: ["dns_repair", "repairs.dns", "repairs.dns_cache"], labels: ["Vidage ciblé du cache DNS", "Targeted DNS cache clearing"] },
  { keys: ["optimization_snapshot", "optimization.snapshot"], labels: ["Relevé de mémoire des processus", "Process memory snapshot"] },
  { keys: ["performance_sample", "monitoring.session"], labels: ["Surveillance CPU et GPU en session", "CPU and GPU session monitoring"] },
  { keys: ["performance_sample", "gaming.session"], labels: ["Relevés système pendant le jeu", "System readings during gaming"] },
  { keys: ["repairs.services"], labels: ["Démarrage guidé des services admissibles", "Guided start of eligible services"] },
  { keys: ["optimization.cleanup"], labels: ["Nettoyage des copies temporaires de rapports", "Cleanup of temporary report copies"] },
  { keys: ["diagnostics.deep"], labels: ["Analyse Windows approfondie", "Deep Windows scan"] },
  { keys: ["advanced_correlation", "diagnostics.advanced"], labels: ["Analyse complète et rapprochement des événements d’arrêt", "Full scan and restart event correlation"] },
  { keys: ["reports.export"], labels: ["Export des rapports", "Report export"] },
  { keys: ["monitoring.background"], labels: ["Surveillance en arrière-plan", "Background monitoring"] },
  { keys: ["business.devices"], labels: ["Console multiposte", "Multi-device console"], planned: true },
  { keys: ["business.policies"], labels: ["Politiques centralisées", "Centralized policies"], planned: true },
  { keys: ["enterprise.deployment"], labels: ["Déploiement d’entreprise", "Enterprise deployment"], planned: true }
];

const copy = {
  fr: {
    title: "Abonnements", subtitle: "Comparez les offres et gérez la licence de ce poste.",
    current: "Offre actuelle", active: "Licence de ce poste", unknown: "Statut indisponible",
    loading: "Chargement des tarifs…", catalogError: "Les tarifs sont indisponibles.", retry: "Réessayer",
    month: "Mensuel", year: "Annuel", periods: "Période tarifaire", currency: "Tarifs provisoires en euros.",
    categories: "Catégorie d’offres", personal: "Particuliers", organization: "Entreprises",
    monthUnit: "par mois", yearUnit: "par an", quote: "Sur devis", prices: "Tarifs des offres",
    savings: "Économie avec l’annuel", saveYear: price => `${price} économisés par an`,
    savingsBasis: "Écart par rapport à douze paiements mensuels.",
    addedBenefits: "Disponible à partir de cette offre",
    comparison: "Comparer les offres", comparisonHint: "Droits disponibles et limites de cette version.",
    benefit: "Fonctionnalité", included: "Inclus", absent: "Non inclus", planned: "À venir", toConfirm: "À confirmer",
    noSpec: "Nombre d’appareils à confirmer", perDevice: "Licence hors ligne liée à un poste",
    freeDevice: "Un poste", limits: "Limites", devices: "Appareils",
    localOnly: "Les mesures sont locales. Les FPS par jeu sont indisponibles.",
    freeLimit: "Les relevés premium et le vidage DNS demandent une licence éligible.",
    businessLimit: "Console multiposte indisponible dans cette version.",
    noCheckout: "L’achat et la facturation seront disponibles après lancement commercial. Vous pouvez activer une licence signée hors ligne.",
    expires: "Expire le", openDiagnostics: "Ouvrir les diagnostics", activate: "Activer une licence",
    details: name => "Détails · " + name, close: "Fermer", benefitsUnavailable: "Les droits de cette offre sont indisponibles.",
    history: "Historique des licences", expired: "Licence expirée", expiresSoon: "Cette licence expire prochainement.",
    pastPlan: "Offre", endDate: "Expiration", trial: "Essai en cours", trialExpired: "L’essai a expiré.",
    trialConsumed: "L’essai de ce poste a déjà été utilisé.", trialAvailable: "Un essai gratuit est disponible dans les vues éligibles.",
    trials: "Découvrir les essais", monitoring: "Surveillance", optimization: "Optimisation"
  },
  en: {
    title: "Subscriptions", subtitle: "Compare plans and manage the license on this device.",
    current: "Current plan", active: "License on this device", unknown: "Status unavailable",
    loading: "Loading pricing…", catalogError: "Pricing is unavailable.", retry: "Try again",
    month: "Monthly", year: "Annual", periods: "Billing period", currency: "Provisional prices in euros.",
    categories: "Plan category", personal: "Individuals", organization: "Businesses",
    monthUnit: "per month", yearUnit: "per year", quote: "By quote", prices: "Plan pricing",
    savings: "Annual savings", saveYear: price => `Save ${price} per year`,
    savingsBasis: "Compared with twelve monthly payments.",
    addedBenefits: "Available from this plan",
    comparison: "Compare plans", comparisonHint: "Available features and limits of this version.",
    benefit: "Feature", included: "Included", absent: "Not included", planned: "Planned", toConfirm: "To be confirmed",
    noSpec: "Number of devices to be confirmed", perDevice: "Offline license tied to one device",
    freeDevice: "One device", limits: "Limits", devices: "Devices",
    localOnly: "Measurements are local. Per-game FPS is unavailable.",
    freeLimit: "Premium readings and DNS cache clearing require an eligible license.",
    businessLimit: "The multi-device console is unavailable in this version.",
    noCheckout: "Purchasing and billing will become available after commercial launch. You can activate a signed license offline.",
    expires: "Expires", openDiagnostics: "Open diagnostics", activate: "Activate a license",
    details: name => "Details · " + name, close: "Close", benefitsUnavailable: "This plan’s entitlements are unavailable.",
    history: "License history", expired: "License expired", expiresSoon: "This license is expiring soon.",
    pastPlan: "Plan", endDate: "Expiration", trial: "Trial in progress", trialExpired: "The trial has expired.",
    trialConsumed: "The trial on this device has already been used.", trialAvailable: "A free trial is available in eligible views.",
    trials: "Explore trials", monitoring: "Monitoring", optimization: "Optimization"
  }
};

let period = "monthly";
let selectedCategory;

export function subscriptionsTitle(language) {
  return copy[language]?.title ?? copy.fr.title;
}

function displayPrice(cents, language, quote) {
  if (cents === null) return quote;
  if (!Number.isSafeInteger(cents) || cents < 0) return "—";
  const digits = cents % 100 ? 2 : 0;
  const locale = language === "fr" ? "fr-FR" : "en-IE";
  return new Intl.NumberFormat(locale, { style: "currency", currency: "EUR",
    minimumFractionDigits: digits, maximumFractionDigits: digits }).format(cents / 100);
}

function catalogRows(catalog) {
  const rows = catalog?.plans;
  if (catalog?.currency !== "EUR" || !Array.isArray(rows) || rows.length !== Object.keys(plans).length) return null;
  const byName = new Map(rows.map(row => [row?.name, row]));
  if (!Object.keys(plans).every(name => byName.has(name))) return null;
  for (const [name, row] of byName) {
    for (const amount of [row.monthlyCents, row.annualCents]) {
      const valid = Number.isSafeInteger(amount) && amount >= 0;
      if (name === "Enterprise" ? amount !== null : !valid) return null;
    }
  }
  return Object.keys(plans).map(name => byName.get(name));
}

function hasFeature(feature, rights) {
  return feature.base || (!feature.planned && !!rights && feature.keys.some(key => rights.includes(key)));
}

function rightsFor(matrix, name) {
  return matrix && Object.hasOwn(matrix, name) && Array.isArray(matrix[name]) ? matrix[name] : null;
}

function dates(value, language) {
  if (typeof value !== "string" || Number.isNaN(Date.parse(value))) return null;
  return el("time", { datetime: value }, new Intl.DateTimeFormat(language, { dateStyle: "medium" }).format(new Date(value)));
}

function historyTable(history, t, language) {
  if (!Array.isArray(history)) return null;
  const rows = history.filter(row => row && Object.hasOwn(plans, row.plan) && dates(row.expires, language));
  if (!rows.length) return null;
  return el("section", { className: "card panel subscription-history" },
    el("h2", { id: "subscription-history-heading" }, t.history),
    el("table", { className: "subscription-table", "aria-labelledby": "subscription-history-heading" },
      el("thead", {}, el("tr", {}, el("th", { scope: "col" }, t.pastPlan), el("th", { scope: "col" }, t.endDate))),
      el("tbody", {}, rows.map(row => el("tr", {},
        el("th", { scope: "row" }, row.plan), el("td", {}, dates(row.expires, language)))))));
}

function trialPanel(trial, t, language, show) {
  const titleByFeature = { "monitoring.session": t.monitoring, "optimization.snapshot": t.optimization };
  const routeByFeature = { "monitoring.session": "monitoring", "optimization.snapshot": "optimization" };
  if (trial?.status === "eligible" && Array.isArray(trial.options)) {
    const choices = trial.options.filter(feature => Object.hasOwn(routeByFeature, feature));
    if (!choices.length) return null;
    return el("section", { className: "card panel subscription-trial" }, el("h2", {}, t.trials),
      el("p", { className: "plan-muted" }, t.trialAvailable), el("div", { className: "center-actions" },
        choices.map(feature => button(titleByFeature[feature], "arrow", () => show(routeByFeature[feature])))));
  }
  if (trial?.status === "active" && Object.hasOwn(titleByFeature, trial.feature)) {
    const expiry = dates(trial.expires, language);
    return el("section", { className: "card panel subscription-trial" },
      el("h2", {}, t.trial), el("p", {}, titleByFeature[trial.feature]),
      expiry ? el("p", { className: "plan-muted" }, t.expires + " ", expiry) : null);
  }
  if (trial?.status === "expired" || trial?.status === "used") {
    return el("p", { className: "plan-muted" }, trial.status === "expired" ? t.trialExpired : t.trialConsumed);
  }
  return null;
}

function tierKind(name) {
  return ["Business Standard", "Business Premium", "Enterprise"].includes(name) ? "organization" : "personal";
}

function annualSavings(row) {
  if (row.monthlyCents === null || row.annualCents === null) return null;
  const fullYear = row.monthlyCents * 12;
  return Number.isSafeInteger(fullYear) ? Math.max(0, fullYear - row.annualCents) : null;
}

function deviceText(row, t) {
  if (Number.isSafeInteger(row.devices) && row.devices > 0) return String(row.devices);
  if (row.name === "Free") return t.freeDevice;
  return tierKind(row.name) === "personal" ? t.perDevice : t.noSpec;
}

function limitText(row, t) {
  if (tierKind(row.name) === "organization") return t.businessLimit;
  return row.name === "Free" ? t.freeLimit : t.localOnly;
}

function planPrices(row, language, t) {
  const savings = annualSavings(row);
  return el("dl", { className: "plan-prices" },
    [["monthly", t.month, t.monthUnit, row.monthlyCents], ["annual", t.year, t.yearUnit, row.annualCents]]
      .map(([key, label, unit, amount]) => el("div", { className: "plan-price", "data-period": key },
        el("dt", {}, label), el("dd", {}, el("strong", {}, displayPrice(amount, language, t.quote)),
          amount === null ? null : el("span", {}, unit)),
        key === "annual" && savings > 0 ? el("dd", { className: "plan-savings" },
          t.saveYear(displayPrice(savings, language, t.quote))) : null)));
}

function newToPlan(feature, row, matrix) {
  if (feature.base) return false;
  const earlier = Object.keys(plans).slice(0, Object.keys(plans).indexOf(row.name));
  return earlier.every(name => {
    const rights = rightsFor(matrix, name);
    return rights && !hasFeature(feature, rights);
  });
}

function benefits(row, matrix, language, t) {
  const rights = rightsFor(matrix, row.name);
  const known = features.filter(feature => hasFeature(feature, rights));
  const additions = new Set(known.filter(feature => newToPlan(feature, row, matrix)));
  const list = items => el("ul", { className: "plan-benefits" }, items.map(feature => el("li", {},
    icon("check", 16), feature.labels[language === "en" ? 1 : 0])));
  return [
    additions.size ? el("div", { className: "plan-additions" },
      el("p", { className: "plan-new-feature" }, t.addedBenefits), list([...additions])) : null,
    list(known.filter(feature => !additions.has(feature))),
    !rights && row.name !== "Free" ? el("p", { className: "plan-muted" }, t.benefitsUnavailable) : null
  ];
}

function offerButtonId(row) {
  return "subscription-offer-" + Object.keys(plans).indexOf(row.name);
}

function planCard(row, matrix, language, t, activePlan, actions) {
  const active = row.name === activePlan;
  return el("article", { className: `plan-card card ${tierKind(row.name)}${active ? " current" : ""}`,
    "data-plan": row.name },
    el("header", { className: "plan-card-heading" },
      el("h3", {}, row.name), active ? badge(t.current, "good") : null),
    el("p", { className: "plan-description" }, plans[row.name][language === "en" ? 1 : 0]),
    planPrices(row, language, t),
    row.name === "Free"
      ? button(t.openDiagnostics, "arrow", () => actions.show("diagnostics"), { kind: "secondary" })
      : button(t.details(row.name), "info", () => actions.details(row), { kind: "secondary", id: offerButtonId(row) }),
    benefits(row, matrix, language, t),
    el("dl", { className: "plan-constraints" }, el("div", {}, el("dt", {}, t.devices), el("dd", {}, deviceText(row, t))),
      el("div", {}, el("dt", {}, t.limits), el("dd", {}, limitText(row, t)))));
}

function comparison(rows, matrix, language, t) {
  const langIndex = language === "en" ? 1 : 0;
  const entries = [
    [t.month, row => displayPrice(row.monthlyCents, language, t.quote)],
    [t.year, row => displayPrice(row.annualCents, language, t.quote)],
    [t.savings, row => {
      const savings = annualSavings(row);
      return savings === null ? "—" : displayPrice(savings, language, t.quote);
    }],
    [t.devices, row => deviceText(row, t)],
    ...features.map(feature => [feature.labels[langIndex], row => {
      if (feature.planned) return t.planned;
      const rights = rightsFor(matrix, row.name);
      if (hasFeature(feature, rights)) return t.included;
      return rights ? t.absent : t.toConfirm;
    }])
  ];
  return el("section", { className: "card panel subscription-comparison" },
    el("h2", { id: "subscription-comparison-heading" }, t.comparison),
    el("p", { className: "plan-muted" }, t.comparisonHint),
    el("div", { className: "subscription-table-wrap", role: "region", tabindex: 0,
      "aria-labelledby": "subscription-comparison-heading" },
      el("table", { className: "subscription-table", "aria-labelledby": "subscription-comparison-heading" },
        el("thead", {}, el("tr", {}, el("th", { scope: "col" }, t.benefit),
          rows.map(row => el("th", { scope: "col" }, row.name)))),
        el("tbody", {}, entries.map(([label, value]) => el("tr", {}, el("th", { scope: "row" }, label),
          rows.map(row => el("td", {}, value(row)))))))));
}

function selector(name, title, options, selected, update) {
  return el("fieldset", { className: "subscription-period" }, el("legend", { className: "sr-only" }, title),
    options.map(([key, label]) => {
      const radio = el("input", { name, type: "radio", value: key, checked: selected === key });
      radio.addEventListener("change", () => update(key));
      return el("label", {}, radio, el("span", {}, label));
    }));
}

export function subscriptionView({ language, account, loading, retry, show, activate }) {
  const t = copy[language] ?? copy.fr;
  const catalog = account?.catalog;
  const rows = catalogRows(catalog);
  const matrix = account?.planFeatures ?? catalog?.planFeatures;
  const activePlan = Object.hasOwn(plans, account?.plan) ? account.plan : null;
  const expires = activePlan && dates(account.expires, language);
  const remaining = expires ? Date.parse(account.expires) - Date.now() : null;
  const reminder = account?.licenseStatus === "expired" || (expires && remaining <= 0)
    ? t.expired : expires && remaining <= 7 * 24 * 60 * 60 * 1000 ? t.expiresSoon : null;
  const heading = el("div", { className: "page-heading" },
    el("div", {}, el("h1", { tabindex: -1 }, t.title), el("p", {}, t.subtitle)),
    button(t.activate, "recovery", () => activate("subscriptions-activate"),
      { kind: "primary", id: "subscriptions-activate" }));
  const summary = el("section", { className: "card panel subscriptions-summary" },
    el("div", {}, el("h2", {}, t.active),
      activePlan ? badge(activePlan, "good") : el("p", { className: "plan-muted" }, t.unknown)),
    expires ? el("p", {}, t.expires + " ", expires) : null,
    reminder ? el("p", { className: "subscriptions-reminder", role: "status" }, icon("clock"), reminder) : null,
    el("p", { className: "plan-muted" }, t.noCheckout));
  if (!rows) {
    return [heading, el("div", { className: "subscriptions" }, summary,
      el("section", { className: "card panel subscription-error" },
        el("p", { role: loading ? "status" : "alert" }, loading ? t.loading : t.catalogError),
        !loading ? button(t.retry, "recovery", retry) : null))];
  }

  const detail = el("dialog", { className: "dialog subscription-detail", "aria-labelledby": "subscription-detail-heading" });
  const actions = {
    show,
    details(row) {
      detail.dataset.period = period;
      detail.replaceChildren(
        el("header", { className: "dialog-head" }, el("h2", { id: "subscription-detail-heading" }, row.name),
          button(t.close, "close", () => detail.close(), { kind: "quiet", iconOnly: true, autofocus: true })),
        el("p", { className: "plan-description" }, plans[row.name][language === "en" ? 1 : 0]),
        planPrices(row, language, t), ...benefits(row, matrix, language, t).filter(Boolean),
        el("p", { className: "plan-muted" }, deviceText(row, t)),
        el("p", { className: "plan-muted" }, limitText(row, t)),
        el("p", { className: "plan-muted" }, t.noCheckout),
        el("div", { className: "dialog-actions" }, button(t.activate, "recovery", () => {
          detail.close();
          activate(offerButtonId(row));
        }, { kind: "primary" })));
      detail.showModal();
    }
  };
  const category = selectedCategory ?? tierKind(activePlan);
  const categoryHeading = el("h2", { className: "subscription-category-heading" }, t[category]);
  const grid = el("div", { className: "subscriptions-grid", "data-period": period });
  const compare = el("div", { className: "subscription-compare-slot" });
  function showCategory(key) {
    categoryHeading.textContent = t[key];
    const group = rows.filter(row => tierKind(row.name) === key);
    grid.dataset.category = key;
    grid.replaceChildren(...group.map(row => planCard(row, matrix, language, t, activePlan, actions)));
    compare.replaceChildren(comparison(group, matrix, language, t));
  }
  showCategory(category);

  return [heading, el("div", { className: "subscriptions" }, summary, trialPanel(account?.trial, t, language, show),
    el("section", { className: "subscriptions-plans", "aria-label": t.prices },
      el("header", { className: "subscriptions-plan-controls" },
        selector("subscription-category", t.categories, [["personal", t.personal], ["organization", t.organization]],
          category, key => { selectedCategory = key; showCategory(key); }),
        selector("subscription-period", t.periods, [["monthly", t.month], ["annual", t.year]],
          period, key => { period = key; grid.dataset.period = key; })),
      categoryHeading, el("p", { className: "plan-muted" }, t.currency + " " + t.savingsBasis), grid),
    compare, historyTable(account?.licenseHistory, t, language), detail)];
}
