/**
 * SystemWorks hardware scene. All geometry is local HTML/CSS, with no remote
 * textures, runtime downloads, third-party code or synthetic measurements.
 *
 * mountGraphics(container, { quality, data, language }) returns
 * { destroy(), setQuality(level), updateData(hardware) }.
 */
import { classifyGpu, classifyStorage } from "./hardware-art.js";

const allowedQuality = new Set(["low", "balanced", "high"]);
const componentNames = {
  fr: { cpu: "Processeur", gpu: "Carte graphique", ram: "Mémoire", ssd: "Stockage", cooler: "Refroidissement", board: "Carte mère" },
  en: { cpu: "Processor", gpu: "Graphics card", ram: "Memory", ssd: "Storage", cooler: "Cooling", board: "Motherboard" }
};

const art = `
  <div class="swg-aura swg-aura-one" aria-hidden="true"></div>
  <div class="swg-aura swg-aura-two" aria-hidden="true"></div>
  <div class="swg-grid" aria-hidden="true"></div>
  <div class="swg-rig">
    <div class="swg-board swg-piece" aria-hidden="true">
      <div class="swg-board-circuit"></div>
      <div class="swg-board-logo">SW</div>
      <div class="swg-board-ports"></div>
    </div>
    <button class="swg-component swg-cpu" data-component="cpu" type="button" aria-label="CPU">
      <span class="swg-chip-base"></span><span class="swg-chip-die"></span>
      <span class="swg-chip-lid">CPU<span class="swg-chip-line"></span></span>
    </button>
    <button class="swg-component swg-gpu" data-component="gpu" type="button" aria-label="GPU">
      <span class="swg-gpu-board"></span><span class="swg-gpu-shell"></span>
      <span class="swg-fan swg-fan-one"></span><span class="swg-fan swg-fan-two"></span>
      <span class="swg-gpu-caption">GRAPHICS</span>
    </button>
    <button class="swg-component swg-ram swg-ram-one" data-component="ram" type="button" aria-label="RAM">
      <span class="swg-ram-board"></span><span class="swg-ram-chips"></span><span class="swg-ram-label">MEMORY</span>
    </button>
    <button class="swg-component swg-ram swg-ram-two" data-component="ram" type="button" aria-label="RAM">
      <span class="swg-ram-board"></span><span class="swg-ram-chips"></span>
    </button>
    <button class="swg-component swg-ssd" data-component="ssd" type="button" aria-label="SSD">
      <span class="swg-ssd-board"></span><span class="swg-ssd-chip"></span><span class="swg-ssd-label">SSD</span>
    </button>
    <button class="swg-component swg-cooler" data-component="cooler" type="button" aria-label="Cooling">
      <span class="swg-cooler-fin"></span><span class="swg-cooler-fan"></span><span class="swg-cooler-hub"></span>
    </button>
    <span class="swg-signal swg-signal-one" aria-hidden="true"></span><span class="swg-signal swg-signal-two" aria-hidden="true"></span>
  </div>
  <div class="swg-overlay" aria-live="polite">
    <span class="swg-overlay-index">SYSTEMWORKS / 01</span>
    <strong class="swg-overlay-title"></strong>
    <span class="swg-overlay-detail"></span>
  </div>
  <div class="swg-corner swg-corner-tl"></div><div class="swg-corner swg-corner-br"></div>
`;

function concise(value, max = 70) {
  return typeof value === "string" ? value.trim().slice(0, max) : "";
}

function gib(value, language) {
  return Number.isFinite(value) && value > 0
    ? `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1073741824)} GiB`
    : "";
}

export function mountGraphics(container, { quality = "balanced", data = {}, language = "fr" } = {}) {
  if (!(container instanceof HTMLElement)) throw new TypeError("Graphics container must be an HTMLElement");
  const lang = language === "en" ? "en" : "fr";
  const names = componentNames[lang];
  const root = document.createElement("section");
  root.className = "swg-scene";
  root.setAttribute("aria-label", lang === "fr" ? "Vue interactive des composants du PC" : "Interactive PC components view");
  root.innerHTML = art;
  container.append(root);

  const title = root.querySelector(".swg-overlay-title");
  const detail = root.querySelector(".swg-overlay-detail");
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
  let hardware = data && typeof data === "object" ? data : {};
  let requestedQuality = ["auto", "off", ...allowedQuality].includes(quality) ? quality : "auto";
  let activeComponent = "";
  let visible = true;
  let frame = 0;
  let destroyed = false;
  let pointerX = 0;
  let pointerY = 0;
  let gpuType = "generic";
  let storageType = "generic";

  function syncHardwareType() {
    gpuType = classifyGpu(hardware.gpu_name);
    storageType = classifyStorage(hardware.disk_models);
    root.dataset.gpuType = gpuType;
    root.dataset.storageType = storageType;
    root.querySelector(".swg-gpu-caption").textContent = gpuType === "integrated" ? "iGPU" : gpuType === "discrete" ? "GPU" : "GRAPHICS";
    root.querySelector(".swg-ssd-label").textContent = storageType === "generic" ? "DRIVE" : storageType === "hdd" ? "HDD" : storageType.toUpperCase();
  }

  function describe(key) {
    if (key === "cpu") return concise(hardware.cpu_name) || names.cpu;
    if (key === "gpu") return concise(hardware.gpu_name) || (lang === "fr" ? "Schéma générique" : "Generic illustration");
    if (key === "ram") return gib(hardware.memory_total_bytes, lang) || names.ram;
    if (key === "ssd") return storageType === "generic"
      ? (lang === "fr" ? "Schéma générique" : "Generic illustration")
      : gib(hardware.disk_total_bytes, lang) || names.ssd;
    return names[key] || "";
  }

  function showComponent(key) {
    activeComponent = key;
    root.dataset.component = key;
    title.textContent = key ? names[key] : (lang === "fr" ? "Votre système" : "Your system");
    detail.textContent = key ? describe(key) : (lang === "fr" ? "Explorez les composants" : "Explore the components");
  }

  function effectiveQuality() {
    const configured = document.documentElement.dataset.graphicsQuality;
    const level = ["auto", "off", ...allowedQuality].includes(configured) ? configured : requestedQuality;
    if (level === "off") return "off";
    return !visible || reduced.matches || document.documentElement.dataset.reduceMotion === "true"
      ? "low" : level === "auto" ? "balanced" : level;
  }

  function syncQuality() {
    const level = effectiveQuality();
    root.dataset.quality = level;
    root.hidden = level === "off";
    container.hidden = level === "off";
    if (level === "low") {
      root.style.setProperty("--swg-rotate-x", "0deg");
      root.style.setProperty("--swg-rotate-y", "0deg");
    }
  }

  function applyPointer() {
    frame = 0;
    if (destroyed || effectiveQuality() === "low") return;
    root.style.setProperty("--swg-rotate-y", `${(pointerX * 7).toFixed(2)}deg`);
    root.style.setProperty("--swg-rotate-x", `${(-pointerY * 5).toFixed(2)}deg`);
    root.style.setProperty("--swg-light-x", `${((pointerX + 1) * 50).toFixed(1)}%`);
    root.style.setProperty("--swg-light-y", `${((pointerY + 1) * 50).toFixed(1)}%`);
  }

  function onMove(event) {
    if (effectiveQuality() === "low") return;
    const rect = root.getBoundingClientRect();
    pointerX = Math.max(-1, Math.min(1, 2 * (event.clientX - rect.left) / rect.width - 1));
    pointerY = Math.max(-1, Math.min(1, 2 * (event.clientY - rect.top) / rect.height - 1));
    if (!frame) frame = requestAnimationFrame(applyPointer);
  }

  function onEnter(event) {
    const component = event.target.closest(".swg-component");
    if (component && root.contains(component)) showComponent(component.dataset.component);
  }

  function onLeave(event) {
    if (event.relatedTarget && root.contains(event.relatedTarget)) return;
    root.classList.remove("swg-open");
    showComponent("");
    pointerX = 0;
    pointerY = 0;
    if (!frame) frame = requestAnimationFrame(applyPointer);
  }

  function onFocus(event) {
    const component = event.target.closest(".swg-component");
    if (component) { root.classList.add("swg-open"); showComponent(component.dataset.component); }
  }

  function onBlur(event) {
    if (event.relatedTarget && root.contains(event.relatedTarget)) return;
    root.classList.remove("swg-open");
    showComponent("");
  }

  root.addEventListener("pointermove", onMove, { passive: true });
  root.addEventListener("pointerover", onEnter);
  root.addEventListener("pointerout", event => {
    if (event.target.closest(".swg-component") && !event.relatedTarget?.closest?.(".swg-component")) showComponent("");
  });
  root.addEventListener("pointerenter", () => root.classList.add("swg-open"));
  root.addEventListener("pointerleave", onLeave);
  root.addEventListener("focusin", onFocus);
  root.addEventListener("focusout", onBlur);
  const onReducedChange = () => syncQuality();
  reduced.addEventListener("change", onReducedChange);
  const qualityObserver = new MutationObserver(syncQuality);
  qualityObserver.observe(document.documentElement, { attributes: true, attributeFilter: ["data-graphics-quality", "data-reduce-motion"] });
  const observer = typeof IntersectionObserver === "function"
    ? new IntersectionObserver(entries => { visible = entries[0]?.isIntersecting ?? true; syncQuality(); }, { threshold: 0.01 })
    : null;
  observer?.observe(root);
  syncHardwareType();
  showComponent("");
  for (const component of root.querySelectorAll(".swg-component")) {
    component.setAttribute("aria-label", names[component.dataset.component]);
  }
  syncQuality();

  return {
    updateData(next) { hardware = next && typeof next === "object" ? next : {}; syncHardwareType(); showComponent(activeComponent); },
    setQuality(next) { requestedQuality = ["auto", "off", ...allowedQuality].includes(next) ? next : "auto"; syncQuality(); },
    destroy() {
      if (destroyed) return;
      destroyed = true;
      if (frame) cancelAnimationFrame(frame);
      observer?.disconnect();
      qualityObserver.disconnect();
      reduced.removeEventListener("change", onReducedChange);
      root.remove();
      container.hidden = false;
    }
  };
}
