//! Collecte locale en lecture seule des mesures matérielles Windows.

use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default, Serialize)]
struct Snapshot {
    cpu_name: Option<String>,
    cpu_percent: Option<f64>,
    cpu_clock_mhz: Option<u32>,
    logical_processors: Option<u32>,
    #[serde(flatten)]
    memory: Memory,
    memory_modules: Option<Vec<MemoryModule>>,
    #[serde(flatten)]
    network: Network,
    disk_total_bytes: Option<u64>,
    disk_free_bytes: Option<u64>,
    disk_volume: Option<String>,
    disk_models: Option<Vec<String>>,
    disk_read_bytes_per_sec: Option<f64>,
    disk_write_bytes_per_sec: Option<f64>,
    gpu_name: Option<String>,
    gpu_percent: Option<f64>,
    temperature_c: Option<f64>,
    battery_present: Option<bool>,
    battery_percent: Option<u8>,
}

#[derive(Default, Serialize)]
pub(crate) struct Memory {
    memory_total_bytes: Option<u64>,
    memory_used_bytes: Option<u64>,
    memory_available_bytes: Option<u64>,
    memory_load_percent: Option<u32>,
    memory_commit_used_bytes: Option<u64>,
    memory_commit_limit_bytes: Option<u64>,
    memory_commit_peak_bytes: Option<u64>,
    memory_commit_percent: Option<f64>,
    memory_cache_bytes: Option<u64>,
}

#[derive(Debug, PartialEq, Serialize)]
struct MemoryModule {
    size_bytes: Option<u64>,
    speed_mt_s: Option<u32>,
    configured_speed_mt_s: Option<u32>,
}

#[derive(Default, Serialize)]
pub(crate) struct Network {
    network_interfaces: Option<Vec<NetworkInterface>>,
    network_receive_bytes_per_sec: Option<f64>,
    network_send_bytes_per_sec: Option<f64>,
    network_latency_ms: Option<f64>,
    network_packet_loss_percent: Option<f64>,
}

#[derive(Serialize)]
struct NetworkInterface {
    index: u32,
    #[serde(rename = "type")]
    kind: &'static str,
    state: &'static str,
    hardware: bool,
    receive_link_bits_per_sec: Option<u64>,
    send_link_bits_per_sec: Option<u64>,
    receive_bytes_per_sec: Option<f64>,
    send_bytes_per_sec: Option<f64>,
}

#[cfg(windows)]
pub(crate) use telemetry::{NetworkWindow, memory};

/// Prend un instantané local. À appeler hors du fil d'interface car les
/// compteurs d'activité nécessitent deux lectures espacées.
pub fn snapshot() -> Value {
    #[cfg(windows)]
    let data = windows::collect();
    #[cfg(not(windows))]
    let data = Snapshot::default();

    json!(data)
}

#[cfg(windows)]
mod telemetry {
    use super::{Memory, MemoryModule, Network, NetworkInterface};
    use std::{collections::BTreeMap, mem::{offset_of, size_of}, ptr::null_mut, time::{Duration, Instant}};
    use windows_sys::Win32::{
        Foundation::ERROR_SUCCESS,
        NetworkManagement::{
            IpHelper::{
                FreeMibTable, GetIfTable2, IF_TYPE_ETHERNET_CSMACD, IF_TYPE_IEEE80211,
                IF_TYPE_PPP, IF_TYPE_SOFTWARE_LOOPBACK, IF_TYPE_TUNNEL, IF_TYPE_WWANPP,
                IF_TYPE_WWANPP2, MIB_IF_ROW2, MIB_IF_TABLE2,
            },
            Ndis::{
                IF_OPER_STATUS, IfOperStatusDormant, IfOperStatusDown, IfOperStatusLowerLayerDown,
                IfOperStatusNotPresent, IfOperStatusTesting, IfOperStatusUp,
            },
        },
        System::{
            ProcessStatus::{K32GetPerformanceInfo, PERFORMANCE_INFORMATION},
            SystemInformation::{GetSystemFirmwareTable, GlobalMemoryStatusEx, MEMORYSTATUSEX, RSMB},
        },
    };

    pub(crate) fn memory() -> Memory {
        let mut stats = Memory::default();
        let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        // SAFETY: Le tampon inscriptible annonce sa taille.
        if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
            stats.memory_total_bytes = Some(status.ullTotalPhys);
            stats.memory_available_bytes = Some(status.ullAvailPhys);
            stats.memory_used_bytes = status.ullTotalPhys.checked_sub(status.ullAvailPhys);
            stats.memory_load_percent = (status.dwMemoryLoad <= 100).then_some(status.dwMemoryLoad);
        }
        let size = size_of::<PERFORMANCE_INFORMATION>() as u32;
        let mut info = PERFORMANCE_INFORMATION { cb: size, ..Default::default() };
        // SAFETY: Le tampon inscriptible et le paramètre size correspondent à sa taille.
        if unsafe { K32GetPerformanceInfo(&mut info, size) } != 0 && info.PageSize > 0 {
            let bytes = |pages: usize| (pages as u64).checked_mul(info.PageSize as u64);
            stats.memory_commit_used_bytes = bytes(info.CommitTotal);
            stats.memory_commit_limit_bytes = bytes(info.CommitLimit);
            stats.memory_commit_peak_bytes = bytes(info.CommitPeak);
            stats.memory_cache_bytes = bytes(info.SystemCache);
            stats.memory_commit_percent = commit_percent(info.CommitTotal, info.CommitLimit);
        }
        stats
    }

    fn commit_percent(used: usize, limit: usize) -> Option<f64> {
        (limit > 0 && used <= limit).then(|| used as f64 / limit as f64 * 100.0)
    }

    pub(super) fn memory_modules() -> Option<Vec<MemoryModule>> {
        const MAX_BYTES: u32 = 1024 * 1024;
        // SAFETY: La première lecture utilise un tampon nul et retourne sa taille.
        let capacity = unsafe { GetSystemFirmwareTable(RSMB, 0, null_mut(), 0) };
        if !(8..=MAX_BYTES).contains(&capacity) {
            return None;
        }
        let mut buffer = vec![0; capacity as usize];
        // SAFETY: Ce tampon inscriptible contient les capacity octets annoncés.
        let size = unsafe { GetSystemFirmwareTable(RSMB, 0, buffer.as_mut_ptr(), capacity) };
        if size != capacity {
            return None;
        }
        parse_memory_modules(&buffer)
    }

    fn parse_memory_modules(buffer: &[u8]) -> Option<Vec<MemoryModule>> {
        let speed_is_transfer_rate = (buffer.get(1)?, buffer.get(2)?) >= (&3, &1);
        let declared = u32::from_le_bytes(buffer.get(4..8)?.try_into().ok()?) as usize;
        let mut entries = buffer.get(8..)?.get(..declared)?;
        let mut modules = Vec::new();
        while !entries.is_empty() {
            let entry_type = *entries.first()?;
            let length = *entries.get(1)? as usize;
            if length < 4 {
                return None;
            }
            let entry = entries.get(..length)?;
            let tail = entries.get(length..)?;
            let next = tail.windows(2).position(|bytes| bytes == [0, 0])?;
            entries = tail.get(next + 2..)?;
            if entry_type == 127 {
                break;
            }
            if entry_type == 17 {
                if let Some(module) = module(entry, speed_is_transfer_rate)? {
                    modules.push(module);
                    if modules.len() > 512 { return None; }
                }
            }
        }
        (!modules.is_empty()).then_some(modules)
    }

    fn module(entry: &[u8], speed_is_transfer_rate: bool) -> Option<Option<MemoryModule>> {
        let word = |offset| entry.get(offset..offset + 2)?.try_into().ok().map(u16::from_le_bytes);
        let dword = |offset| entry.get(offset..offset + 4)?.try_into().ok().map(u32::from_le_bytes);
        let size_bytes = match word(0x0c)? {
            0 => return Some(None),
            0xffff => None,
            0x7fff => dword(0x1c).filter(|value| (1..=0x7fff_ffff).contains(value)).map(|value| u64::from(value) << 20),
            value if value & 0x8000 != 0 => Some(u64::from(value & 0x7fff) << 10).filter(|&bytes| bytes > 0),
            value => Some(u64::from(value) << 20),
        };
        let speed = |base, extended| {
            if !speed_is_transfer_rate {
                return None;
            }
            match word(base)? {
                0 => None,
                0xffff => dword(extended).filter(|value| (65_535..=0x7fff_ffff).contains(value)),
                value => Some(u32::from(value)),
            }
        };
        Some(Some(MemoryModule {
            size_bytes,
            speed_mt_s: speed(0x15, 0x54),
            configured_speed_mt_s: speed(0x20, 0x58),
        }))
    }

    #[derive(Clone, Copy)]
    struct Interface {
        index: u32,
        kind: u32,
        oper_status: IF_OPER_STATUS,
        hardware: bool,
        link: [u64; 2],
        octets: [u64; 2],
    }

    struct InterfaceTable(*mut MIB_IF_TABLE2);

    impl Drop for InterfaceTable {
        fn drop(&mut self) {
            // SAFETY: Cette table est allouée et documentée par GetIfTable2.
            unsafe { FreeMibTable(self.0.cast()) };
        }
    }

    fn interfaces() -> Option<BTreeMap<u64, Interface>> {
        const MAX_INTERFACES: usize = 4096;
        let mut table = null_mut();
        // SAFETY: Table reçoit l'adresse d'un tampon alloué par Windows.
        if unsafe { GetIfTable2(&mut table) } != ERROR_SUCCESS || table.is_null() {
            return None;
        }
        let table = InterfaceTable(table);
        // SAFETY: Après succès la table contient le compteur SDK.
        let count = unsafe { (*table.0).NumEntries } as usize;
        if count == 0 { return Some(BTreeMap::new()); }
        if count > MAX_INTERFACES { return None; }
        // SAFETY: Le champ Table inline est un tableau souple après son padding Win32.
        // Le système a alloué count entrées initialisées de taille et d'alignement SDK.
        let rows = unsafe {
            let pointer = table.0.cast::<u8>().add(offset_of!(MIB_IF_TABLE2, Table)).cast::<MIB_IF_ROW2>();
            std::slice::from_raw_parts(pointer, count)
        };
        Some(rows.iter().filter(|row| row.Type != IF_TYPE_SOFTWARE_LOOPBACK).map(|row| {
            // SAFETY: NET_LUID.Value représente les mêmes bits que les champs du SDK.
            let id = unsafe { row.InterfaceLuid.Value };
            let data = Interface {
                index: row.InterfaceIndex,
                kind: row.Type,
                oper_status: row.OperStatus,
                // HardwareInterface est le premier bit documenté de l'octet Win32.
                hardware: row.InterfaceAndOperStatusFlags._bitfield & 1 != 0,
                link: [row.ReceiveLinkSpeed, row.TransmitLinkSpeed],
                octets: [row.InOctets, row.OutOctets],
            };
            (id, data)
        }).collect())
    }

    fn interface_kind(kind: u32) -> &'static str {
        match kind {
            IF_TYPE_ETHERNET_CSMACD => "ethernet",
            IF_TYPE_IEEE80211 => "wifi",
            IF_TYPE_PPP => "ppp",
            IF_TYPE_TUNNEL => "tunnel",
            IF_TYPE_WWANPP | IF_TYPE_WWANPP2 => "mobile",
            _ => "other",
        }
    }

    #[allow(non_upper_case_globals)]
    fn interface_state(status: IF_OPER_STATUS) -> &'static str {
        match status {
            IfOperStatusUp => "up",
            IfOperStatusDown => "down",
            IfOperStatusTesting => "testing",
            IfOperStatusDormant => "dormant",
            IfOperStatusNotPresent => "not_present",
            IfOperStatusLowerLayerDown => "lower_layer_down",
            _ => "unknown",
        }
    }

    fn rate(previous: u64, current: u64, duration: Duration) -> Option<f64> {
        if duration.is_zero() || previous == u64::MAX || current == u64::MAX {
            return None;
        }
        let delta = current.checked_sub(previous)?;
        Some(delta as f64 / duration.as_secs_f64())
    }

    pub(crate) struct NetworkWindow {
        before: BTreeMap<u64, Interface>,
        started: Instant,
    }

    impl NetworkWindow {
        pub(crate) fn start() -> Option<Self> {
            let before = interfaces()?;
            Some(Self { before, started: Instant::now() })
        }

        pub(crate) fn finish(start: Option<Self>) -> Network {
            let Some(current) = interfaces() else { return Network::default() };
            let elapsed = start.as_ref().map(|sample| sample.started.elapsed());
            report_network(start.as_ref().map(|sample| &sample.before), current, elapsed)
        }
    }

    fn report_network(before: Option<&BTreeMap<u64, Interface>>, current: BTreeMap<u64, Interface>, elapsed: Option<Duration>) -> Network {
        let mut rows = Vec::with_capacity(current.len());
        let mut aggregate = [Some(0.0), Some(0.0)];
        let mut hardware_up = 0;
        for (id, row) in current {
            let up = row.oper_status == IfOperStatusUp;
            let previous = before.and_then(|table| table.get(&id)).filter(|prior| {
                up && prior.oper_status == IfOperStatusUp && prior.index == row.index && prior.kind == row.kind
                    && prior.hardware == row.hardware
            });
            let [receive, send] = std::array::from_fn(|direction| {
                rate(previous?.octets[direction], row.octets[direction], elapsed?)
            });
            if up && row.hardware {
                hardware_up += 1;
                aggregate[0] = aggregate[0].zip(receive).map(|(sum, next)| sum + next);
                aggregate[1] = aggregate[1].zip(send).map(|(sum, next)| sum + next);
            }
            let has_link = |speed| (up && speed > 0 && speed < u64::MAX).then_some(speed);
            rows.push(NetworkInterface {
                index: row.index, kind: interface_kind(row.kind), state: interface_state(row.oper_status),
                hardware: row.hardware, receive_link_bits_per_sec: has_link(row.link[0]),
                send_link_bits_per_sec: has_link(row.link[1]), receive_bytes_per_sec: receive, send_bytes_per_sec: send,
            });
        }
        rows.sort_by_key(|row| row.index);
        Network {
            network_interfaces: Some(rows),
            network_receive_bytes_per_sec: (hardware_up > 0).then_some(aggregate[0]).flatten(),
            network_send_bytes_per_sec: (hardware_up > 0).then_some(aggregate[1]).flatten(),
            ..Network::default()
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn memory_ratio_requires_a_valid_denominator() {
            assert_eq!(commit_percent(0, 3), Some(0.0));
            assert_eq!(commit_percent(2, 8), Some(25.0));
            assert_eq!(commit_percent(4, 3), None);
            assert_eq!(commit_percent(0, 0), None);
        }

        #[test]
        fn firmware_parser_handles_unknown_missing_and_extended_values() {
            let mut table = vec![0, 3, 6, 0, 0, 0, 0, 0];
            let mut module = [0u8; 0x5c];
            module[0] = 17;
            module[1] = module.len() as u8;
            module[0x0c..0x0e].copy_from_slice(&0x7fffu16.to_le_bytes());
            module[0x1c..0x20].copy_from_slice(&32768u32.to_le_bytes());
            module[0x15..0x17].copy_from_slice(&0xffffu16.to_le_bytes());
            module[0x54..0x58].copy_from_slice(&70000u32.to_le_bytes());
            module[0x20..0x22].copy_from_slice(&3200u16.to_le_bytes());
            table.extend_from_slice(&module);
            table.extend_from_slice(b"ignored serial\0\0");
            module[0x0c..0x0e].copy_from_slice(&[0, 0]);
            table.extend_from_slice(&module);
            table.extend_from_slice(&[0, 0, 127, 4, 0, 0, 0, 0]);
            let size = (table.len() - 8) as u32;
            table[4..8].copy_from_slice(&size.to_le_bytes());
            assert_eq!(parse_memory_modules(&table), Some(vec![MemoryModule {
                size_bytes: Some(32 << 30), speed_mt_s: Some(70000), configured_speed_mt_s: Some(3200),
            }]));
            table[1] = 2;
            assert_eq!(parse_memory_modules(&table).unwrap()[0].speed_mt_s, None);
            table.pop();
            assert!(parse_memory_modules(&table).is_none());
        }

        #[test]
        fn network_excludes_virtual_totals_and_drops_reset_counters() {
            let row = Interface { index: 1, kind: IF_TYPE_ETHERNET_CSMACD, oper_status: IfOperStatusUp,
                hardware: true, link: [1_000_000_000, u64::MAX], octets: [20, 400] };
            let virtual_before = Interface { index: 2, hardware: false, ..row };
            let first = BTreeMap::from([(15, row), (20, virtual_before)]);
            let current = Interface { octets: [1020, 100], ..row };
            let virtual_after = Interface { octets: [5020, 1400], ..virtual_before };
            let network = report_network(Some(&first), BTreeMap::from([(20, virtual_after), (15, current)]), Some(Duration::from_secs(2)));
            assert_eq!(network.network_receive_bytes_per_sec, Some(500.0));
            assert_eq!(network.network_send_bytes_per_sec, None);
            let rows = network.network_interfaces.unwrap();
            assert_eq!(rows[0].index, 1);
            assert_eq!(rows[0].receive_link_bits_per_sec, Some(1_000_000_000));
            assert_eq!(rows[0].send_link_bits_per_sec, None);
            assert_eq!(rows[1].receive_bytes_per_sec, Some(2500.0));
            assert_eq!(rate(17, 17, Duration::from_secs(1)), Some(0.0));
            assert_eq!(rate(17, 17, Duration::ZERO), None);
        }

        #[test]
        #[ignore = "interroge les mesures mémoire, firmware et réseau réelles de Windows"]
        fn windows_memory_and_network_smoke() {
            let report = super::super::snapshot();
            let available = report["memory_available_bytes"].as_u64();
            if let Some(available) = available {
                let total = report["memory_total_bytes"].as_u64().unwrap();
                assert_eq!(report["memory_used_bytes"].as_u64(), total.checked_sub(available));
            }
            let commit = report["memory_commit_percent"].as_f64();
            if let Some(commit) = commit {
                assert!((0.0..=100.0).contains(&commit));
                assert!(report["memory_commit_used_bytes"].as_u64().unwrap()
                    <= report["memory_commit_limit_bytes"].as_u64().unwrap());
            }
            let modules = report["memory_modules"].as_array();
            let interfaces = report["network_interfaces"].as_array();
            let receive = report["network_receive_bytes_per_sec"].as_f64();
            let send = report["network_send_bytes_per_sec"].as_f64();
            for throughput in [receive, send].into_iter().flatten() {
                assert!(throughput.is_finite() && throughput >= 0.0);
            }
            assert!(report["network_latency_ms"].is_null());
            assert!(report["network_packet_loss_percent"].is_null());
            println!("available={} commit={} modules={} interfaces={} receive={} send={}",
                available.is_some(), commit.is_some(), modules.map(Vec::len).unwrap_or_default(),
                interfaces.map(Vec::len).unwrap_or_default(), receive.is_some(), send.is_some());
        }
    }
}

#[cfg(windows)]
mod windows {
    use super::Snapshot;
    use std::{
        mem::{size_of, size_of_val},
        ptr::{null, null_mut},
        thread::sleep,
        time::{Duration, Instant},
    };
    use windows_sys::{
        Win32::{
            Devices::DeviceAndDriverInstallation::{
                DIGCF_PRESENT, GUID_DEVCLASS_DISKDRIVE, HDEVINFO, SETUP_DI_REGISTRY_PROPERTY,
                SP_DEVINFO_DATA, SPDRP_DEVICEDESC, SPDRP_FRIENDLYNAME, SetupDiDestroyDeviceInfoList,
                SetupDiEnumDeviceInfo, SetupDiGetClassDevsW, SetupDiGetDeviceRegistryPropertyW,
            },
            Foundation::{
                ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, FILETIME, GetLastError, INVALID_HANDLE_VALUE,
                MAX_PATH,
            },
            Graphics::Gdi::{
                DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICE_MIRRORING_DRIVER,
                DISPLAY_DEVICE_PRIMARY_DEVICE, DISPLAY_DEVICEW, EnumDisplayDevicesW,
            },
            Storage::FileSystem::{GetDiskFreeSpaceExW, GetVolumePathNameW},
            System::{
                Performance::{
                    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE,
                    PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY,
                    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData,
                    PdhGetFormattedCounterValue, PdhOpenQueryW,
                },
                Power::{
                    CallNtPowerInformation, GetSystemPowerStatus, PROCESSOR_POWER_INFORMATION,
                    ProcessorInformation, SYSTEM_POWER_STATUS,
                },
                Registry::{HKEY_LOCAL_MACHINE, REG_SZ, RRF_RT_REG_SZ, RegGetValueW},
                SystemInformation::{
                    GetSystemWindowsDirectoryW,
                },
                Threading::{
                    ALL_PROCESSOR_GROUPS, GetActiveProcessorCount, GetActiveProcessorGroupCount,
                    GetSystemTimes,
                },
            },
        },
        w,
    };

    const NATIVE_SAMPLE_WINDOW: Duration = Duration::from_millis(150);
    const PDH_SAMPLE_WINDOW: Duration = Duration::from_secs(1);
    // Options de Pdh.h absentes des liaisons windows-sys 0.61.2.
    const PDH_FMT_NOSCALE: u32 = 0x0000_1000;
    const PDH_FMT_NOCAP100: u32 = 0x0000_8000;

    pub(super) fn collect() -> Snapshot {
        let mut data = Snapshot::default();
        // SAFETY: Ces appels n'ont aucun paramètre pointeur.
        let (processors, groups) = unsafe {
            (
                GetActiveProcessorCount(ALL_PROCESSOR_GROUPS),
                GetActiveProcessorGroupCount(),
            )
        };
        data.logical_processors = (processors > 0).then_some(processors);
        data.cpu_name = processor_name();
        if groups == 1 && processors > 0 {
            data.cpu_clock_mhz = processor_clock(processors);
        }

        if let Some((directory, volume)) = windows_volume() {
            data.disk_volume = volume;
            if let Some((total, available)) = disk_space(&directory) {
                data.disk_total_bytes = Some(total);
                data.disk_free_bytes = Some(available);
            }
        }

        let drive = data.disk_volume.as_deref().and_then(drive_instance);
        let query = (drive.is_some() || groups > 1).then(Query::open).flatten();
        let disk_read = query.as_ref().zip(drive).and_then(|(query, drive)| {
            query.add_counter(&format!(r"\LogicalDisk({drive})\Disk Read Bytes/sec"))
        });
        let disk_write = query.as_ref().zip(drive).and_then(|(query, drive)| {
            query.add_counter(&format!(r"\LogicalDisk({drive})\Disk Write Bytes/sec"))
        });
        let cpu_all_groups = query
            .as_ref()
            .filter(|_| groups > 1)
            .and_then(|query| query.add_counter(r"\Processor Information(_Total)\% Processor Time"));
        let query = query.filter(|query| {
            (disk_read.is_some() || disk_write.is_some() || cpu_all_groups.is_some())
                && query.collect()
        });
        let gpu = crate::performance_sample::GpuWindow::start();
        let cpu_start = (groups == 1).then(processor_times).flatten();
        let network = super::NetworkWindow::start();
        let start = Instant::now();

        data.memory = super::memory();
        data.memory_modules = super::telemetry::memory_modules();
        data.disk_models = disk_models();
        data.gpu_name = primary_display_adapter();
        (data.battery_present, data.battery_percent) = battery();

        if query.is_some() || cpu_start.is_some() || gpu.is_some() || network.is_some() {
            let window = if query.is_some() || gpu.is_some() || network.is_some() {
                PDH_SAMPLE_WINDOW
            } else {
                NATIVE_SAMPLE_WINDOW
            };
            let remaining = window.saturating_sub(start.elapsed());
            if !remaining.is_zero() {
                sleep(remaining);
            }
        }
        data.network = super::NetworkWindow::finish(network);
        data.gpu_percent = gpu.and_then(crate::performance_sample::GpuWindow::finish);
        data.cpu_percent = cpu_start.and_then(|start| start.usage(processor_times()?));
        if let Some(query) = query.filter(Query::collect) {
            data.disk_read_bytes_per_sec = disk_read.and_then(|counter| query.value(counter));
            data.disk_write_bytes_per_sec = disk_write.and_then(|counter| query.value(counter));
            if groups > 1 {
                data.cpu_percent = cpu_all_groups
                    .and_then(|counter| query.value(counter))
                    .filter(|&value| value <= 100.0);
            }
        }
        data
    }

    fn processor_name() -> Option<String> {
        let mut buffer = [0u16; 256];
        let mut bytes = size_of_val(&buffer) as u32;
        // SAFETY: Noms terminés par NUL. Le tampon de sortie et sa taille concordent.
        let result = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"),
                w!("ProcessorNameString"),
                RRF_RT_REG_SZ,
                null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut bytes,
            )
        };
        (result == ERROR_SUCCESS)
            .then(|| wide_name(&buffer))
            .flatten()
    }

    fn processor_clock(processors: u32) -> Option<u32> {
        let mut speeds = vec![PROCESSOR_POWER_INFORMATION::default(); processors as usize];
        let bytes = u32::try_from(size_of_val(speeds.as_slice())).ok()?;
        // SAFETY: Lecture ProcessorInformation documentée. Entrée nulle et tampon
        // dimensionné pour le groupe unique de processeurs actifs.
        let result = unsafe {
            CallNtPowerInformation(
                ProcessorInformation,
                null(),
                0,
                speeds.as_mut_ptr().cast(),
                bytes,
            )
        };
        (result == 0).then_some(())?;
        let mut sum = 0u64;
        for speed in speeds {
            if speed.CurrentMhz == 0 {
                return None;
            }
            sum += u64::from(speed.CurrentMhz);
        }
        Some((sum / u64::from(processors)) as u32)
    }

    #[derive(Clone, Copy)]
    struct ProcessorTimes {
        idle: u64,
        kernel: u64,
        user: u64,
    }

    impl ProcessorTimes {
        fn usage(self, end: Self) -> Option<f64> {
            let kernel = end.kernel.checked_sub(self.kernel)?;
            let user = end.user.checked_sub(self.user)?;
            let idle = end.idle.checked_sub(self.idle)?;
            let total = kernel.checked_add(user)?;
            let busy = total.checked_sub(idle)?;
            (total > 0).then(|| 100.0 * busy as f64 / total as f64)
        }
    }

    fn processor_times() -> Option<ProcessorTimes> {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        // SAFETY: Les trois sorties pointent vers des FILETIME valides et distincts.
        (unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } != 0).then(|| ProcessorTimes {
            idle: filetime_ticks(idle),
            kernel: filetime_ticks(kernel),
            user: filetime_ticks(user),
        })
    }

    fn filetime_ticks(time: FILETIME) -> u64 {
        (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
    }

    fn windows_volume() -> Option<([u16; MAX_PATH as usize], Option<String>)> {
        let mut directory = [0u16; MAX_PATH as usize];
        // SAFETY: Le tampon UTF-16 est inscriptible sur la longueur donnée.
        let len = unsafe { GetSystemWindowsDirectoryW(directory.as_mut_ptr(), MAX_PATH) } as usize;
        if len == 0 || len >= directory.len() || directory[len] != 0 {
            return None;
        }
        let mut volume = [0u16; MAX_PATH as usize];
        // SAFETY: Le chemin d'entrée est terminé par NUL. La capacité de sortie est en UTF-16.
        let ok = unsafe { GetVolumePathNameW(directory.as_ptr(), volume.as_mut_ptr(), MAX_PATH) };
        let volume = (ok != 0).then(|| wide_name(&volume)).flatten();
        Some((directory, volume))
    }

    fn disk_space(directory: &[u16]) -> Option<(u64, u64)> {
        let mut total = 0;
        let mut available = 0;
        // SAFETY: Le chemin issu de windows_volume est terminé par NUL. Les
        // deux entiers de sortie ont le type et la largeur attendus.
        let ok = unsafe {
            GetDiskFreeSpaceExW(directory.as_ptr(), &mut available, &mut total, null_mut())
        };
        (ok != 0 && available <= total).then_some((total, available))
    }

    fn drive_instance(volume: &str) -> Option<&str> {
        match volume.as_bytes() {
            [b'A'..=b'Z' | b'a'..=b'z', b':', b'\\'] => volume.get(..2),
            _ => None,
        }
    }

    struct Query(PDH_HQUERY);

    impl Query {
        fn open() -> Option<Self> {
            let mut handle = null_mut();
            // SAFETY: En l'absence de source, la requête utilise les compteurs locaux.
            let result = unsafe { PdhOpenQueryW(null(), 0, &mut handle) };
            if result != ERROR_SUCCESS || handle.is_null() {
                return None;
            }
            Some(Self(handle))
        }

        fn add_counter(&self, path: &str) -> Option<PDH_HCOUNTER> {
            let path: Vec<u16> = path.encode_utf16().chain([0]).collect();
            let mut counter = null_mut();
            // SAFETY: La requête est ouverte et le chemin UTF-16 est terminé par NUL.
            let result = unsafe { PdhAddEnglishCounterW(self.0, path.as_ptr(), 0, &mut counter) };
            (result == ERROR_SUCCESS && !counter.is_null()).then_some(counter)
        }

        fn collect(&self) -> bool {
            // SAFETY: Le handle de requête est valide jusqu'à Drop.
            unsafe { PdhCollectQueryData(self.0) == ERROR_SUCCESS }
        }

        fn value(&self, counter: PDH_HCOUNTER) -> Option<f64> {
            let mut value = PDH_FMT_COUNTERVALUE::default();
            let format = PDH_FMT_DOUBLE | PDH_FMT_NOCAP100 | PDH_FMT_NOSCALE;
            // SAFETY: Le compteur appartient à cette requête. La sortie est inscriptible.
            let result =
                unsafe { PdhGetFormattedCounterValue(counter, format, null_mut(), &mut value) };
            if result != ERROR_SUCCESS
                || !matches!(value.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA)
            {
                return None;
            }
            // SAFETY: L'appel a réussi et PDH_FMT_DOUBLE sélectionne doubleValue.
            let number = unsafe { value.Anonymous.doubleValue };
            (number.is_finite() && number >= 0.0).then_some(number)
        }
    }

    impl Drop for Query {
        fn drop(&mut self) {
            // SAFETY: Cette instance possède la requête et ses compteurs.
            unsafe { PdhCloseQuery(self.0) };
        }
    }

    struct DeviceList(HDEVINFO);

    impl DeviceList {
        fn name(
            &self,
            device: &SP_DEVINFO_DATA,
            property: SETUP_DI_REGISTRY_PROPERTY,
        ) -> Option<String> {
            let mut buffer = [0u16; 512];
            let mut registry_type = 0;
            // SAFETY: Le périphérique appartient à cet ensemble. Le tampon de sortie
            // est aligné pour UTF-16 et sa taille est exprimée en octets.
            let ok = unsafe {
                SetupDiGetDeviceRegistryPropertyW(
                    self.0,
                    device,
                    property,
                    &mut registry_type,
                    buffer.as_mut_ptr().cast(),
                    size_of_val(&buffer) as u32,
                    null_mut(),
                )
            };
            (ok != 0 && registry_type == REG_SZ)
                .then(|| wide_name(&buffer))
                .flatten()
        }
    }

    impl Drop for DeviceList {
        fn drop(&mut self) {
            // SAFETY: Cette instance possède l'ensemble retourné par SetupAPI.
            unsafe { SetupDiDestroyDeviceInfoList(self.0) };
        }
    }

    fn disk_models() -> Option<Vec<String>> {
        // SAFETY: GUID de classe valide. Les filtres d'énumérateur et de fenêtre sont optionnels.
        let handle = unsafe {
            SetupDiGetClassDevsW(&GUID_DEVCLASS_DISKDRIVE, null(), null_mut(), DIGCF_PRESENT)
        };
        if handle == INVALID_HANDLE_VALUE as isize {
            return None;
        }
        let list = DeviceList(handle);
        let mut names = Vec::new();
        for index in 0.. {
            let mut device = SP_DEVINFO_DATA {
                cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            // SAFETY: L'ensemble est valide et la structure de sortie indique sa taille.
            if unsafe { SetupDiEnumDeviceInfo(list.0, index, &mut device) } == 0 {
                // SAFETY: Lecture immédiate du code d'erreur de ce fil.
                return (unsafe { GetLastError() } == ERROR_NO_MORE_ITEMS).then_some(names);
            }
            if let Some(name) = list
                .name(&device, SPDRP_FRIENDLYNAME)
                .or_else(|| list.name(&device, SPDRP_DEVICEDESC))
            {
                names.push(name);
            }
        }
        None
    }

    fn primary_display_adapter() -> Option<String> {
        for index in 0.. {
            let mut device = DISPLAY_DEVICEW {
                cb: size_of::<DISPLAY_DEVICEW>() as u32,
                ..Default::default()
            };
            // SAFETY: Le nom nul énumère les adaptateurs de la session locale.
            // La structure de sortie est inscriptible et annonce sa taille.
            if unsafe { EnumDisplayDevicesW(null(), index, &mut device, 0) } == 0 {
                return None;
            }
            let flags = device.StateFlags;
            let expected = DISPLAY_DEVICE_ATTACHED_TO_DESKTOP | DISPLAY_DEVICE_PRIMARY_DEVICE;
            if flags & expected == expected && flags & DISPLAY_DEVICE_MIRRORING_DRIVER == 0 {
                return wide_name(&device.DeviceString);
            }
        }
        None
    }

    fn battery() -> (Option<bool>, Option<u8>) {
        let mut state = SYSTEM_POWER_STATUS::default();
        // SAFETY: La structure de sortie est valide et inscriptible.
        if unsafe { GetSystemPowerStatus(&mut state) } == 0 || state.BatteryFlag == 255 {
            return (None, None);
        }
        let present = state.BatteryFlag & 128 == 0;
        let percent =
            (present && state.BatteryLifePercent <= 100).then_some(state.BatteryLifePercent);
        (Some(present), percent)
    }

    fn wide_name(buffer: &[u16]) -> Option<String> {
        let length = buffer.iter().position(|&unit| unit == 0)?;
        let name = String::from_utf16_lossy(&buffer[..length]);
        let name = name.trim();
        (!name.is_empty()).then(|| name.to_owned())
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::hint::black_box;
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

        #[test]
        fn processor_load_uses_deltas_and_subtracts_idle_from_kernel_time() {
            let start = ProcessorTimes {
                idle: 100,
                kernel: 200,
                user: 300,
            };
            let end = ProcessorTimes {
                idle: 140,
                kernel: 250,
                user: 350,
            };
            assert_eq!(start.usage(end), Some(60.0));
            assert_eq!(start.usage(start), None);
            assert_eq!(end.usage(start), None);
            assert_eq!(start.usage(ProcessorTimes { idle: 400, ..end }), None);
        }

        #[test]
        fn disk_counter_is_bound_to_a_drive_letter_root() {
            assert_eq!(drive_instance("C:\\"), Some("C:"));
            assert_eq!(drive_instance("C:\\mnt\\"), None);
            assert_eq!(drive_instance("\\\\server\\share\\"), None);
        }

        fn process_cpu_ticks() -> u64 {
            let [mut creation, mut exit, mut kernel, mut user] = [FILETIME::default(); 4];
            // SAFETY: Le pseudo-handle désigne ce processus. Les quatre sorties sont valides.
            let ok = unsafe {
                GetProcessTimes(GetCurrentProcess(), &mut creation, &mut exit, &mut kernel, &mut user)
            };
            assert_ne!(ok, 0);
            filetime_ticks(kernel) + filetime_ticks(user)
        }

        #[test]
        #[ignore = "mesure locale d'environ 30 secondes"]
        fn hardware_snapshot_benchmark() {
            const RUNS: usize = 30;
            let keys = [
                "cpu_name",
                "cpu_percent",
                "cpu_clock_mhz",
                "memory_total_bytes",
                "disk_total_bytes",
                "disk_models",
                "gpu_name",
                "disk_read_bytes_per_sec",
                "disk_write_bytes_per_sec",
            ];
            let mut present = [0usize; 9];
            let mut milliseconds = [0.0f64; RUNS];
            let start_cpu = process_cpu_ticks();
            let start_wall = Instant::now();
            for duration in &mut milliseconds {
                let start = Instant::now();
                let sample = black_box(super::super::snapshot());
                *duration = start.elapsed().as_secs_f64() * 1_000.0;
                for (key, count) in keys.iter().zip(&mut present) {
                    *count += usize::from(!sample[key].is_null());
                }
                if let Some(percent) = sample["cpu_percent"].as_f64() {
                    assert!((0.0..=100.0).contains(&percent));
                }
                if let Some(used) = sample["memory_used_bytes"].as_u64() {
                    assert!(used <= sample["memory_total_bytes"].as_u64().unwrap());
                }
                if let Some(free) = sample["disk_free_bytes"].as_u64() {
                    assert!(free <= sample["disk_total_bytes"].as_u64().unwrap());
                }
                assert!(sample["temperature_c"].is_null());
            }
            let wall_ms = start_wall.elapsed().as_secs_f64() * 1_000.0;
            let cpu_ms = (process_cpu_ticks() - start_cpu) as f64 / 10_000.0;
            let first_ms = milliseconds[0];
            milliseconds.sort_by(f64::total_cmp);
            let median = (milliseconds[RUNS / 2 - 1] + milliseconds[RUNS / 2]) / 2.0;
            let p95 = milliseconds[(95 * RUNS).div_ceil(100) - 1];
            println!(
                concat!(
                    "n={} first_ms={:.3} min_ms={:.3} median_ms={:.3} p95_ms={:.3}",
                    " max_ms={:.3} wall_ms={:.3} process_cpu_ms={:.3}"
                ),
                RUNS,
                first_ms,
                milliseconds[0],
                median,
                p95,
                milliseconds[RUNS - 1],
                wall_ms,
                cpu_ms,
            );
            for (key, count) in keys.iter().zip(present) {
                println!("{key} disponible={count}/{RUNS}");
            }
        }
    }
}
