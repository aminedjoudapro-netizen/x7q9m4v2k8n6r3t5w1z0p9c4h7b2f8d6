const shapes = {
  "credit-card": '<rect x="3.5" y="5.5" width="17" height="13" rx="2"/><path d="M3.5 9.5h17m-13 5h4"/>',
  overview: '<rect x="3.5" y="3.5" width="7" height="7" rx="1.25"/><rect x="13.5" y="3.5" width="7" height="7" rx="1.25"/><rect x="3.5" y="13.5" width="7" height="7" rx="1.25"/><rect x="13.5" y="13.5" width="7" height="7" rx="1.25"/>',
  diagnostic: '<path d="M8 3.75H5.5a1.75 1.75 0 0 0-1.75 1.75V8m12.5-4.25h2.25A1.75 1.75 0 0 1 20.25 5.5V8M3.75 16v2.5a1.75 1.75 0 0 0 1.75 1.75H8m8.25 0h2.25a1.75 1.75 0 0 0 1.75-1.75V16M6.5 12h3l1.4-2.75 2.2 5.5 1.4-2.75h3"/>',
  hardware: '<rect x="4" y="4.5" width="16" height="12" rx="2"/><path d="m8 20 8 0m-4-3.5V20"/>',
  recovery: '<path d="M4 10.5a8 8 0 1 1 1.7 6.6M4 5v5.5h5m3-3v4.75l3 1.75"/>',
  history: '<path d="M7 3.5h7l4 4v12.25a.75.75 0 0 1-.75.75H6.75a.75.75 0 0 1-.75-.75V4.5a1 1 0 0 1 1-1Zm7 0v4h4M9 12h6m-6 4h6"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M9.2 4.9 10 3.25h4l.8 1.65 1.7.95 1.8-.13 2 3.48-1 1.55v2l1 1.55-2 3.48-1.8-.13-1.7.95-.8 1.65h-4l-.8-1.65-1.7-.95-1.8.13-2-3.48 1-1.55v-2l-1-1.55 2-3.48 1.8.13z"/>',
  panel: '<rect x="3.5" y="4.5" width="17" height="15" rx="2"/><path d="M9 4.5v15"/>',
  search: '<circle cx="10.75" cy="10.75" r="5.75"/><path d="m15 15 4 4"/>',
  chevron: '<path d="m9 6 6 6-6 6"/>',
  arrow: '<path d="M4.5 12h14m-5-5 5 5-5 5"/>',
  back: '<path d="M19.5 12h-14m5-5-5 5 5 5"/>',
  shield: '<path d="M12 3.3 5 6v5c0 4.2 2.5 7.5 7 9.7 4.5-2.2 7-5.5 7-9.7V6l-7-2.7Z"/><path d="m9.1 12.1 1.9 1.9 3.9-4.2"/>',
  cpu: '<rect x="6" y="6" width="12" height="12" rx="2"/><rect x="9.5" y="9.5" width="5" height="5" rx=".5"/><path d="M9 3.5V6m6-2.5V6M9 18v2.5m6-2.5v2.5M3.5 9H6m-2.5 6H6m12-6h2.5M18 15h2.5"/>',
  ram: '<rect x="3.5" y="7" width="17" height="9" rx="1.5"/><path d="M7.5 10v3m4.5-3v3m4.5-3v3M7.5 16v2.5m4.5-2.5v2.5m4.5-2.5v2.5"/>',
  disk: '<rect x="4" y="5.5" width="16" height="13" rx="2"/><path d="M4 13.5h16m-4 2.5h1m-4-.05h.05"/>',
  temp: '<path d="M10 13.8V6a2 2 0 1 1 4 0v7.8a4 4 0 1 1-4 0Zm2-3.8v6.5"/><circle cx="12" cy="16.5" r=".65"/>',
  pulse: '<path d="M3.5 12h4.2l2.1-5.4 3.7 10.8 2.15-5.4h4.85"/>',
  clock: '<circle cx="12" cy="12" r="8"/><path d="M12 7.5V12l3 1.5"/>',
  info: '<circle cx="12" cy="12" r="8"/><path d="M12 11.25v4.5m0-7.25v.05"/>',
  warning: '<path d="M10.8 4.75a1.4 1.4 0 0 1 2.4 0l7.35 12.4a1.4 1.4 0 0 1-1.2 2.1H4.65a1.4 1.4 0 0 1-1.2-2.1L10.8 4.75ZM12 9.5v3.7m0 2.9v.05"/>',
  check: '<path d="m5.5 12 4 4 9-9"/>',
  close: '<path d="m6 6 12 12m0-12L6 18"/>',
  spin: '<path d="M20 12a8 8 0 1 1-8-8"/>',
  folder: '<path d="M4.5 6h5l2 2.5h8a1 1 0 0 1 1 1v7.25a1.75 1.75 0 0 1-1.75 1.75H5.25A1.75 1.75 0 0 1 3.5 16.75V7a1 1 0 0 1 1-1Z"/>',
  list: '<path d="M9 6h10M9 12h10M9 18h10M5 6h.05M5 12h.05M5 18h.05"/>'
};

export const svgNS = "http://www.w3.org/2000/svg";

export function svg(tag, attributes = {}) {
  const element = document.createElementNS(svgNS, tag);
  for (const [name, value] of Object.entries(attributes)) {
    element.setAttribute(name, String(value));
  }
  return element;
}

export function icon(name, size = 18) {
  const element = svg("svg", {
    class: "icon", "aria-hidden": "true", viewBox: "0 0 24 24", width: size, height: size,
    fill: "none", stroke: "currentColor", "stroke-width": 1.65,
    "stroke-linecap": "round", "stroke-linejoin": "round"
  });
  // The local icon paths are authored above. Report text never enters SVG markup.
  element.innerHTML = shapes[name] ?? shapes.info;
  return element;
}

export function scopeArtwork() {
  const art = svg("svg", { class: "scope-art", viewBox: "0 0 470 244", "aria-hidden": "true", preserveAspectRatio: "xMidYMid slice" });
  // Diagram drawn for the brand. It carries no diagnostic readings.
  art.innerHTML = '<defs><pattern id="scope-grid" width="20" height="20" patternUnits="userSpaceOnUse"><path d="M20 0H0v20" fill="none" stroke="#7ab1ff" stroke-opacity=".12"/></pattern><linearGradient id="scope-fade"><stop stop-color="white" stop-opacity="0"/><stop offset=".45" stop-color="white"/><stop offset="1" stop-color="white"/></linearGradient><mask id="scope-mask"><path d="M0 0h470v244H0Z" fill="url(#scope-fade)"/></mask><radialGradient id="scope-center"><stop stop-color="#4f9aff" stop-opacity=".27"/><stop offset="1" stop-color="#1c58ce" stop-opacity="0"/></radialGradient><linearGradient id="scope-sweep" x1="0" y1="1" x2="1" y2="0"><stop stop-color="#43a7ff" stop-opacity="0"/><stop offset="1" stop-color="#43a7ff" stop-opacity=".23"/></linearGradient></defs><g mask="url(#scope-mask)"><path d="M0 0h470v244H0Z" fill="url(#scope-grid)"/><circle cx="295" cy="124" r="150" fill="url(#scope-center)"/><g fill="none" stroke="#7db1ff"><path opacity=".18" d="M295 0v244M132 124h326m-258-95 190 190m0-190L200 219" stroke-dasharray="3 5"/><circle opacity=".15" cx="295" cy="124" r="112"/><circle opacity=".28" cx="295" cy="124" r="86" stroke-dasharray="1.6 4"/><circle opacity=".3" cx="295" cy="124" r="64"/><circle opacity=".38" cx="295" cy="124" r="38"/><path d="M295 124 345 22a113 113 0 0 1 62 102Z" fill="url(#scope-sweep)" stroke="none"/><path d="M295 124 345 22" opacity=".5"/><path d="M188 92a112 112 0 0 1 36-53M353 220a112 112 0 0 0 46-57" opacity=".67" stroke-width="2"/><path d="M231 124a64 64 0 0 1 12-37m86 91a64 64 0 0 0 28-37" opacity=".68" stroke-width="2"/><path d="M264 123h17l6-10 8 23 7-17 5 4h18" stroke="#8cc6ff" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/></g><g fill="#6fb4ff"><circle cx="345" cy="22" r="3"/><circle cx="376" cy="152" r="2.8"/><circle cx="242" cy="88" r="2.6"/><circle cx="226" cy="212" r="2.5"/><circle cx="420" cy="73" r="2"/><circle cx="407" cy="124" r="2"/><circle cx="274" cy="41" r="1.7"/></g></g>';
  return art;
}

export function gauge(value) {
  const art = svg("svg", { class: "gauge", viewBox: "0 0 112 60", "aria-hidden": "true" });
  art.append(svg("path", { class: "gauge-track", d: "M 26 53 A 30 30 0 0 1 86 53", fill: "none" }));
  if (Number.isFinite(value) && value > 0) {
    art.append(svg("path", { class: "gauge-fill", d: "M 26 53 A 30 30 0 0 1 86 53",
      fill: "none", pathLength: 100, "stroke-dasharray": Math.min(100, value) + " 100" }));
  }
  for (let index = 0; index <= 30; index += 1) {
    const angle = Math.PI - (index / 30) * Math.PI;
    const active = Number.isFinite(value) && value > 0 && (index / 30) <= value / 100;
    const radius = index % 5 === 0 ? 35 : 39;
    const point = length => [56 + length * Math.cos(angle), 53 - length * Math.sin(angle)];
    const [x1, y1] = point(radius);
    const [x2, y2] = point(49);
    art.append(svg("line", { class: active ? "gauge-tick active" : "gauge-tick", x1, x2, y1, y2 }));
  }
  return art;
}
