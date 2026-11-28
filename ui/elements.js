import { icon } from "./icons.js";

export function el(tag, attributes = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) {
    if (name === "onClick") {
      element.addEventListener("click", value);
    } else if (name === "className") {
      element.className = value;
    } else if (value === true) {
      element.setAttribute(name, "");
    } else if (value !== false && value !== null && value !== undefined) {
      element.setAttribute(name, String(value));
    }
  }
  for (const child of children.flat()) {
    if (child !== null && child !== undefined) {
      element.append(child);
    }
  }
  return element;
}

export function button(label, symbol, onClick, options = {}) {
  const { kind = "secondary", iconOnly = false, disabled = false, ...attributes } = options;
  return el("button", {
    type: "button", className: `button ${kind}${iconOnly ? " icon-button" : ""}`,
    onClick, disabled, ...attributes, ...(iconOnly ? { title: label, "aria-label": label } : {})
  }, symbol && icon(symbol, kind === "link" ? 16 : 18), iconOnly ? null : el("span", {}, label));
}

export function sectionHead(title, action, description) {
  return el("header", { className: "section-head" },
    el("div", {}, el("h2", {}, title), description ? el("p", {}, description) : null),
    action
  );
}

export function emptyLine(symbol, message) {
  return el("div", { className: "empty-line" }, icon(symbol), el("span", {}, message));
}

export function badge(text, tone, symbol) {
  return el("span", { className: `badge ${tone}` },
    symbol ? icon(symbol, 15) : el("span", { className: "badge-dot", "aria-hidden": "true" }), text
  );
}
