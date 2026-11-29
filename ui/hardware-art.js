/* Original, local-only hardware illustrations. Values always come from the report.
 * These are explanatory drawings, never claims about an exact physical model. */

const labels = {
  fr: {
    cpu: "Processeur", gpu: "Images", memory: "Mémoire", disk: "Espace",
    used: "Utilisé", unavailable: "Non mesuré", example: "Image d’exemple",
    integrated: "Intégré", discrete: "Carte dédiée", nvme: "NVMe", ssd: "SSD", hdd: "Disque dur"
  },
  en: {
    cpu: "Processor", gpu: "Graphics", memory: "Memory", disk: "Space",
    used: "In use", unavailable: "Not measured", example: "Example image",
    integrated: "Built in", discrete: "Separate card", nvme: "NVMe", ssd: "SSD", hdd: "Hard drive"
  }
};

export function classifyGpu(name) {
  if (typeof name !== "string" || !name.trim()) return "generic";
  if (/\bIntel(?:\(R\))?\s+(?:UHD|HD|Iris(?:\s+Xe|\s+Plus)?)\s+Graphics\b/i.test(name) ||
      /\b(?:AMD\s+)?Radeon(?:\(TM\))?\s+Vega\s+(?:3|5|6|7|8|10|11)\s+Graphics\b/i.test(name)) return "integrated";
  if (/\b(?:GeForce\s+(?:RTX|GTX)|Radeon\s+RX\s*\d{3,4}|Intel\s+Arc\s+A\d{3})\b/i.test(name)) return "discrete";
  return "generic";
}

export function classifyStorage(models) {
  // The report lists disks, but does not map each model to the Windows volume.
  // Only a single explicitly described disk can qualify the illustration.
  if (!Array.isArray(models) || models.length !== 1 || typeof models[0] !== "string") return "generic";
  const model = models[0];
  if (/\bNVMe\b/i.test(model)) return "nvme";
  if (/\bSSD\b/i.test(model)) return "ssd";
  if (/\b(?:HDD|hard\s+disk)\b/i.test(model)) return "hdd";
  return "generic";
}

const illustrations = {
  cpu: `<span class="hva-chip-socket"></span><span class="hva-chip-pins"></span><span class="hva-chip-die"></span><span class="hva-chip-lid"><i></i></span>`,
  integrated: `<span class="hva-igpu-base"></span><span class="hva-igpu-traces"></span><span class="hva-igpu-die"></span><span class="hva-igpu-glass"></span>`,
  discrete: `<span class="hva-gpu-board"></span><span class="hva-gpu-fins"></span><span class="hva-gpu-shell"></span><span class="hva-gpu-fan hva-gpu-fan-a"></span><span class="hva-gpu-fan hva-gpu-fan-b"></span>`,
  generic: `<span class="hva-igpu-base"></span><span class="hva-igpu-traces"></span><span class="hva-igpu-die"></span><span class="hva-igpu-glass"></span>`,
  ram: `<span class="hva-ram-stick hva-ram-one"><i></i></span><span class="hva-ram-stick hva-ram-two"><i></i></span>`,
  nvme: `<span class="hva-drive-board"></span><span class="hva-drive-chips"></span><span class="hva-drive-connector"></span>`,
  ssd: `<span class="hva-drive-board"></span><span class="hva-drive-chips"></span><span class="hva-drive-connector"></span>`,
  storageGeneric: `<span class="hva-neutral-case"></span><span class="hva-neutral-layer"></span><span class="hva-neutral-light"></span>`,
  hdd: `<span class="hva-hdd-base"></span><span class="hva-hdd-platter"></span><span class="hva-hdd-arm"></span>`
};

function cardType(card) {
  return ["cpu", "gpu", "memory", "disk"].find(type => card.classList.contains(type));
}

function formFor(type, hardware) {
  if (type === "gpu") return classifyGpu(hardware?.gpu_name);
  if (type === "disk") return classifyStorage(hardware?.disk_models);
  if (type === "memory") return "ram";
  return "cpu";
}

function loadPercent(text) {
  const value = Number.parseFloat(String(text).replace(/\s/g, "").replace(",", "."));
  return Number.isFinite(value) && value >= 0 && value <= 100 ? value : null;
}

export function decorateMetricCards(cards, hardware = {}, language = "fr") {
  if (!(cards instanceof HTMLElement)) return cards;
  const t = labels[language === "en" ? "en" : "fr"];
  for (const card of cards.children) {
    const type = cardType(card);
    if (!type || card.classList.contains("metric-illustrated")) continue;
    const readout = card.querySelector(".metric-readout");
    const heading = card.querySelector(".metric-heading h3");
    if (!readout || !heading) continue;
    const value = loadPercent(readout.querySelector("strong")?.textContent);
    const form = formFor(type, hardware);
    const stage = document.createElement("div");
    stage.className = `hva-stage hva-${type}`;
    stage.style.setProperty("--hva-fill", `${value ?? 0}%`);
    stage.setAttribute("data-illustration", form);
    const figure = document.createElement("div");
    figure.className = `hva-figure hva-figure-${form}`;
    figure.setAttribute("aria-hidden", "true");
    figure.innerHTML = type === "disk" && form === "generic" ? illustrations.storageGeneric : illustrations[form];
    const signal = document.createElement("span");
    signal.className = "hva-signal";
    signal.setAttribute("aria-hidden", "true");
    const note = document.createElement("span");
    note.className = "hva-note";
    note.textContent = type === "gpu" && form === "integrated" ? t.integrated
      : type === "gpu" && form === "discrete" ? t.discrete
      : type === "disk" && form !== "generic" ? t[form]
      : t.example;
    if (note.textContent === t.example) note.classList.add("hva-generic");
    const previousBody = card.querySelector(".metric-body");
    previousBody?.remove();
    readout.querySelector("span").textContent = value === null ? t.unavailable : t.used;
    stage.append(figure, readout, signal, note);
    const detail = card.querySelector(".metric-detail");
    card.insertBefore(stage, detail);
    heading.textContent = t[type];
    card.classList.add("metric-illustrated");
    card.dataset.hardwareForm = form;
    card.dataset.measurement = value === null ? "unavailable" : "measured";
    // The exact device name remains in Details; the compact card is readable
    // without knowing CPU/GPU/SSD terminology.
    const onEnter = () => card.classList.add("hva-active");
    const onLeave = () => card.classList.remove("hva-active");
    card.addEventListener("pointerenter", onEnter);
    card.addEventListener("pointerleave", onLeave);
    card.addEventListener("focusin", onEnter);
    card.addEventListener("focusout", event => {
      if (!card.contains(event.relatedTarget)) onLeave();
    });
    card.addEventListener("pointermove", event => {
      if (document.documentElement.dataset.graphicsQuality === "off" ||
          document.documentElement.dataset.graphicsQuality === "low" ||
          document.documentElement.dataset.reduceMotion === "true") return;
      const bounds = card.getBoundingClientRect();
      stage.style.setProperty("--hva-light-x", `${Math.round((event.clientX - bounds.left) / bounds.width * 100)}%`);
      stage.style.setProperty("--hva-light-y", `${Math.round((event.clientY - bounds.top) / bounds.height * 100)}%`);
    }, { passive: true });
  }
  return cards;
}
