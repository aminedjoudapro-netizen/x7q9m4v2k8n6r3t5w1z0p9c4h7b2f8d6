import { accountMessages } from "./account-messages.js";
import { acceptedPhotoTypes, avatarPhoto, canShowPhoto } from "./account-photo.js";
import { el } from "./elements.js";
import { accountIcon } from "./lucide.js";

const signedInGroups = [
  [["profile", "user-round"], ["settings", "settings-2"], ["billing", "credit-card"],
    ["security", "shield-check"], ["devices", "monitor-smartphone"]],
  [["appearance", "palette"], ["language", "languages"], ["support", "circle-question-mark"], ["about", "info"]],
  [["logout", "log-out"]]
];
const guestGroups = [
  [["login", "log-in"], ["register", "user-round-plus"], ["activate", "key-round"]],
  [["settings", "settings-2"], ["support", "circle-question-mark"], ["about", "info"]]
];
const actions = new Set(Object.keys(accountMessages.fr));
const failureText = error => typeof error === "string" ? error : error?.message;
const utf8Length = value => new TextEncoder().encode(value).length;

function accountButton(label, symbol, attributes = {}) {
  const { kind = "secondary", ...rest } = attributes;
  return el("button", { type: "button", className: `button ${kind}`, ...rest },
    symbol ? accountIcon(symbol) : null, el("span", {}, label));
}

function initials(name, language) {
  const parts = name.trim().split(/\s+/u).filter(Boolean);
  const segmenter = new Intl.Segmenter(language, { granularity: "grapheme" });
  const first = text => segmenter.segment(text)[Symbol.iterator]().next().value?.segment || "";
  const prefix = first(parts[0] || "");
  const suffix = parts.length > 1 ? first(parts.at(-1)) : "";
  return (prefix + suffix).toLocaleUpperCase(language);
}

function avatar({ name, photo }, language, large = false) {
  const placeholder = name ? initials(name, language) : accountIcon("user-round", large ? 21 : 17);
  const container = el("span", { className: `account-avatar${large ? " large" : ""}`, "aria-hidden": "true" });
  if (canShowPhoto(photo)) {
    const image = el("img", { alt: "" });
    image.addEventListener("error", () => container.replaceChildren(placeholder), { once: true });
    image.src = photo;
    container.append(image);
  } else {
    container.append(placeholder);
  }
  return container;
}

function languageLabel(language) {
  return language === "fr" ? "Français" : "English";
}

function readState(value) {
  if (!value || typeof value.signedIn !== "boolean") throw new Error("accountError");
  const { signedIn, name, username, photo, plan, deviceId, expires, devices, version } = value;
  return {
    signedIn,
    name: signedIn && typeof name === "string" ? name : null,
    username: signedIn && typeof username === "string" ? username : null,
    photo: signedIn && canShowPhoto(photo) ? photo : null,
    plan: typeof plan === "string" ? plan : null,
    deviceId: typeof deviceId === "string" ? deviceId : null,
    expires: typeof expires === "string" && !Number.isNaN(Date.parse(expires)) ? expires : null,
    devices: Array.isArray(devices) ? devices.filter(device =>
      device && typeof device.id === "string" && typeof device.name === "string") : [],
    version: typeof version === "string" ? version : null
  };
}

function field(label, { id, hint, inputType = "text", ...attributes }) {
  const input = el(inputType === "textarea" ? "textarea" : "input", {
    id, type: inputType === "textarea" ? null : inputType, "aria-describedby": hint ? `${id}-help` : null, ...attributes
  });
  return {
    input,
    group: el("div", { className: "account-field" },
      el("label", { for: id }, label), input,
      hint ? el("p", { id: `${id}-help` }, hint) : null)
  };
}

function dataRow(label, value) {
  return el("div", { className: "account-datum" }, el("dt", {}, label), el("dd", {}, value));
}

function description(text) {
  return el("p", { className: "account-description", id: "account-description" }, text);
}

export function createAccountUI({ invoke, showSettings }) {
  const anchor = el("div", { className: "account-control" });
  const menu = document.querySelector("#account-menu");
  const dialog = document.querySelector("#account-dialog");
  const feedback = document.querySelector("#account-feedback");
  let language = "fr";
  let account = readState({ signedIn: false });
  let pending = false;
  let loaded = false;
  let toastTimer;
  let trigger;

  const copy = () => accountMessages[language];
  const translatedError = error => {
    const key = failureText(error);
    return actions.has(key) ? copy()[key] : copy().accountError;
  };
  const closeDialog = () => dialog.close();

  function setFeedback(message, error = false) {
    clearTimeout(toastTimer);
    feedback.replaceChildren(accountIcon(error ? "info" : "circle-check"), el("span", {}, message));
    feedback.classList.toggle("is-error", error);
    feedback.hidden = false;
    toastTimer = setTimeout(() => { feedback.hidden = true; }, 4500);
  }

  function keepFocusOnTrigger() {
    trigger?.focus({ preventScroll: true });
  }

  function dismissMenu(restoreFocus = false) {
    if (!menu.matches(":popover-open")) return;
    menu.hidePopover();
    trigger?.setAttribute("aria-expanded", "false");
    if (restoreFocus) keepFocusOnTrigger();
  }

  function makeTrigger() {
    const t = copy();
    const label = account.signedIn ? (account.name || t.localAccount) : t.guest;
    const sublabel = !loaded ? t.checking : account.plan || t.localSession;
    const isPremium = Boolean(account.plan && account.plan !== "Free");
    trigger = el("button", {
      className: "account-trigger", id: "account-trigger", type: "button",
      "aria-label": `${t.account} · ${label}${loaded && account.plan ? ` · ${account.plan}` : ""}`,
      "aria-haspopup": "menu", "aria-controls": "account-menu", "aria-expanded": "false",
      title: t.account, onClick: () => {
        if (menu.matches(":popover-open")) dismissMenu(true);
        else openMenu();
      }
    }, avatar(account, language),
      el("span", { className: "account-trigger-text" },
        el("strong", { className: "account-trigger-name" }, label),
        el("span", { className: `account-trigger-plan${isPremium ? " premium" : ""}` }, sublabel)),
      accountIcon("chevrons-up-down", 14));
    trigger.addEventListener("keydown", event => {
      if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
      event.preventDefault();
      openMenu(event.key === "ArrowUp");
    });
    anchor.replaceChildren(trigger);
  }

  function placeMenu() {
    const bounds = trigger.getBoundingClientRect();
    menu.style.left = `${Math.min(bounds.left, Math.max(8, window.innerWidth - 286))}px`;
    menu.style.bottom = `${window.innerHeight - bounds.top + 9}px`;
    menu.style.maxHeight = `${Math.max(bounds.top - 19, 110)}px`;
  }

  function openMenu(focusLast = false) {
    const t = copy();
    const name = account.signedIn ? (account.name || t.localAccount) : t.guest;
    const label = account.signedIn ? t.localAccount : t.localSession;
    const tier = account.plan && el("span", {
      className: `account-tier${account.plan === "Free" ? "" : " premium"}`
    }, account.plan);
    const groups = account.signedIn ? signedInGroups : guestGroups;
    menu.setAttribute("aria-label", t.account);
    menu.replaceChildren(
      el("div", { className: "account-menu-head", role: "presentation" },
        avatar(account, language, true),
        el("div", { className: "account-menu-identity" }, el("strong", {}, name), el("span", {}, label)), tier
      ),
      ...groups.map(group => el("div", { className: "account-menu-group", role: "group" },
        group.map(([key, symbol]) => el("button", {
          className: `account-menu-item${key === "logout" ? " account-signout" : ""}`, type: "button",
          role: "menuitem", tabindex: -1, onClick: () => selectAction(key)
        }, accountIcon(symbol), el("span", {}, t[key]))))
      )
    );
    // replaceChildren accepts nodes, so build the groups into the popup before focusing.
    if (!menu.matches(":popover-open")) menu.showPopover();
    placeMenu();
    trigger.setAttribute("aria-expanded", "true");
    const buttons = menu.querySelectorAll("[role=menuitem]");
    (focusLast ? buttons[buttons.length - 1] : buttons[0])?.focus();
  }

  function selectAction(key) {
    dismissMenu();
    if (key === "settings" || key === "appearance" || key === "language") {
      showSettings({ appearance: "preference-theme", language: "preference-language" }[key]);
      return;
    }
    if (key === "logout") {
      void request("logout", {}, () => {
        keepFocusOnTrigger();
        setFeedback(copy().logoutDone);
      }, error => {
        keepFocusOnTrigger();
        setFeedback(error, true);
      });
      return;
    }
    openView(key);
  }

  menu.addEventListener("keydown", event => {
    const items = Array.from(menu.querySelectorAll("[role=menuitem]"));
    const index = items.indexOf(document.activeElement);
    const target = { Home: 0, End: items.length - 1, ArrowUp: (index - 1 + items.length) % items.length,
      ArrowDown: (index + 1) % items.length }[event.key];
    if (target !== undefined) {
      event.preventDefault();
      items[target]?.focus();
    } else if (event.key === "Escape") {
      event.preventDefault();
      dismissMenu(true);
    } else if (event.key === "Tab") {
      dismissMenu(true);
    }
  });
  document.addEventListener("pointerdown", event => {
    if (!menu.contains(event.target) && !anchor.contains(event.target)) dismissMenu();
  }, true);
  document.addEventListener("focusin", event => {
    if (!menu.contains(event.target) && !anchor.contains(event.target)) dismissMenu();
  });
  window.addEventListener("resize", () => {
    if (menu.matches(":popover-open")) placeMenu();
  });
  dialog.addEventListener("close", () => {
    if (!dialog.open) {
      dialog.replaceChildren();
      keepFocusOnTrigger();
    }
  });

  async function request(action, args, onSuccess, onError) {
    if (pending) {
      onError(copy().wait);
      return;
    }
    pending = true;
    try {
      const result = await invoke("account", { request: { action, ...args } });
      account = readState(result);
      loaded = true;
      dismissMenu();
      makeTrigger();
      onSuccess();
    } catch (error) {
      onError(translatedError(error));
    } finally {
      pending = false;
    }
  }

  function formWith(action, getPayload, success, submitText, ...inputs) {
    const t = copy();
    const error = el("p", { className: "account-form-error", role: "alert", hidden: true });
    const form = el("form", { className: "account-form" }, inputs);
    const commit = accountButton(submitText, null, { type: "submit", kind: "primary" });
    form.append(error, el("div", { className: "dialog-actions" },
      accountButton(t.cancel, null, { onClick: closeDialog }), commit));
    const showError = message => { error.textContent = message; error.hidden = false; };
    const submitListener = async event => {
      event.preventDefault();
      error.hidden = true;
      let args;
      try {
        args = getPayload();
      } catch (reason) {
        showError(translatedError(reason));
        return;
      }
      commit.disabled = true;
      commit.textContent = t.saving;
      await request(action, args, () => {
        if (dialog.contains(form)) closeDialog();
        setFeedback(copy()[success]);
      }, showError);
      commit.disabled = false;
      commit.textContent = submitText;
    };
    form.addEventListener("submit", submitListener);
    return { form, commit, showError, resetError: () => { error.hidden = true; } };
  }

  const validateName = (input, error) => {
    const name = input.trim();
    const length = Array.from(name).length;
    if (!length || length > 64 || /\p{Cc}/u.test(name)) throw new Error(error);
    return name;
  };

  function passwordField(label, id, mode, meetNewPolicy = false) {
    return field(label, { id, inputType: "password", autocomplete: mode, required: true,
      minlength: meetNewPolicy ? 15 : null, maxlength: 256 });
  }

  function validatePassword(password, confirmation) {
    if (password !== confirmation) throw new Error("passwordMismatch");
    const length = Array.from(password).length;
    if (length < 15 || length > 128) throw new Error("account_password_weak");
    return password;
  }

  function credentials(t, register) {
    const username = field(t.username, {
      id: "account-username", autocomplete: "username", required: true, autofocus: true,
      maxlength: 32, pattern: "[A-Za-z0-9._\\-]{3,32}", hint: register ? t.usernameHint : null
    });
    const name = field(t.name, { id: "account-name", autocomplete: "name", required: true, maxlength: 128 });
    const password = passwordField(t.password, "account-password", register ? "new-password" : "current-password", register);
    const confirmation = passwordField(t.repeatPassword, "account-confirm-password", "new-password", register);
    const getPayload = () => register ? {
      username: username.input.value,
      name: validateName(name.input.value, "account_name_invalid"),
      password: validatePassword(password.input.value, confirmation.input.value)
    } : { username: username.input.value, password: password.input.value };
    const { form } = formWith(register ? "register" : "login", getPayload,
      register ? "registrationDone" : "loginDone", register ? t.register : t.login,
      username.group, register ? name.group : null, password.group,
      register ? el("p", { className: "account-input-hint" }, t.passwordHint) : null,
      register ? confirmation.group : null);
    return [description(register ? t.localSignUp : t.localSignIn), form];
  }

  function profileView(t) {
    let photo = account.photo;
    let revision = 0;
    const preview = el("div", { className: "account-photo-preview" }, avatar(account, language, true));
    const file = el("input", { className: "sr-only", id: "account-photo", type: "file",
      accept: acceptedPhotoTypes, tabindex: -1 });
    const name = field(t.name, { id: "account-profile-name", value: account.name ?? "", autofocus: true, required: true,
      autocomplete: "name", maxlength: 128 });
    const choose = accountButton(t.choosePhoto, "camera", { onClick: () => file.click() });
    const remove = accountButton(t.removePhoto, "x", { kind: "quiet", disabled: !photo, onClick: () => {
      revision += 1;
      photo = null;
      file.value = "";
      refreshPhoto();
    } });
    const photoPicker = el("div", { className: "account-photo-picker" }, preview,
      el("div", {}, el("strong", {}, t.photo), el("p", {}, t.photoHint),
        el("div", { className: "account-inline-actions" }, file, choose, remove)));
    const controls = formWith("profile", () => ({
      name: validateName(name.input.value, "account_name_invalid"), photo
    }), "profileSaved", t.save, photoPicker, name.group);
    function refreshPhoto() {
      preview.replaceChildren(avatar({ name: name.input.value.trim(), photo }, language, true));
      remove.disabled = !photo;
    }
    name.input.addEventListener("input", refreshPhoto);
    file.addEventListener("change", async () => {
      const selected = file.files[0];
      if (!selected) return;
      const current = ++revision;
      controls.commit.disabled = true;
      choose.disabled = true;
      remove.disabled = true;
      controls.resetError();
      try {
        const image = await avatarPhoto(selected);
        if (current === revision) photo = image;
      } catch (error) {
        if (current === revision) controls.showError(actions.has(failureText(error)) ? translatedError(error) : t.invalidPhoto);
      } finally {
        if (current === revision) {
          file.value = "";
          controls.commit.disabled = false;
          choose.disabled = false;
          refreshPhoto();
        }
      }
    });
    return [description(t.profileHint), controls.form];
  }

  function securityView(t) {
    const current = passwordField(t.currentPassword, "account-current-password", "current-password");
    const next = passwordField(t.newPassword, "account-new-password", "new-password", true);
    const confirmation = passwordField(t.repeatPassword, "account-new-password-repeat", "new-password", true);
    current.input.autofocus = true;
    const { form } = formWith("password", () => ({
      currentPassword: current.input.value,
      newPassword: validatePassword(next.input.value, confirmation.input.value)
    }), "passwordChanged", t.changePassword, current.group, next.group,
    el("p", { className: "account-input-hint" }, t.passwordHint), confirmation.group);
    return [form];
  }

  function billingView(t) {
    const expires = account.expires
      ? el("time", { datetime: account.expires },
        new Intl.DateTimeFormat(language, { dateStyle: "long", timeStyle: "short" }).format(new Date(account.expires)))
      : t.noExpiration;
    return [
      description(t.billingHint),
      el("dl", { className: "account-data" }, dataRow(t.plan, account.plan || t.planUnknown), dataRow(t.expires, expires)),
      el("p", { className: "account-inline-note" }, accountIcon("info"), t.noPaidProduct),
      accountButton(t.activate, "key-round", { kind: "primary", onClick: () => openView("activate") })
    ];
  }

  function activationView(t) {
    const license = field(t.license, {
      id: "account-license", inputType: "textarea", rows: 4, required: true, autofocus: true,
      spellcheck: "false", autocapitalize: "off", maxlength: 2048
    });
    const info = el("p", { className: "account-input-hint", role: "status" });
    const input = el("input", {
      type: "file", accept: ".txt,.lic,.json,text/plain,application/json", className: "sr-only", tabindex: -1
    });
    const pick = accountButton(t.licenseFile, "upload", { onClick: () => input.click() });
    const controls = formWith("activate", () => {
      const text = license.input.value.trim();
      const bytes = utf8Length(text);
      if (bytes < 1 || bytes > 2048) throw new Error("licenseTooLarge");
      return { license: text };
    }, "activationDone", t.activate, license.group,
    el("div", { className: "account-inline-actions" }, input, pick, info));
    input.addEventListener("change", async () => {
      const file = input.files[0];
      if (!file) return;
      controls.resetError();
      info.textContent = "";
      pick.disabled = true;
      controls.commit.disabled = true;
      try {
        if (file.size < 1 || file.size > 2048) throw new Error("licenseTooLarge");
        license.input.value = await file.text();
        info.textContent = t.licenseImported;
      } catch (error) {
        controls.showError(failureText(error) === "licenseTooLarge" ? t.licenseTooLarge : t.licenseReadFailed);
      } finally {
        input.value = "";
        pick.disabled = false;
        controls.commit.disabled = false;
      }
    });
    return [description(t.activationHint), controls.form];
  }

  function devicesView(t) {
    const device = account.devices.find(item => item.current === true) ??
      (account.deviceId ? { id: account.deviceId, name: "SystemWorks" } : null);
    if (!device) return [description(t.noDevice)];
    const name = field(t.deviceName, { id: "account-device-name", value: device.name, required: true, maxlength: 128 });
    const { form } = formWith("renameDevice", () => ({
      name: validateName(name.input.value, "license-name-invalid")
    }), "renamed", t.rename, name.group);
    const active = account.plan && account.plan !== "Free";
    return [description(t.devicesHint),
      el("dl", { className: "account-data" },
        dataRow(t.currentDevice, device.name), dataRow(t.deviceId, el("code", {}, device.id)),
        dataRow(t.plan, account.plan || t.planUnknown)),
      form,
      active ? accountButton(t.deactivate, "log-out", {
        kind: "account-danger", id: "account-deactivate-button", onClick: () => openView("deactivate")
      }) : null];
  }

  function deactivateView(t) {
    const message = el("p", { className: "account-form-error", role: "alert", hidden: true });
    const cancel = accountButton(t.cancel, null, { autofocus: true, onClick: () => {
      openView("devices");
      document.querySelector("#account-deactivate-button")?.focus();
    } });
    const confirm = accountButton(t.deactivateConfirm, null, {
      kind: "account-danger", onClick: async () => {
        confirm.disabled = true;
        await request("deactivate", { confirmed: true }, () => {
          if (dialog.contains(confirm)) closeDialog();
          setFeedback(copy().deactivated);
        }, text => {
          message.textContent = text;
          message.hidden = false;
        });
        confirm.disabled = false;
      }
    });
    return [
      description(t.deactivateHint), message,
      el("div", { className: "dialog-actions" }, cancel, confirm)
    ];
  }

  function summary(t) {
    const version = account.version || t.unavailable;
    return `SystemWorks\n${t.version} · ${version}\n${t.platform} · Windows\n${t.interfaceLanguage} · ${languageLabel(language)}`;
  }

  function supportView(t) {
    const details = field(t.summary, { id: "account-summary", inputType: "textarea", rows: 4, readonly: true });
    details.input.value = summary(t);
    const hint = el("p", { className: "account-input-hint", role: "status" });
    const copyButton = accountButton(t.copy, "copy", { kind: "primary", onClick: async () => {
      try {
        await navigator.clipboard.writeText(details.input.value);
        hint.textContent = t.copied;
      } catch {
        details.input.focus();
        details.input.select();
        hint.textContent = t.copyManually;
      }
    } });
    return [description(t.supportHint), details.group, el("div", { className: "account-inline-actions" }, copyButton, hint)];
  }

  function aboutView(t) {
    return [
      description(t.aboutHint),
      el("div", { className: "account-about-brand" }, el("img", { src: "logo.svg", alt: "", width: 44, height: 44 }),
        el("strong", {}, "SystemWorks")),
      el("dl", { className: "account-data" }, dataRow(t.version, account.version || t.unavailable), dataRow(t.platform, "Windows")),
      el("p", { className: "account-inline-note" }, accountIcon("shield-check"), t.aboutLocal)
    ];
  }

  function openView(key) {
    const t = copy();
    const views = {
      login: () => credentials(t, false), register: () => credentials(t, true), profile: () => profileView(t),
      security: () => securityView(t), billing: () => billingView(t), activate: () => activationView(t),
      devices: () => devicesView(t), deactivate: () => deactivateView(t), support: () => supportView(t),
      about: () => aboutView(t)
    };
    const content = views[key]();
    dialog.setAttribute("aria-labelledby", "account-dialog-title");
    if (content[0]?.id === "account-description") dialog.setAttribute("aria-describedby", "account-description");
    else dialog.removeAttribute("aria-describedby");
    dialog.replaceChildren(
      el("header", { className: "dialog-head" }, el("h2", { id: "account-dialog-title", tabindex: -1 }, t[key]),
        accountButton(t.close, "x", { className: "button quiet icon-button account-close", title: t.close,
          "aria-label": t.close, onClick: closeDialog })),
      ...content.filter(Boolean)
    );
    if (!dialog.open) {
      keepFocusOnTrigger();
      dialog.showModal();
    } else {
      (dialog.querySelector("[autofocus]") ?? dialog.querySelector("#account-dialog-title"))?.focus();
    }
  }

  return {
    render(nextLanguage) {
      dismissMenu();
      language = nextLanguage;
      makeTrigger();
      return anchor;
    },
    async load() {
      try {
        account = readState(await invoke("account", { request: { action: "state" } }));
      } catch {
        // Keep guest navigation accessible if the local account service cannot be read.
      } finally {
        loaded = true;
        const focused = document.activeElement === trigger || menu.contains(document.activeElement);
        dismissMenu();
        makeTrigger();
        if (focused) keepFocusOnTrigger();
      }
    },
    hasOpenDialog: () => dialog.open
  };
}
