// This harness models the planned boundary in memory. It never calls native code.
export function installEditionFixture({
  license = "missing", language = "fr", theme = "dark", report = null
} = {}, target = globalThis) {
  const edition = license === "plus" ? "Plus" : license === "professional" ? "Professional" : "Free";
  const allowed = edition !== "Free";
  const features = allowed ? ["performance_sample", "dns_repair"] : [];
  if (edition === "Professional") features.push("advanced_correlation");
  const requests = [];
  const effects = { samples: 0, repairs: 0 };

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
          signedIn: false, edition, plan: edition === "Plus" ? "Standard" : edition,
          expires: allowed ? "2099-01-01T00:00:00Z" : null, version: "0.1.0-test",
          deviceId: "synthetic-device", devices: [],
          features: [...features]
        };
      case "history":
        return report ? [structuredClone(report)] : [];
      case "recovery_status":
        return { state: "healthy", can_repair: false };
      case "performance_sample":
        if (!allowed) throw new Error("fixture-edition-denied");
        effects.samples++;
        return {
          cpu_cores: [{ group: 0, index: 0, percent: 20 }],
          gpu_percent: null,
          sample_window_ms: 250
        };
      case "dns_repair":
        if (args?.confirmed !== true) throw new Error("fixture-consent-required");
        if (!allowed) throw new Error("fixture-edition-denied");
        effects.repairs++;
        return { state: "simulated", reason: null };
      default:
        throw new Error(`Unexpected mock IPC: ${command}`);
    }
  } } };
  return target.editionTest;
}
