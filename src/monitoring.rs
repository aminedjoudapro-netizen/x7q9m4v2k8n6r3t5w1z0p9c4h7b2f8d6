//! Agent de surveillance Windows à la demande, indépendant du cycle de la fenêtre.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard},
    thread::{self, JoinHandle},
    time::Duration,
};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_SHARE_READ, FILE_SHARE_WRITE,
};

pub const FEATURE: &str = "monitoring.background";
const UNAVAILABLE: &str = "monitoring_unavailable";
const MAX_PREFERENCES_BYTES: usize = 2_048;
const MAX_SAMPLE_BYTES: usize = 128 * 1024;

type Result<T> = std::result::Result<T, String>;
type Authorize = Box<dyn Fn() -> Result<()> + Send + Sync>;
type Sample = Box<dyn Fn() -> Value + Send + Sync>;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    Fr,
    En,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Preferences {
    pub close_to_tray: bool,
    pub auto_start: bool,
    pub interval_seconds: u64,
    pub language: Language,
}

impl Default for Preferences {
    fn default() -> Self {
        Self { close_to_tray: false, auto_start: false, interval_seconds: 30, language: Language::Fr }
    }
}

impl Preferences {
    pub fn validate(self) -> Result<Self> {
        if matches!(self.interval_seconds, 30 | 60 | 120) {
            Ok(self)
        } else {
            Err("monitoring_invalid_request".into())
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mode {
    Disabled,
    Running,
    Paused,
    Restricted,
    Unavailable,
}

impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Restricted => "restricted",
            Self::Unavailable => "unavailable",
        }
    }
}

struct State {
    preferences: Preferences,
    mode: Mode,
    generation: u64,
    samples: u64,
    last: Option<Value>,
    exiting: bool,
}

impl State {
    fn change(&mut self, mode: Mode) {
        self.mode = mode;
        self.generation = self.generation.wrapping_add(1);
    }

    fn view(&self) -> Value {
        json!({
            "state": self.mode.label(), "closeToTray": self.preferences.close_to_tray,
            "autoStart": self.preferences.auto_start, "intervalSeconds": self.preferences.interval_seconds,
            "language": self.preferences.language, "samplesCollected": self.samples, "lastSample": self.last,
        })
    }
}

struct Agent {
    dir: PathBuf,
    state: Mutex<State>,
    change: Condvar,
    authorize: Authorize,
    sample: Sample,
    #[cfg(test)]
    period_override: Option<Duration>,
}

impl Agent {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|failure| failure.into_inner())
    }

    fn period(&self, preferences: Preferences) -> Duration {
        #[cfg(test)]
        if let Some(period) = self.period_override { return period; }
        Duration::from_secs(preferences.interval_seconds)
    }

    fn run(&self) {
        loop {
            let current = self.change.wait_while(self.state(), |state| {
                !state.exiting && !matches!(state.mode, Mode::Running | Mode::Disabled)
            })
                .unwrap_or_else(|failure| failure.into_inner());
            if current.exiting || current.mode == Mode::Disabled { return; }
            let generation = current.generation;
            drop(current);

            let reading = (self.authorize)().and_then(|()| {
                let reading = (self.sample)();
                (self.authorize)()?;
                Ok(reading)
            });
            let mut state = self.state();
            if state.generation != generation || state.exiting { continue; }
            match reading {
                Ok(reading) => {
                    if let Ok(timestamp) = OffsetDateTime::now_utc().format(&Rfc3339) {
                        let value = json!({
                            "timestamp": timestamp,
                            "cpu_cores": reading["cpu_cores"], "gpu_percent": reading["gpu_percent"],
                            "sample_window_ms": reading["sample_window_ms"],
                        });
                        // Le remplacement ne touche pas au relevé précédent si l'écriture échoue.
                        if write_json(&self.dir, "latest.json", &value, MAX_SAMPLE_BYTES).is_err() {
                            state.change(Mode::Unavailable);
                            continue;
                        }
                        state.last = Some(value);
                        state.samples += 1;
                    }
                }
                Err(error) if error == "edition_required" => {
                    state.change(Mode::Restricted);
                    continue;
                }
                Err(error) if error == "license-store-busy" => {
                    // Une commande Compte tient brièvement le même verrou. Réessayer
                    // sans collecter, à la prochaine échéance.
                }
                Err(_) => {
                    state.change(Mode::Unavailable);
                    continue;
                }
            }
            let period = self.period(state.preferences);
            let _ = self.change.wait_timeout_while(state, period, |state| state.generation == generation && !state.exiting);
        }
    }
}

pub struct Monitor {
    agent: Arc<Agent>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Monitor {
    pub fn open(dir: PathBuf, authorize: impl Fn() -> Result<()> + Send + Sync + 'static) -> Result<Self> {
        Self::open_with(dir, Box::new(authorize), Box::new(crate::performance_sample::sample))
    }

    fn open_with(dir: PathBuf, authorize: Authorize, sample: Sample) -> Result<Self> {
        let preferences: Preferences = read_json(&dir, "preferences.json", MAX_PREFERENCES_BYTES)?.unwrap_or_default();
        let preferences = preferences.validate()?;
        let last = read_json(&dir, "latest.json", MAX_SAMPLE_BYTES)?;
        let state = State { preferences, mode: Mode::Disabled, generation: 0, samples: 0, last, exiting: false };
        Ok(Self {
            agent: Arc::new(Agent {
                dir, state: Mutex::new(state), change: Condvar::new(), authorize, sample,
                #[cfg(test)]
                period_override: None,
            }),
            worker: Mutex::new(None),
        })
    }

    pub fn snapshot(&self) -> Value { self.agent.state().view() }
    pub fn public_snapshot(&self) -> Value {
        let mut result = self.snapshot();
        let permitted = (self.agent.authorize)().is_ok();
        result["canStart"] = Value::Bool(permitted);
        if !permitted {
            result["lastSample"] = Value::Null;
            result["samplesCollected"] = Value::from(0);
            if result["state"] == "running" {
                result["state"] = Value::from("restricted");
            }
        }
        result
    }
    pub fn mode(&self) -> Mode { self.agent.state().mode }
    pub fn preferences(&self) -> Preferences { self.agent.state().preferences }
    pub fn authorize(&self) -> Result<()> { (self.agent.authorize)() }

    pub fn update(&self, next: Preferences) -> Result<()> {
        let next = next.validate()?;
        let mut state = self.agent.state();
        if next != state.preferences {
            write_json(&self.agent.dir, "preferences.json", &next, MAX_PREFERENCES_BYTES)?;
            let interval_changed = next.interval_seconds != state.preferences.interval_seconds;
            state.preferences = next;
            if interval_changed {
                let mode = state.mode;
                state.change(mode);
                self.agent.change.notify_all();
            }
        }
        Ok(())
    }

    pub fn start(&self) -> Result<()> {
        self.authorize()?;
        let mut worker = self.worker.lock().map_err(|_| UNAVAILABLE)?;
        let mut state = self.agent.state();
        if state.exiting { return Err(UNAVAILABLE.into()); }
        if state.mode == Mode::Running { return Ok(()); }
        if worker.is_none() {
            let process_lock = open_agent_lock(&self.agent.dir)?;
            let agent = self.agent.clone();
            *worker = Some(thread::Builder::new().name("systemworks-monitoring".into())
                .spawn(move || { let _process_lock = process_lock; agent.run(); })
                .map_err(|_| UNAVAILABLE)?);
        }
        state.change(Mode::Running);
        self.agent.change.notify_all();
        Ok(())
    }

    pub fn pause(&self) {
        let mut state = self.agent.state();
        if state.mode == Mode::Running {
            state.change(Mode::Paused);
            self.agent.change.notify_all();
        }
    }

    pub fn stop(&self) {
        let Ok(mut worker) = self.worker.lock() else { return; };
        self.agent.state().change(Mode::Disabled);
        self.agent.change.notify_all();
        if let Some(thread) = worker.take() { let _ = thread.join(); }
    }

    pub fn shutdown(&self) {
        {
            let mut state = self.agent.state();
            state.exiting = true;
        }
        self.stop();
    }
}

impl Drop for Monitor {
    fn drop(&mut self) { self.shutdown(); }
}

fn checked(file: File, directory: bool) -> io::Result<File> {
    let metadata = file.metadata()?;
    if metadata.is_dir() != directory || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(io::Error::other(UNAVAILABLE));
    }
    Ok(file)
}

fn open_directory(path: &Path) -> io::Result<File> {
    fs::create_dir_all(path)?;
    OpenOptions::new().read(true).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path).and_then(|file| checked(file, true))
}

fn anchor(dir: &Path) -> Result<[File; 2]> {
    let parent = open_directory(dir.parent().ok_or(UNAVAILABLE)?).map_err(|_| UNAVAILABLE)?;
    let dir = open_directory(dir).map_err(|_| UNAVAILABLE)?;
    Ok([parent, dir])
}

fn open_agent_lock(dir: &Path) -> Result<File> {
    let _anchors = anchor(dir)?;
    let lock = OpenOptions::new().read(true).write(true).create(true).truncate(false)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(dir.join("worker.lock")).and_then(|file| checked(file, false)).map_err(|_| UNAVAILABLE)?;
    lock.try_lock().map_err(|_| "monitoring_busy")?;
    Ok(lock)
}

fn read_json<T: serde::de::DeserializeOwned>(dir: &Path, name: &str, limit: usize) -> Result<Option<T>> {
    let _anchors = anchor(dir)?;
    let file = match OpenOptions::new().read(true).custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(dir.join(name)).and_then(|file| checked(file, false)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(UNAVAILABLE.into()),
    };
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64).read_to_end(&mut bytes).map_err(|_| UNAVAILABLE)?;
    if bytes.len() > limit { return Err(UNAVAILABLE.into()); }
    serde_json::from_slice(&bytes).map(Some).map_err(|_| UNAVAILABLE.into())
}

fn write_json<T: Serialize>(dir: &Path, name: &str, value: &T, limit: usize) -> Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| UNAVAILABLE)?;
    if bytes.len() > limit { return Err(UNAVAILABLE.into()); }
    let _anchors = anchor(dir)?;
    let nonce = ring::rand::generate::<[u8; 16]>(&ring::rand::SystemRandom::new()).map_err(|_| UNAVAILABLE)?.expose();
    let pending = dir.join(format!("{name}.{:032x}.pending", u128::from_le_bytes(nonce)));
    let mut file = File::create_new(&pending).map_err(|_| UNAVAILABLE)?;
    let written = file.write_all(&bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = written.and_then(|()| fs::rename(&pending, dir.join(name)));
    if result.is_err() { let _ = fs::remove_file(&pending); }
    result.map_err(|_| UNAVAILABLE.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::atomic::{AtomicBool, AtomicUsize, Ordering}, time::Instant};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            let random = ring::rand::generate::<[u8; 16]>(&ring::rand::SystemRandom::new()).unwrap().expose();
            let path = std::env::temp_dir().join(format!("sw-monitor-{:032x}", u128::from_le_bytes(random)));
            fs::create_dir(&path).unwrap();
            Self(path)
        }

        fn open(&self, gate: Arc<AtomicBool>, samples: Arc<AtomicUsize>) -> Monitor {
            let mut monitor = Monitor::open_with(self.0.join("monitoring"), Box::new(move || {
                gate.load(Ordering::Acquire).then_some(()).ok_or_else(|| "edition_required".into())
            }), Box::new(move || {
                samples.fetch_add(1, Ordering::AcqRel);
                json!({"gpu_percent": 5.25, "cpu_cores": null, "sample_window_ms": 1000})
            })).unwrap();
            Arc::get_mut(&mut monitor.agent).unwrap().period_override = Some(Duration::from_millis(50));
            monitor
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    fn until(condition: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(2);
        while !condition() {
            assert!(Instant::now() < deadline, "monitoring test exceeded its deadline");
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn disabled_pause_resume_stop_and_shutdown_control_real_thread() {
        let fixture = Fixture::new();
        let gate = Arc::new(AtomicBool::new(true));
        let samples = Arc::new(AtomicUsize::new(0));
        let monitor = fixture.open(gate, samples.clone());
        assert_eq!(monitor.mode(), Mode::Disabled);
        assert!(monitor.worker.lock().unwrap().is_none());
        monitor.start().unwrap();
        until(|| monitor.snapshot()["samplesCollected"].as_u64().unwrap() >= 1);
        monitor.pause();
        assert_eq!(monitor.mode(), Mode::Paused);
        let paused = monitor.snapshot()["samplesCollected"].clone();
        thread::sleep(Duration::from_millis(100));
        assert_eq!(monitor.snapshot()["samplesCollected"], paused);
        monitor.start().unwrap();
        until(|| monitor.snapshot()["samplesCollected"].as_u64().unwrap() > paused.as_u64().unwrap());
        monitor.stop();
        assert_eq!(monitor.mode(), Mode::Disabled);
        monitor.shutdown();
        assert!(monitor.worker.lock().unwrap().is_none());
        assert!(monitor.start().is_err());
        let stopped = samples.load(Ordering::Acquire);
        thread::sleep(Duration::from_millis(100));
        assert_eq!(samples.load(Ordering::Acquire), stopped);
    }

    #[test]
    fn native_gate_is_rechecked_and_history_is_hidden_after_revocation() {
        let fixture = Fixture::new();
        let gate = Arc::new(AtomicBool::new(false));
        let samples = Arc::new(AtomicUsize::new(0));
        let monitor = fixture.open(gate.clone(), samples.clone());
        assert_eq!(monitor.start(), Err("edition_required".into()));
        assert_eq!(samples.load(Ordering::Acquire), 0);
        gate.store(true, Ordering::Release);
        monitor.start().unwrap();
        until(|| monitor.snapshot()["lastSample"]["gpu_percent"] == 5.25);
        gate.store(false, Ordering::Release);
        until(|| monitor.mode() == Mode::Restricted);
        assert_eq!(monitor.public_snapshot()["lastSample"], Value::Null);
        let revoked = samples.load(Ordering::Acquire);
        thread::sleep(Duration::from_millis(100));
        assert_eq!(samples.load(Ordering::Acquire), revoked);
        assert_eq!(monitor.start(), Err("edition_required".into()));
    }

    #[test]
    fn preferences_and_last_sample_survive_open_with_one_worker_per_profile() {
        let fixture = Fixture::new();
        let gate = Arc::new(AtomicBool::new(true));
        let samples = Arc::new(AtomicUsize::new(0));
        let monitor = fixture.open(gate.clone(), samples.clone());
        assert!(!monitor.preferences().auto_start);
        let preferences = Preferences { close_to_tray: true, auto_start: true, interval_seconds: 120, language: Language::En };
        monitor.update(preferences).unwrap();
        monitor.start().unwrap();
        until(|| monitor.snapshot()["samplesCollected"].as_u64().unwrap() >= 1);
        let other = fixture.open(gate.clone(), samples.clone());
        assert_eq!(other.start(), Err("monitoring_busy".into()));
        assert_eq!(other.preferences(), preferences);
        assert_eq!(other.snapshot()["lastSample"]["gpu_percent"], 5.25);
        monitor.shutdown();
        other.start().unwrap();
        other.update(Preferences { auto_start: false, ..preferences }).unwrap();
        other.shutdown();
        assert!(!fixture.open(gate, samples).preferences().auto_start);
    }
}
