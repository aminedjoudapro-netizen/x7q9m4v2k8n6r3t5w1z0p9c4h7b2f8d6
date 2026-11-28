//! Collecte locale en lecture seule des mesures matérielles Windows.

use serde_json::{Value, json};

#[derive(Default)]
struct Snapshot {
    cpu_name: Option<String>,
    cpu_percent: Option<f64>,
    cpu_clock_mhz: Option<u32>,
    logical_processors: Option<u32>,
    memory_total_bytes: Option<u64>,
    memory_used_bytes: Option<u64>,
    disk_total_bytes: Option<u64>,
    disk_free_bytes: Option<u64>,
    disk_volume: Option<String>,
    disk_models: Option<Vec<String>>,
    disk_read_bytes_per_sec: Option<f64>,
    disk_write_bytes_per_sec: Option<f64>,
    gpu_name: Option<String>,
    gpu_percent: Option<f64>,
    battery_present: Option<bool>,
    battery_percent: Option<u8>,
}

/// Prend un instantané local. À appeler hors du fil d'interface car les
/// compteurs d'activité nécessitent deux lectures espacées.
pub fn snapshot() -> Value {
    #[cfg(windows)]
    let data = windows::collect();
    #[cfg(not(windows))]
    let data = Snapshot::default();

    json!({
        "cpu_name": data.cpu_name,
        "cpu_percent": data.cpu_percent,
        "cpu_clock_mhz": data.cpu_clock_mhz,
        "logical_processors": data.logical_processors,
        "memory_total_bytes": data.memory_total_bytes,
        "memory_used_bytes": data.memory_used_bytes,
        "disk_total_bytes": data.disk_total_bytes,
        "disk_free_bytes": data.disk_free_bytes,
        "disk_volume": data.disk_volume,
        "disk_models": data.disk_models,
        "disk_read_bytes_per_sec": data.disk_read_bytes_per_sec,
        "disk_write_bytes_per_sec": data.disk_write_bytes_per_sec,
        "gpu_name": data.gpu_name,
        "gpu_percent": data.gpu_percent,
        "temperature_c": null,
        "battery_present": data.battery_present,
        "battery_percent": data.battery_percent,
    })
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
                    GetSystemWindowsDirectoryW, GlobalMemoryStatusEx, MEMORYSTATUSEX,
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
        let start = Instant::now();

        (data.memory_total_bytes, data.memory_used_bytes) = physical_memory();
        data.disk_models = disk_models();
        data.gpu_name = primary_display_adapter();
        (data.battery_present, data.battery_percent) = battery();

        if query.is_some() || cpu_start.is_some() || gpu.is_some() {
            let window = if query.is_some() || gpu.is_some() {
                PDH_SAMPLE_WINDOW
            } else {
                NATIVE_SAMPLE_WINDOW
            };
            let remaining = window.saturating_sub(start.elapsed());
            if !remaining.is_zero() {
                sleep(remaining);
            }
        }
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

    fn physical_memory() -> (Option<u64>, Option<u64>) {
        let mut memory = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: La structure inscriptible annonce sa taille à Windows.
        if unsafe { GlobalMemoryStatusEx(&mut memory) } == 0 {
            return (None, None);
        }
        (
            Some(memory.ullTotalPhys),
            memory.ullTotalPhys.checked_sub(memory.ullAvailPhys),
        )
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
