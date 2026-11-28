// This harness models the planned boundary in memory. It never calls native code.
export function installEditionFixture({
  license = "missing", language = "fr", theme = "dark", report = null
} = {}, target = globalThis) {
  const plans = ["Free", "Standard", "Advanced", "Professional", "Business Standard", "Business Premium", "Enterprise"];
  const edition = license === "plus" ? "Standard" : plans.find(name => name.toLowerCase() === license.toLowerCase()) ?? "Free";
  const allowed = edition !== "Free";
  const features = ["diagnostics.basic", "repairs.guided"];
  if (allowed) features.push("repairs.dns", "optimization.snapshot", "monitoring.session", "gaming.session");
  if (plans.indexOf(edition) >= 2) features.push("monitoring.background");
  if (plans.indexOf(edition) >= 3) features.push("diagnostics.advanced");
  const trial = {
    status: allowed ? "included" : "eligible", options: allowed ? [] : ["monitoring.session","optimization.snapshot"],
    durationSeconds: 1800, feature: null, expires: null
  };
  const requests = [];
  const effects = { samples: 0, repairs: 0, snapshots: 0 };

  target.localStorage?.setItem("systemworks-ui-v1", JSON.stringify({
    language, theme, reduceMotion: true
  }));
  target.editionTest = { requests, effects, cspViolations: [] };
  target.document?.addEventListener("securitypolicyviolation", event => {
    target.editionTest.cspViolations.push(event.blockedURI);
  });
  target.__TAURI__ = { core: { async invoke(command, args) {
    requests.push(command);
    switch (command) {
      case "account":
        if (args?.request?.action !== "state") throw new Error("Unexpected mock account action");
        return {
          signedIn: false, edition, plan: edition, trial: structuredClone(trial),
          expires: allowed ? "2099-01-01T00:00:00Z" : null, version: "0.1.0-test",
          deviceId: "synthetic-device", devices: [],
          features: [...features]
        };
      case "history":
        return report ? [structuredClone(report)] : [];
      case "recovery_status":
        return { state: "healthy", can_repair: false };
      case "performance_sample":
        if (!features.includes(args?.scope === "gaming" ? "gaming.session" : "monitoring.session")) throw new Error("fixture-edition-denied");
        effects.samples++;
        return {
          cpu_cores: [{ group: 0, index: 0, percent: 20 }],
          gpu_percent: null,
          sample_window_ms: 250
        };
      case "optimization_snapshot":
        if (!features.includes("optimization.snapshot")) throw new Error("fixture-edition-denied");
        effects.snapshots++;
        return {
          top: [{ name: "fixture.exe", working_set_bytes: 4096 }], readable: 1, unavailable: 0,
          memory: { total_bytes: 16384, available_bytes: 8192, used_bytes: 8192, load_percent: 50 },
          working_set_notice: { en: "Synthetic snapshot", fr: "Relevé synthétique" },
          recommendation: null
        };
      case "dns_repair":
        if (args?.confirmed !== true) throw new Error("fixture-consent-required");
        if (!allowed) throw new Error("fixture-edition-denied");
        effects.repairs++;
        return { state: "simulated", reason: null };
      case "trial": {
        const request = args?.request;
        if (request?.action === "state") return structuredClone(trial);
        if (request?.action !== "start" || trial.status !== "eligible" || !trial.options.includes(request.feature)) {
          throw new Error("fixture-trial-denied");
        }
        Object.assign(trial, { status: "active", options: [], feature: request.feature,
          expires: new Date(Date.now()+1800000).toISOString() });
        features.push(request.feature);
        return structuredClone(trial);
      }
      default:
        throw new Error(`Unexpected mock IPC: ${command}`);
    }
  } } };
  return target.editionTest;
}
