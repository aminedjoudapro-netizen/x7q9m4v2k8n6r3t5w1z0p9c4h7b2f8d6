//! Échantillon local d'activité des processeurs logiques et moteurs GPU.

use crate::hardware::{Memory, Network};
use serde::Serialize;
use serde_json::{Value, json};

#[derive(Default, Serialize)]
struct Sample {
    cpu_cores: Option<Vec<Value>>,
    gpu_percent: Option<f64>,
    sample_window_ms: Option<u64>,
    #[serde(flatten)]
    memory: Memory,
    #[serde(flatten)]
    network: Network,
}

/// La fenêtre d'échantillonnage dure au moins une seconde. Appeler hors du fil
/// graphique. Une source indisponible est représentée par `null`.
pub fn sample() -> Value {
    #[cfg(windows)]
    let data = windows::collect();
    #[cfg(not(windows))]
    let data = Sample::default();
    json!(data)
}

#[cfg(windows)]
pub(crate) use windows::GpuWindow;

#[cfg(windows)]
mod windows {
    use super::Sample;
    use crate::hardware::{NetworkWindow, memory};
    use serde_json::{Value, json};
    use std::{
        collections::BTreeMap,
        mem::{align_of, size_of},
        ptr::{null, null_mut},
        thread::sleep,
        time::{Duration, Instant},
    };
    use windows_sys::{
        Win32::{
            Foundation::ERROR_SUCCESS,
            System::Performance::{
                PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W,
                PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA, PdhAddEnglishCounterW,
                PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW, PdhOpenQueryW,
            },
        },
    };

    const WINDOW: Duration = Duration::from_secs(1);
    const MAX_RESULT_BYTES: u32 = 4 * 1024 * 1024;
    const MAX_NAME_UNITS: usize = 256;
    // Pdh.h. Conserver la valeur brute pour distinguer une valeur CPU hors plage.
    const NO_CAP: u32 = 0x0000_8000;
    const FORMAT: u32 = PDH_FMT_DOUBLE | NO_CAP;

    struct Query(PDH_HQUERY);

    impl Drop for Query {
        fn drop(&mut self) {
            // SAFETY: La requête et ses compteurs sont possédés par cet objet.
            unsafe { PdhCloseQuery(self.0) };
        }
    }

    impl Query {
        fn open() -> Option<Self> {
            let mut handle = null_mut();
            // SAFETY: Source nulle pour utiliser exclusivement les compteurs locaux.
            let result = unsafe { PdhOpenQueryW(null(), 0, &mut handle) };
            if result != ERROR_SUCCESS || handle.is_null() {
                return None;
            }
            Some(Self(handle))
        }

        fn add(&self, path: &str) -> Option<PDH_HCOUNTER> {
            let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
            let mut handle = null_mut();
            // SAFETY: Chemins fixes en UTF-16 terminés par NUL et requête détenue par self.
            let result = unsafe { PdhAddEnglishCounterW(self.0, wide.as_ptr(), 0, &mut handle) };
            (result == ERROR_SUCCESS && !handle.is_null()).then_some(handle)
        }

        fn collect(&self) -> bool {
            // SAFETY: La requête est ouverte jusqu'à Drop.
            unsafe { PdhCollectQueryData(self.0) == ERROR_SUCCESS }
        }

        fn readings(&self, counter: PDH_HCOUNTER) -> Option<Vec<(String, f64)>> {
            type Item = PDH_FMT_COUNTERVALUE_ITEM_W;
            const { assert!(align_of::<u64>() >= align_of::<Item>()) };
            // Une instance GPU peut apparaître entre le dimensionnement et la lecture.
            for _ in 0..3 {
                let mut bytes = 0;
                let mut count = 0;
                // SAFETY: Ce compteur appartient à self. Sorties initialisées et valides.
                let status = unsafe {
                    PdhGetFormattedCounterArrayW(counter, FORMAT, &mut bytes, &mut count, null_mut())
                };
                if status != PDH_MORE_DATA || bytes == 0 || bytes > MAX_RESULT_BYTES {
                    return None;
                }

                let mut buffer = vec![0u64; (bytes as usize).div_ceil(size_of::<u64>())];
                let capacity = bytes as usize;
                // SAFETY: Le tampon correctement aligné couvre les bytes annoncés.
                let status = unsafe {
                    PdhGetFormattedCounterArrayW(
                        counter, FORMAT, &mut bytes, &mut count, buffer.as_mut_ptr().cast(),
                    )
                };
                if status == PDH_MORE_DATA {
                    continue;
                }
                let length = bytes as usize;
                let count = count as usize;
                if status != ERROR_SUCCESS || length > capacity || count > length / size_of::<Item>() {
                    return None;
                }

                // SAFETY: PDH a écrit les structures au début du tampon aligné. Leur
                // nombre a été validé par rapport à la place disponible.
                let items = unsafe { std::slice::from_raw_parts(buffer.as_ptr().cast::<Item>(), count) };
                return Some(items.iter().filter_map(|item| {
                        if !matches!(item.FmtValue.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA) {
                            return None;
                        }
                        // SAFETY: Le mode PDH_FMT_DOUBLE a sélectionné ce membre de l'union.
                        let number = unsafe { item.FmtValue.Anonymous.doubleValue };
                        if !number.is_finite() || number < 0.0 {
                            return None;
                        }
                        Some((read_name(&buffer, length, count, item.szName)?, number))
                    }).collect());
            }
            None
        }
    }

    fn read_name(
        buffer: &[u64],
        bytes: usize,
        count: usize,
        name: *const u16,
    ) -> Option<String> {
        let base = buffer.as_ptr().cast::<u8>();
        let offset = name.addr().checked_sub(base.addr())?;
        if !name.is_aligned() || offset < count * size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>() {
            return None;
        }
        let remaining = bytes.checked_sub(offset)? / size_of::<u16>();
        // SAFETY: Le bornage ci-dessus prouve que la chaîne est dans le tampon de PDH,
        // après les structures. Repartir du pointeur d'allocation pour conserver sa provenance.
        let data = unsafe {
            std::slice::from_raw_parts(base.add(offset).cast::<u16>(), remaining.min(MAX_NAME_UNITS))
        };
        let end = data.iter().position(|&unit| unit == 0)?;
        String::from_utf16(&data[..end]).ok()
    }

    fn cpu(readings: Vec<(String, f64)>) -> Option<Vec<Value>> {
        let cores: BTreeMap<_, _> = readings.into_iter().filter_map(|(name, percent)| {
            let (group, index) = name.split_once(',')?;
            let key = (group.parse::<u16>().ok()?, index.parse::<u16>().ok()?);
            (percent <= 100.0).then_some((key, percent))
        }).collect();
        if cores.is_empty() {
            return None;
        }
        Some(cores.into_iter().map(|((group, index), percent)| {
            json!({"group": group, "index": index, "percent": percent})
        }).collect())
    }

    fn engine_id(name: &str) -> Option<(u32, u32, u32, u32)> {
        let mut parts = name.split('_');
        let ["pid", process, "luid", high, low, "phys", adapter, "eng", index, "engtype"] =
            std::array::from_fn(|_| parts.next().unwrap_or_default())
        else {
            return None;
        };
        process.parse::<u32>().ok()?;
        if parts.next()?.is_empty() {
            return None;
        }
        Some((
            u32::from_str_radix(high.strip_prefix("0x")?, 16).ok()?,
            u32::from_str_radix(low.strip_prefix("0x")?, 16).ok()?,
            adapter.parse().ok()?,
            index.parse().ok()?,
        ))
    }

    fn gpu(readings: Vec<(String, f64)>) -> Option<f64> {
        let mut engines = BTreeMap::new();
        for (name, percent) in readings {
            if let Some(key) = engine_id(&name) {
                let total = engines.entry(key).or_insert(0.0f64);
                *total = (*total + percent).min(100.0);
            }
        }
        // Task Manager utilise aussi le moteur le plus occupé. Le total par moteur
        // additionne les instances des processus exposées par le fournisseur WDDM.
        engines.into_values().max_by(f64::total_cmp)
    }

    pub(crate) struct GpuWindow {
        query: Query,
        counter: PDH_HCOUNTER,
    }

    impl GpuWindow {
        pub(crate) fn start() -> Option<Self> {
            let query = Query::open()?;
            let counter = query.add(r"\GPU Engine(*)\Utilization Percentage")?;
            query.collect().then_some(Self { query, counter })
        }

        pub(crate) fn finish(self) -> Option<f64> {
            if !self.query.collect() {
                return None;
            }
            gpu(self.query.readings(self.counter)?)
        }
    }

    pub(super) fn collect() -> Sample {
        let query = Query::open();
        let cpu_counter = query.as_ref().and_then(|query| query.add(r"\Processor Information(*)\% Processor Time"));
        let gpu_counter = query.as_ref().and_then(|query| query.add(r"\GPU Engine(*)\Utilization Percentage"));
        let query = query.filter(|query| (cpu_counter.is_some() || gpu_counter.is_some()) && query.collect());
        let network = NetworkWindow::start();
        let start = Instant::now();
        let memory = memory();
        let timed = query.is_some() || network.is_some();
        if timed {
            sleep(WINDOW.saturating_sub(start.elapsed()));
        }
        let network = NetworkWindow::finish(network);
        let query = query.filter(Query::collect);
        let sample_window_ms = timed.then(|| start.elapsed().as_millis() as u64);
        let cpu = query.as_ref().zip(cpu_counter).and_then(|(query, counter)| query.readings(counter)).and_then(cpu);
        let gpu = query.as_ref().zip(gpu_counter).and_then(|(query, counter)| query.readings(counter)).and_then(gpu);
        Sample {
            cpu_cores: cpu,
            gpu_percent: gpu,
            sample_window_ms,
            memory,
            network,
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn cpu_filters_totals_and_orders_group_and_index() {
            let result = cpu(vec![
                ("1,1".into(), 40.0), ("_Total".into(), 90.0), ("0,_Total".into(), 50.0),
                ("0,12".into(), 0.0), ("0,3".into(), 12.5), ("1,3".into(), 150.0),
            ]).unwrap();
            assert_eq!(result, vec![
                json!({"group":0,"index":3,"percent":12.5}),
                json!({"group":0,"index":12,"percent":0.0}),
                json!({"group":1,"index":1,"percent":40.0}),
            ]);
            assert!(cpu(vec![("_Total".into(), 90.0)]).is_none());
        }

        #[test]
        fn gpu_adds_processes_on_same_engine_and_keeps_busiest() {
            let input = |pid, adapter, engine, usage| (
                format!("pid_{pid}_luid_0x0_0x1_phys_{adapter}_eng_{engine}_engtype_3D"), usage,
            );
            assert_eq!(gpu(vec![input(1, 0, 0, 20.0), input(2, 0, 0, 30.0),
                input(1, 1, 0, 44.0), input(1, 0, 1, 49.0)]), Some(50.0));
            assert_eq!(gpu(vec![input(1, 0, 0, 0.0)]), Some(0.0));
            assert_eq!(gpu(vec![("invalid".into(), 42.0)]), None);
        }

        #[test]
        #[ignore = "échantillonne les compteurs Windows locaux pendant environ 10 secondes"]
        fn windows_performance_sample_benchmark() {
            let mut durations = [0.0f64; 10];
            let (mut cpu_count, mut gpu_count, mut memory_count, mut network_count) = (0, 0, 0, 0);
            for duration in &mut durations {
                let start = Instant::now();
                let report = super::super::sample();
                *duration = start.elapsed().as_secs_f64() * 1_000.0;
                if let Some(cores) = report["cpu_cores"].as_array() {
                    assert!(!cores.is_empty());
                    assert!(cores.iter().all(|c| (0.0..=100.0).contains(&c["percent"].as_f64().unwrap())));
                    cpu_count += 1;
                }
                if let Some(gpu) = report["gpu_percent"].as_f64() {
                    assert!((0.0..=100.0).contains(&gpu));
                    gpu_count += 1;
                }
                if let Some(window) = report["sample_window_ms"].as_u64() {
                    assert!(window >= 1_000);
                }
                if let Some(available) = report["memory_available_bytes"].as_u64() {
                    assert!(available <= report["memory_total_bytes"].as_u64().unwrap());
                    memory_count += 1;
                }
                if let Some(adapters) = report["network_interfaces"].as_array() {
                    for adapter in adapters {
                        if let Some(receive) = adapter["receive_bytes_per_sec"].as_f64() {
                            assert!(receive >= 0.0);
                        }
                    }
                    network_count += 1;
                }
            }
            durations.sort_by(f64::total_cmp);
            println!("samples=10 cpu={cpu_count} gpu={gpu_count} memory={memory_count} network={network_count} p50_ms={:.3} p95_ms={:.3}",
                durations[4], durations[9]);
        }
    }
}
