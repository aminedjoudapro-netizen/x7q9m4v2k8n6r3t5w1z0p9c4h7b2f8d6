//! Local Windows diagnostics. All OS handles request read access only.
#[path = "windows/deep.rs"]
mod deep;
use serde_json::{Value, json};
use std::{collections::BTreeMap, mem::size_of, ptr};
use windows_sys::Win32::{
    Devices::DeviceAndDriverInstallation::*,
    Foundation::{
        ERROR_BUFFER_OVERFLOW, ERROR_NO_DATA, ERROR_NO_MORE_ITEMS, ERROR_SERVICE_NEVER_STARTED,
        GetLastError,
    },
    NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
    Networking::WinSock::{AF_INET, AF_INET6, AF_UNSPEC},
    System::{EventLog::*, Services::*},
};

#[derive(Clone, Copy)]
struct Text<'a> {
    en: &'a str,
    fr: &'a str,
}

const fn tr<'a>(en: &'a str, fr: &'a str) -> Text<'a> {
    Text { en, fr }
}

#[derive(Default)]
struct Report {
    findings: Vec<Value>,
    checks: Vec<Value>,
}

impl Report {
    fn check(&mut self, id: &str, name: Text<'_>, status: &str, detail: Text<'_>) {
        self.checks.push(json!({
            "id": id, "name": name.en, "status": status, "detail": detail.en,
            "fr": { "name": name.fr, "detail": detail.fr }
        }));
    }

    fn unavailable(&mut self, id: &str, name: Text<'_>, error: u32) {
        self.check(
            id,
            name,
            "unavailable",
            tr(
                &format!("Windows error {error}."),
                &format!("Windows a renvoyé le code d’erreur {error}."),
            ),
        );
    }

    fn finding(
        &mut self,
        id: &str,
        title: Text<'_>,
        evidence: Text<'_>,
        impact: Text<'_>,
        action: Text<'_>,
    ) {
        self.findings.push(json!({
            "id": id, "title": title.en, "evidence": evidence.en, "severity": "warning",
            "confidence": "high", "scope": "observed_symptom", "cause": "undetermined",
            "impact": impact.en, "recommendation": action.en,
            "fr": { "title": title.fr, "evidence": evidence.fr, "impact": impact.fr, "recommendation": action.fr }
        }));
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

fn last_error() -> u32 {
    // Read the current thread's last-error slot immediately after a failed call.
    unsafe { GetLastError() }
}

struct ScHandle(SC_HANDLE);
impl Drop for ScHandle {
    fn drop(&mut self) {
        unsafe { CloseServiceHandle(self.0) };
    }
}

fn service_error(state: u32, exit_code: u32) -> bool {
    state == SERVICE_STOPPED && exit_code != 0 && exit_code != ERROR_SERVICE_NEVER_STARTED
}

fn services(report: &mut Report) {
    // Both null arguments select the local machine's active SCM database.
    let manager = unsafe { OpenSCManagerW(ptr::null(), ptr::null(), SC_MANAGER_CONNECT) };
    if manager.is_null() {
        report.unavailable(
            "services.scm",
            tr("Service Control Manager", "Gestionnaire des services"),
            last_error(),
        );
        return;
    }
    let manager = ScHandle(manager);
    for (name, label) in [
        (
            "EventLog",
            tr(
                "Windows Event Log service",
                "Service Journal d’événements Windows",
            ),
        ),
        (
            "wuauserv",
            tr("Windows Update service", "Service Windows Update"),
        ),
        (
            "BITS",
            tr(
                "Background Intelligent Transfer Service",
                "Service de transfert intelligent en arrière-plan",
            ),
        ),
        ("Dnscache", tr("DNS Client service", "Service Client DNS")),
        ("Dhcp", tr("DHCP Client service", "Service Client DHCP")),
    ] {
        let id = format!("services.{name}");
        let name_w = wide(name);
        let service = unsafe { OpenServiceW(manager.0, name_w.as_ptr(), SERVICE_QUERY_STATUS) };
        if service.is_null() {
            report.unavailable(&id, label, last_error());
            continue;
        }
        let service = ScHandle(service);
        let mut status = SERVICE_STATUS_PROCESS::default();
        let mut bytes_needed = 0;
        // The typed buffer is writable, aligned and sized for SC_STATUS_PROCESS_INFO.
        let success = unsafe {
            QueryServiceStatusEx(
                service.0,
                SC_STATUS_PROCESS_INFO,
                (&raw mut status).cast(),
                size_of::<SERVICE_STATUS_PROCESS>() as u32,
                &mut bytes_needed,
            )
        };
        if success == 0 {
            report.unavailable(&id, label, last_error());
            continue;
        }
        let state = match status.dwCurrentState {
            SERVICE_RUNNING => tr("running", "en cours d’exécution"),
            SERVICE_STOPPED => tr("stopped", "arrêté"),
            SERVICE_PAUSED => tr("paused", "en pause"),
            SERVICE_START_PENDING => tr("starting", "en cours de démarrage"),
            SERVICE_STOP_PENDING => tr("stopping", "en cours d’arrêt"),
            SERVICE_PAUSE_PENDING => tr("pausing", "en cours de mise en pause"),
            SERVICE_CONTINUE_PENDING => tr("resuming", "en cours de reprise"),
            _ => tr("unknown", "dans un état inconnu"),
        };
        let win32_code = status.dwWin32ExitCode;
        let service_code = status.dwServiceSpecificExitCode;
        let en = format!(
            "{name} is {}. Win32 exit code {win32_code}, service exit code {service_code}.",
            state.en
        );
        let fr = format!(
            "Le service {name} est {}. Code de sortie Win32 {win32_code}, code du service {service_code}.",
            state.fr
        );
        let evidence = tr(&en, &fr);
        let failure = service_error(status.dwCurrentState, status.dwWin32ExitCode);
        let check_status = match status.dwCurrentState {
            _ if failure => "review",
            SERVICE_RUNNING | SERVICE_STOPPED | SERVICE_PAUSED => "ok",
            _ => "partial",
        };
        report.check(&id, label, check_status, evidence);
        if failure {
            report.finding(
                &id, tr(&format!("{} reported an unsuccessful stop", label.en), &format!("Le service {name} a signalé une erreur à l’arrêt")), evidence,
                tr("Features which depend on this service may be unavailable.", "Les fonctions qui dépendent de ce service peuvent être indisponibles."),
                tr("Check the service's dependency and failure events in Event Viewer before changing its configuration.", "Dans l’Observateur d’événements, examinez les dépendances du service et les erreurs associées avant de modifier sa configuration."),
            );
        }
    }
}

struct EventHandle(EVT_HANDLE);
impl Drop for EventHandle {
    fn drop(&mut self) {
        unsafe { EvtClose(self.0) };
    }
}

struct EventRule {
    id: &'static str,
    title: Text<'static>,
    log: &'static str,
    provider: &'static str,
    event_id: u32,
    threshold: usize,
    impact: Text<'static>,
    action: Text<'static>,
}

const EVENTS: &[EventRule] = &[
    EventRule {
        id: "events.bugcheck",
        title: tr("Windows stop errors", "Erreurs d’arrêt de Windows"),
        log: "System",
        provider: "Microsoft-Windows-WER-SystemErrorReporting",
        event_id: 1001,
        threshold: 1,
        impact: tr(
            "A stop error interrupted a previous Windows session.",
            "Une erreur d’arrêt a interrompu une précédente session Windows.",
        ),
        action: tr(
            "Open the matching System event and record the stop code. Have the crash dump reviewed if the issue recurs.",
            "Dans le journal Système, ouvrez l’événement correspondant et relevez le code d’arrêt. Si l’incident se reproduit, faites analyser le fichier de vidage mémoire.",
        ),
    },
    EventRule {
        id: "events.shutdown",
        title: tr("Unexpected shutdowns", "Arrêts inattendus"),
        log: "System",
        provider: "Microsoft-Windows-Kernel-Power",
        event_id: 41,
        threshold: 2,
        impact: tr(
            "Unexpected shutdowns can interrupt work and lose unsaved changes.",
            "Un arrêt inattendu peut interrompre le travail et entraîner la perte des modifications en cours.",
        ),
        action: tr(
            "Compare the event times with power interruptions, forced restarts and stop errors before investigating hardware.",
            "Comparez l’heure des événements avec celle des coupures de courant, des redémarrages forcés et des erreurs d’arrêt avant d’examiner le matériel.",
        ),
    },
    EventRule {
        id: "events.apps",
        title: tr("Application crashes", "Plantages d’applications"),
        log: "Application",
        provider: "Application Error",
        event_id: 1000,
        threshold: 2,
        impact: tr(
            "One or more application sessions ended unexpectedly.",
            "Une ou plusieurs sessions d’application se sont terminées de façon inattendue.",
        ),
        action: tr(
            "Use the matching Application events to identify the application and faulting module. Different applications can contribute to this count.",
            "Dans le journal Application, relevez le nom de l’application et du module en erreur pour chaque événement. Plusieurs applications peuvent contribuer au total.",
        ),
    },
    EventRule {
        id: "events.service",
        title: tr(
            "Unexpected service terminations",
            "Arrêts inattendus de services",
        ),
        log: "System",
        provider: "Service Control Manager",
        event_id: 7031,
        threshold: 2,
        impact: tr(
            "Features that require affected services may have been interrupted.",
            "Les fonctions qui dépendent des services concernés ont pu être interrompues.",
        ),
        action: tr(
            "Check the service names and recovery actions in the matching System events.",
            "Dans le journal Système, vérifiez les noms des services et les actions de récupération associées aux événements.",
        ),
    },
    EventRule {
        id: "events.update",
        title: tr(
            "Update installation failures",
            "Échecs d’installation de mises à jour",
        ),
        log: "System",
        provider: "Microsoft-Windows-WindowsUpdateClient",
        event_id: 20,
        threshold: 2,
        impact: tr(
            "An affected update may still be pending.",
            "L’une des mises à jour concernées peut encore être en attente.",
        ),
        action: tr(
            "Compare KB numbers and error codes in the matching events with later successes in Windows Update history.",
            "Relevez les numéros de KB et les codes d’erreur dans les événements. Consultez l’historique Windows Update pour vérifier si les mises à jour concernées ont ensuite réussi.",
        ),
    },
];

const EVENT_CAP: usize = 32;
#[derive(Default)]
struct EventSample {
    count: usize,
    latest_record: Option<u64>,
}

fn record_id(context: &EventHandle, handle: EVT_HANDLE) -> Option<u64> {
    let mut value = EVT_VARIANT::default();
    let (mut used, mut properties) = (0, 0);
    // The context selects a single system UInt64 with no variable-length payload.
    let ok = unsafe {
        EvtRender(
            context.0,
            handle,
            EvtRenderEventValues,
            size_of::<EVT_VARIANT>() as u32,
            (&raw mut value).cast(),
            &mut used,
            &mut properties,
        )
    };
    (ok != 0 && properties == 1 && value.Type == EvtVarTypeUInt64 as u32)
        .then(|| unsafe { value.Anonymous.UInt64Val })
}

fn event_sample(rule: &EventRule, context: Option<&EventHandle>) -> Result<EventSample, u32> {
    let log = wide(rule.log);
    // Every interpolated value comes from the compile-time catalogue. timediff is in milliseconds.
    let expression = wide(&format!(
        "*[System[Provider[@Name='{}'] and EventID={} and TimeCreated[timediff(@SystemTime) >= 0 and timediff(@SystemTime) <= 86400000]]]",
        rule.provider, rule.event_id
    ));
    let query = unsafe {
        EvtQuery(
            0,
            log.as_ptr(),
            expression.as_ptr(),
            EvtQueryChannelPath | EvtQueryReverseDirection,
        )
    };
    if query == 0 {
        return Err(last_error());
    }
    let query = EventHandle(query);
    let mut sample = EventSample::default();
    while sample.count < EVENT_CAP {
        let mut handles = [0; 8];
        let mut returned = 0;
        let ok = unsafe {
            EvtNext(
                query.0,
                handles.len() as u32,
                handles.as_mut_ptr(),
                1000,
                0,
                &mut returned,
            )
        };
        if ok == 0 {
            let error = last_error();
            if error == ERROR_NO_MORE_ITEMS {
                break;
            }
            // Discard incomplete queries instead of returning zero or an exact count.
            return Err(error);
        }
        for handle in &handles[..returned as usize] {
            let event = EventHandle(*handle);
            if sample.count == 0 {
                sample.latest_record = context.and_then(|ctx| record_id(ctx, event.0));
            }
            sample.count += 1;
        }
        if returned == 0 {
            break;
        }
    }
    Ok(sample)
}

fn report_events(report: &mut Report, rule: &EventRule, sample: EventSample) {
    let prefix = if sample.count >= EVENT_CAP {
        tr("At least ", "au moins ")
    } else {
        tr("", "")
    };
    let mut en = format!(
        "{}{} matching records in the last 24 hours. Log {}, provider {}, event {}.",
        prefix.en, sample.count, rule.log, rule.provider, rule.event_id
    );
    let mut fr = format!(
        "Le journal {} a enregistré {}{} fois l’événement {} du fournisseur {} au cours des dernières 24 heures.",
        rule.log, prefix.fr, sample.count, rule.event_id, rule.provider
    );
    if let Some(record) = sample.latest_record {
        en.push_str(&format!(" Latest record #{record}."));
        fr.push_str(&format!(" Dernier enregistrement nº {record}."));
    }
    let evidence = tr(&en, &fr);
    let review = sample.count >= rule.threshold;
    report.check(
        rule.id,
        rule.title,
        if review { "review" } else { "ok" },
        evidence,
    );
    if review {
        report.finding(rule.id, rule.title, evidence, rule.impact, rule.action);
        if let Some(finding) = report.findings.last_mut() {
            finding["observation"] = json!({"log":rule.log, "provider":rule.provider,
                "eventId":rule.event_id, "windowHours":24, "count":sample.count,
                "countIsLowerBound":sample.count>=EVENT_CAP,"latestRecordId":sample.latest_record});
            if matches!(rule.id, "storage.ntfs_structure" | "hardware.whea_uncorrected") {
                finding["severity"] = json!("critical");
            }
        }
    }
}

fn events(report: &mut Report, rules: &[EventRule]) {
    let path = wide("Event/System/EventRecordID");
    let raw_context = unsafe { EvtCreateRenderContext(1, &path.as_ptr(), EvtRenderContextValues) };
    let context = (raw_context != 0).then(|| EventHandle(raw_context));
    for rule in rules {
        match event_sample(rule, context.as_ref()) {
            Ok(sample) => report_events(report, rule, sample),
            Err(code) => report.unavailable(rule.id, rule.title, code),
        }
    }
}

#[derive(Default)]
struct Adapters {
    total: usize,
    up: usize,
    ethernet_up: usize,
    wifi_up: usize,
    unicast: usize,
    dns: usize,
    dhcp: usize,
}

enum NetworkError {
    Windows(u32),
    Description(Text<'static>),
}

impl NetworkError {
    fn record(self, report: &mut Report, id: &str, name: Text<'_>) {
        match self {
            Self::Windows(code) => report.unavailable(id, name, code),
            Self::Description(detail) => report.check(id, name, "unavailable", detail),
        }
    }
}

fn adapters() -> Result<Adapters, NetworkError> {
    let mut bytes = 15 * 1024u32;
    for _ in 0..3 {
        if bytes == 0 || bytes > 4 * 1024 * 1024 {
            return Err(NetworkError::Description(tr(
                "Adapter table exceeds the collection limit.",
                "La table des cartes réseau dépasse la limite de collecte.",
            )));
        }
        // u64 provides the alignment required by the SDK's structure and its unions.
        let mut storage = vec![0u64; (bytes as usize).div_ceil(size_of::<u64>())];
        let first: *mut IP_ADAPTER_ADDRESSES_LH = storage.as_mut_ptr().cast();
        let result = unsafe {
            GetAdaptersAddresses(
                AF_UNSPEC.into(),
                GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_FRIENDLY_NAME,
                ptr::null(),
                first,
                &mut bytes,
            )
        };
        if result == ERROR_BUFFER_OVERFLOW {
            continue;
        }
        if result == ERROR_NO_DATA {
            return Ok(Adapters::default());
        }
        if result != 0 {
            return Err(NetworkError::Windows(result));
        }
        let mut stats = Adapters::default();
        let base = storage.as_ptr() as usize;
        let limit = base + storage.len() * size_of::<u64>();
        let mut next = first;
        let mut traversed = 0usize;
        while !next.is_null() {
            let address = next as usize;
            if address < base
                || address > limit.saturating_sub(size_of::<IP_ADAPTER_ADDRESSES_LH>())
                || !next.is_aligned()
                || traversed >= storage.len()
            {
                return Err(NetworkError::Description(tr(
                    "Windows returned an inconsistent adapter table.",
                    "Windows a renvoyé une table de cartes réseau incohérente.",
                )));
            }
            // On the supported Windows 11 target each node is the LH structure.
            let adapter = unsafe { &*next };
            next = adapter.Next;
            traversed += 1;
            if adapter.IfType == IF_TYPE_SOFTWARE_LOOPBACK {
                continue;
            }
            stats.total += 1;
            if adapter.OperStatus == IfOperStatusUp {
                stats.up += 1;
                stats.ethernet_up += usize::from(adapter.IfType == IF_TYPE_ETHERNET_CSMACD);
                stats.wifi_up += usize::from(adapter.IfType == IF_TYPE_IEEE80211);
                stats.unicast += usize::from(!adapter.FirstUnicastAddress.is_null());
                stats.dns += usize::from(!adapter.FirstDnsServerAddress.is_null());
                stats.dhcp +=
                    usize::from(unsafe { adapter.Anonymous2.Flags } & IP_ADAPTER_DHCP_ENABLED != 0);
            }
        }
        return Ok(stats);
    }
    Err(NetworkError::Description(tr(
        "Adapter configuration changed during three collection attempts.",
        "La configuration des cartes réseau a changé lors de trois tentatives de lecture.",
    )))
}

fn default_routes() -> Result<(usize, usize), NetworkError> {
    let mut table = ptr::null_mut();
    let result = unsafe { GetIpForwardTable2(AF_UNSPEC, &mut table) };
    if result != 0 {
        return Err(NetworkError::Windows(result));
    }
    if table.is_null() {
        return Err(NetworkError::Description(tr(
            "Windows returned an empty table pointer.",
            "Windows n’a fourni aucune table de routage exploitable.",
        )));
    }
    struct RouteTable(*mut MIB_IPFORWARD_TABLE2);
    impl Drop for RouteTable {
        fn drop(&mut self) {
            unsafe { FreeMibTable(self.0.cast()) }
        }
    }
    let table = RouteTable(table);
    let len = unsafe { (*table.0).NumEntries } as usize;
    if len == 0 {
        return Ok((0, 0));
    }
    if len > 65536 {
        return Err(NetworkError::Description(tr(
            "Routing table exceeds the collection limit.",
            "La table de routage dépasse la limite de collecte.",
        )));
    }
    // The SDK's trailing Table[1] is a variable-size array with NumEntries rows.
    let first = unsafe { (&raw const (*table.0).Table).cast::<MIB_IPFORWARD_ROW2>() };
    let rows = unsafe { std::slice::from_raw_parts(first, len) };
    let (mut v4, mut v6) = (0, 0);
    for route in rows {
        if route.DestinationPrefix.PrefixLength == 0 {
            match unsafe { route.DestinationPrefix.Prefix.si_family } {
                AF_INET => v4 += 1,
                AF_INET6 => v6 += 1,
                _ => (),
            }
        }
    }
    Ok((v4, v6))
}

fn report_adapters(report: &mut Report, a: Adapters) {
    let id = "network.adapters";
    let detail = format!(
        "{} of {} non-loopback adapters up ({} Ethernet, {} Wi-Fi). Among active adapters, {} have a unicast address, {} list DNS servers, {} enable DHCPv4.",
        a.up, a.total, a.ethernet_up, a.wifi_up, a.unicast, a.dns, a.dhcp
    );
    let fr = format!(
        "Le nombre de cartes actives hors bouclage est de {} sur {}, dont {} en Ethernet et {} en Wi-Fi. Parmi les cartes actives, {} ont une adresse de monodiffusion, {} indiquent des serveurs DNS et {} utilisent DHCPv4.",
        a.up, a.total, a.ethernet_up, a.wifi_up, a.unicast, a.dns, a.dhcp
    );
    let detail = tr(&detail, &fr);
    let missing_address = a.up > 0 && a.unicast == 0;
    report.check(
        id,
        tr("Network adapters", "Cartes réseau"),
        if missing_address { "review" } else { "ok" },
        detail,
    );
    if missing_address {
        report.finding(id, tr("Active adapters have no unicast address", "Les cartes réseau actives n’ont pas d’adresse de monodiffusion"), detail,
            tr("IP connections through these adapters may be unavailable until an address is assigned.", "Ces cartes risquent de ne pas pouvoir établir de connexion IP avant de recevoir une adresse."),
            tr("Check whether an IP address is expected on this connection, then review its DHCP lease or static configuration.", "Vérifiez si cette connexion doit disposer d’une adresse IP, puis examinez le bail DHCP ou la configuration statique."));
    }
}

fn network(report: &mut Report) {
    let adapter_name = tr("Network adapters", "Cartes réseau");
    let route_name = tr("Default routes", "Routes par défaut");
    match adapters() {
        Ok(stats) => report_adapters(report, stats),
        Err(error) => error.record(report, "network.adapters", adapter_name),
    }
    match default_routes() {
        Ok((v4, v6)) => report.check("network.routes", route_name, "ok", tr(
            &format!("{v4} IPv4 and {v6} IPv6 default routes in the local table. External connectivity was not probed."),
            &format!("La table locale compte {v4} entrées de route par défaut en IPv4 et {v6} en IPv6. La connectivité externe n’a pas été testée."),
        )),
        Err(error) => error.record(report, "network.routes", route_name),
    }
}

struct DeviceSet(HDEVINFO);
impl Drop for DeviceSet {
    fn drop(&mut self) {
        unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

fn devices(report: &mut Report) {
    let id = "devices.present";
    let name = tr(
        "Present Plug and Play devices",
        "Périphériques Plug-and-Play présents",
    );
    let set = unsafe {
        SetupDiGetClassDevsW(
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_ALLCLASSES,
        )
    };
    if set == -1 {
        report.unavailable(id, name, last_error());
        return;
    }
    let set = DeviceSet(set);
    let mut problems = BTreeMap::new();
    let (mut seen, mut unavailable, mut disabled) = (0, 0, 0);
    let mut partial = None;
    loop {
        if seen >= 8192 {
            partial = Some((
                "Device enumeration reached the 8192-entry limit.".to_owned(),
                "L’inventaire a atteint la limite de 8 192 périphériques.".to_owned(),
            ));
            break;
        }
        let mut device = SP_DEVINFO_DATA {
            cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
            ..Default::default()
        };
        if unsafe { SetupDiEnumDeviceInfo(set.0, seen, &mut device) } == 0 {
            let code = last_error();
            if code != ERROR_NO_MORE_ITEMS {
                partial = Some((
                    format!("Device enumeration stopped with Windows error {code}."),
                    format!("L’inventaire s’est arrêté sur le code d’erreur Windows {code}."),
                ));
            }
            break;
        }
        seen += 1;
        let (mut flags, mut problem) = (0, 0);
        if unsafe { CM_Get_DevNode_Status(&mut flags, &mut problem, device.DevInst, 0) }
            != CR_SUCCESS
        {
            unavailable += 1;
        } else if flags & DN_HAS_PROBLEM != 0 {
            if problem == CM_PROB_DISABLED {
                disabled += 1;
            } else {
                *problems.entry(problem).or_insert(0usize) += 1;
            }
        }
    }
    let mut detail = format!(
        "{seen} present devices enumerated. {disabled} disabled (code 22). Status unavailable for {unavailable}."
    );
    let mut fr = format!(
        "Windows a recensé {seen} périphériques présents. Le total des périphériques désactivés (code 22) est de {disabled}. L’état reste indisponible pour {unavailable} périphériques."
    );
    if let Some((reason_en, reason_fr)) = &partial {
        detail.push_str(&format!(" {reason_en}"));
        fr.push_str(&format!(" {reason_fr}"));
    }
    for (code, count) in &problems {
        detail.push_str(&format!(" Code {code} on {count} device(s)."));
        fr.push_str(&format!(" Le code {code} apparaît {count} fois."));
    }
    let status = if partial.is_some() || unavailable != 0 {
        "partial"
    } else if !problems.is_empty() {
        "review"
    } else {
        "ok"
    };
    let detail = tr(&detail, &fr);
    report.check(id, name, status, detail);
    if !problems.is_empty() {
        report.finding(id, tr("Windows reports a device problem", "Windows signale un problème de périphérique"), detail,
            tr("Affected devices may have limited functionality.", "Certaines fonctions des périphériques concernés peuvent être indisponibles."),
            tr("In Device Manager, compare the reported problem code with the affected device's status before changing its driver.", "Dans le Gestionnaire de périphériques, vérifiez le code de problème et l’état du périphérique concerné avant de modifier son pilote."));
    }
}

enum Depth<'a> { Quick, Standard, Deep, Custom(&'a [String]) }

impl Depth<'_> {
    fn includes(&self, group: &str) -> bool {
        match self {
            Self::Quick => matches!(group, "services" | "network"),
            Self::Standard | Self::Deep => true,
            Self::Custom(groups) => groups.iter().any(|selected| selected == group),
        }
    }
}

fn inspect(depth: Depth<'_>) -> Value {
    let mut report = Report::default();
    if depth.includes("services") { services(&mut report); }
    if depth.includes("events") { events(&mut report, EVENTS); }
    if depth.includes("devices") { devices(&mut report); }
    if depth.includes("network") { network(&mut report); }
    events(&mut report, deep::HEALTH_EVENTS);
    if matches!(depth, Depth::Deep) {
        events(&mut report, deep::DEEP_EVENTS);
        deep::filesystem(&mut report);
    }
    json!({"findings": report.findings, "checks": report.checks})
}

pub fn scan_quick() -> Value { inspect(Depth::Quick) }
pub fn scan() -> Value { inspect(Depth::Standard) }
pub fn scan_deep() -> Value { inspect(Depth::Deep) }
pub fn scan_custom(groups: &[String]) -> Value { inspect(Depth::Custom(groups)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_or_trigger_started_services_are_not_failures() {
        assert!(!service_error(SERVICE_STOPPED, 0));
        assert!(!service_error(SERVICE_STOPPED, ERROR_SERVICE_NEVER_STARTED));
        assert!(!service_error(SERVICE_RUNNING, 5));
        assert!(service_error(SERVICE_STOPPED, 5));
    }

    #[test]
    fn evidence_threshold_is_specific_to_the_event() {
        for rule in EVENTS.iter().chain(deep::HEALTH_EVENTS).chain(deep::DEEP_EVENTS) {
            let mut report = Report::default();
            report_events(
                &mut report,
                rule,
                EventSample {
                    count: rule.threshold - 1,
                    latest_record: None,
                },
            );
            assert!(report.findings.is_empty());
            report_events(
                &mut report,
                rule,
                EventSample {
                    count: rule.threshold,
                    latest_record: Some(200),
                },
            );
            assert_eq!(report.findings.len(), 1);
            assert_eq!(report.findings[0]["cause"], "undetermined");
            assert!(
                report.findings[0]["evidence"]
                    .as_str()
                    .unwrap()
                    .contains("record #200")
            );
        }
    }

    #[test]
    fn both_languages_keep_event_identifiers_and_the_observed_count() {
        for rule in EVENTS.iter().chain(deep::HEALTH_EVENTS).chain(deep::DEEP_EVENTS) {
            let mut report = Report::default();
            report_events(
                &mut report,
                rule,
                EventSample {
                    count: EVENT_CAP,
                    latest_record: Some(987),
                },
            );
            let fr = &report.findings[0]["fr"];
            let detail = fr["evidence"].as_str().unwrap();
            assert!(detail.contains("au moins 32 fois"));
            assert!(detail.contains("nº 987"));
            assert!(detail.contains(rule.provider));
            assert!(detail.contains(&rule.event_id.to_string()));
            assert_eq!(report.checks[0]["fr"]["detail"], fr["evidence"]);
            for key in ["title", "impact", "recommendation"] {
                let translated = fr[key].as_str().unwrap();
                assert!(!translated.is_empty());
                assert_ne!(translated, report.findings[0][key].as_str().unwrap());
            }
        }
    }

    #[test]
    fn localized_error_keeps_the_windows_code() {
        let mut report = Report::default();
        NetworkError::Windows(10022).record(
            &mut report,
            "network.routes",
            tr("Default routes", "Routes par défaut"),
        );
        let check = &report.checks[0];
        assert!(check["detail"].as_str().unwrap().contains("10022"));
        assert_eq!(
            check["fr"]["detail"],
            "Windows a renvoyé le code d’erreur 10022."
        );
        assert_eq!(check["fr"]["name"], "Routes par défaut");
    }

    #[test]
    fn capped_event_count_is_a_lower_bound() {
        let mut report = Report::default();
        report_events(
            &mut report,
            &EVENTS[0],
            EventSample {
                count: EVENT_CAP,
                latest_record: None,
            },
        );
        assert!(
            report.checks[0]["detail"]
                .as_str()
                .unwrap()
                .starts_with("At least 32")
        );
    }

    #[test]
    fn address_check_requires_an_active_adapter() {
        let mut report = Report::default();
        report_adapters(&mut report, Adapters::default());
        report_adapters(
            &mut report,
            Adapters {
                total: 1,
                up: 1,
                unicast: 1,
                ..Default::default()
            },
        );
        assert!(report.findings.is_empty());
        report_adapters(
            &mut report,
            Adapters {
                total: 1,
                up: 1,
                unicast: 0,
                ..Default::default()
            },
        );
        assert_eq!(report.findings[0]["id"], "network.adapters");
    }

    #[test]
    fn inaccessible_channels_do_not_create_findings() {
        let mut report = Report::default();
        report.unavailable(
            "events.shutdown",
            tr("Unexpected shutdowns", "Arrêts inattendus"),
            5,
        );
        assert!(report.findings.is_empty());
        assert_eq!(report.checks[0]["status"], "unavailable");
    }
}
