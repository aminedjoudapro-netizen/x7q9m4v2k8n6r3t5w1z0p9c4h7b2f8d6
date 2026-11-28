//! Vérification hors ligne de licences liées à l'identifiant local de l'appareil.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{
    rand::{SecureRandom, SystemRandom},
    signature::{ED25519, UnparsedPublicKey},
};
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::Path,
};
use time::{OffsetDateTime, UtcOffset, format_description::well_known::Rfc3339};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_SHARE_READ, FILE_SHARE_WRITE,
};

const PREFIX: &str = "SWL1";
const DEVICE: &str = "device-id";
const LABEL: &str = "device-name";
const LICENCE: &str = "current.lic";
const TOKEN_LIMIT: usize = 2048;
const DEVICE_BYTES: usize = 16;
const KEY_LEN: usize = 32;
const SIGNATURE_LEN: usize = 64;
const LABEL_LIMIT: usize = 64;
const STORE: &str = "license-store-unavailable";
const INVALID: &str = "license-invalid";
const NAME_INVALID: &str = "license-name-invalid";
const EXPIRED: &str = "license-expired";
const OTHER_DEVICE: &str = "license-device-mismatch";
const EDITIONS: [&str; 7] = [
    "Plus",
    "Standard",
    "Advanced",
    "Professional",
    "Business Standard",
    "Business Premium",
    "Enterprise",
];
// Le secret correspondant à cette clé de secours a uniquement existé en mémoire.
const UNPROVISIONED_PUBLIC_KEY: &str = "3UUgoCQPVOvVhyPev5CQHTzx2W5Bfx-btQb5wjja3gY";
const PUBLIC_KEY: &str = match option_env!("SYSTEMWORKS_LICENSE_PUBLIC_KEY_B64") {
    Some(value) => value,
    None => UNPROVISIONED_PUBLIC_KEY,
};

type Result<T> = std::result::Result<T, String>;

struct Claims {
    plan: &'static str,
    expires: OffsetDateTime,
}

fn expiry(text: &str) -> Result<OffsetDateTime> {
    let date = OffsetDateTime::parse(text, &Rfc3339).map_err(|_| INVALID)?;
    if date.offset() != UtcOffset::UTC || !(text.ends_with('Z') || text.ends_with("+00:00")) {
        return Err(INVALID.into());
    }
    Ok(date)
}

fn canonical_expiry(date: OffsetDateTime) -> Result<String> {
    date.format(&Rfc3339).map_err(|_| INVALID.into())
}

fn valid_device(device_id: &str) -> bool {
    let mut bytes = [0u8; DEVICE_BYTES];
    device_id.len() == 22 && URL_SAFE_NO_PAD.decode_slice(device_id, &mut bytes) == Ok(DEVICE_BYTES)
}

/// Prépare exactement les octets que l'outil propriétaire doit signer.
#[doc(hidden)]
pub fn signing_message(device_id: &str, plan: &str, expires: &str) -> Result<String> {
    if !valid_device(device_id) || !EDITIONS.contains(&plan) {
        return Err(INVALID.into());
    }
    let expires = expiry(expires)?;
    if expires <= OffsetDateTime::now_utc() {
        return Err(EXPIRED.into());
    }
    let payload = json!({
        "deviceId": device_id,
        "plan": plan,
        "expires": canonical_expiry(expires)?,
    });
    let bytes = serde_json::to_vec(&payload).map_err(|_| INVALID)?;
    Ok(format!("{PREFIX}.{}", URL_SAFE_NO_PAD.encode(bytes)))
}

fn trusted_key() -> Result<[u8; KEY_LEN]> {
    let mut bytes = [0u8; KEY_LEN];
    if PUBLIC_KEY.len() == 43 && URL_SAFE_NO_PAD.decode_slice(PUBLIC_KEY, &mut bytes) == Ok(KEY_LEN) {
        return Ok(bytes);
    }
    Err("license-trust-unavailable".into())
}

fn normalized_token(text: &str) -> Result<&str> {
    if text.len() > TOKEN_LIMIT {
        return Err(INVALID.into());
    }
    Ok(text.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}'))
}

fn verify_token(
    token: &str,
    trusted: &[u8],
    device_id: &str,
    now: OffsetDateTime,
) -> Result<Claims> {
    let token = normalized_token(token)?;
    let (message, proof) = token.rsplit_once('.').ok_or(INVALID)?;
    let payload = message.strip_prefix("SWL1.").ok_or(INVALID)?;
    let mut signature = [0u8; SIGNATURE_LEN];
    if proof.len() != 86
        || URL_SAFE_NO_PAD.decode_slice(proof, &mut signature) != Ok(SIGNATURE_LEN)
    {
        return Err(INVALID.into());
    }
    UnparsedPublicKey::new(&ED25519, trusted)
        .verify(message.as_bytes(), &signature)
        .map_err(|_| INVALID)?;

    let bytes = URL_SAFE_NO_PAD.decode(payload).map_err(|_| INVALID)?;
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    if value.as_object().is_none_or(|obj| obj.len() != 3) {
        return Err(INVALID.into());
    }
    let id = value["deviceId"]
        .as_str()
        .filter(|id| valid_device(id))
        .ok_or(INVALID)?;
    let name = value["plan"].as_str().ok_or(INVALID)?;
    let plan = EDITIONS
        .into_iter()
        .find(|edition| *edition == name)
        .ok_or(INVALID)?;
    let expires = expiry(value["expires"].as_str().ok_or(INVALID)?)?;
    if id != device_id {
        return Err(OTHER_DEVICE.into());
    }
    if expires <= now {
        return Err(EXPIRED.into());
    }
    Ok(Claims { plan, expires })
}

fn checked(file: File, directory: bool) -> io::Result<File> {
    let meta = file.metadata()?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || meta.is_dir() != directory {
        return Err(io::Error::other(STORE));
    }
    Ok(file)
}

fn open_directory(path: &Path) -> Result<File> {
    fs::create_dir_all(path).map_err(|_| STORE)?;
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .and_then(|file| checked(file, true))
        .map_err(|_| STORE.into())
}

struct Store<'a> {
    dir: &'a Path,
    _directories: [File; 2],
    _lock: File,
}

impl<'a> Store<'a> {
    fn open(dir: &'a Path) -> Result<Self> {
        let parent = open_directory(dir.parent().ok_or(STORE)?)?;
        let anchor = open_directory(dir)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(dir.join("license.lock"))
            .and_then(|file| checked(file, false))
            .map_err(|_| STORE)?;
        lock.try_lock().map_err(|_| "license-store-busy")?;
        Ok(Self {
            dir,
            _directories: [anchor, parent],
            _lock: lock,
        })
    }

    fn read(&self, name: &str, limit: usize) -> Result<Option<Vec<u8>>> {
        let file = match OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(self.dir.join(name))
            .and_then(|file| checked(file, false))
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(_) => return Err(STORE.into()),
        };
        let mut bytes = Vec::new();
        file.take((limit + 1) as u64)
            .read_to_end(&mut bytes)
            .map_err(|_| STORE)?;
        Ok(Some(bytes))
    }

    fn replace(&self, name: &str, bytes: &[u8]) -> Result<()> {
        let pending = self.dir.join("license.pending");
        discard(&pending)?;
        let mut file = File::create_new(&pending).map_err(|_| STORE)?;
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|_| STORE)?;
        drop(file);
        fs::rename(&pending, self.dir.join(name)).map_err(|_| STORE.into())
    }

    fn device(&self) -> Result<String> {
        if let Some(bytes) = self.read(DEVICE, 22)? {
            let device = std::str::from_utf8(&bytes).map_err(|_| STORE)?;
            return if valid_device(device) {
                Ok(device.to_owned())
            } else {
                Err(STORE.into())
            };
        }
        let mut bytes = [0u8; DEVICE_BYTES];
        SystemRandom::new().fill(&mut bytes).map_err(|_| STORE)?;
        let device = URL_SAFE_NO_PAD.encode(bytes);
        self.replace(DEVICE, device.as_bytes())?;
        Ok(device)
    }

    fn name(&self) -> Result<String> {
        let bytes = self.read(LABEL, LABEL_LIMIT * 4)?.unwrap_or_default();
        Ok(std::str::from_utf8(&bytes)
            .ok()
            .and_then(|name| valid_name(name).ok())
            .unwrap_or("SystemWorks")
            .to_owned())
    }

    fn current(&self, trusted: &[u8], device: &str, now: OffsetDateTime) -> Result<Option<Claims>> {
        let Some(bytes) = self.read(LICENCE, TOKEN_LIMIT)? else {
            return Ok(None);
        };
        Ok(std::str::from_utf8(&bytes)
            .ok()
            .and_then(|text| verify_token(text, trusted, device, now).ok()))
    }
}

fn discard(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(STORE.into()),
    }
}

fn valid_name(name: &str) -> Result<&str> {
    if name.len() > LABEL_LIMIT * 4 || name.chars().any(char::is_control) {
        return Err(NAME_INVALID.into());
    }
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LABEL_LIMIT {
        return Err(NAME_INVALID.into());
    }
    Ok(name)
}

fn state(device: &str, name: &str, claims: Option<Claims>) -> Result<Value> {
    let (plan, expires) = match claims {
        Some(claims) => (claims.plan, Some(canonical_expiry(claims.expires)?)),
        None => ("Free", None),
    };
    Ok(json!({
        "plan": plan,
        "deviceId": device,
        "expires": expires,
        "devices": [{"id": device, "name": name, "current": true}],
    }))
}

// Display-only history. Entitlements always come from the signed license.
fn history(store: &Store<'_>) -> Vec<Value> {
    let bytes = store.read("activation-history.json", 16_384).ok().flatten();
    let entries: Vec<Value> = bytes.and_then(|v| serde_json::from_slice(&v).ok()).unwrap_or_default();
    entries.into_iter().take(32).filter_map(|entry| {
        let plan = entry["plan"].as_str()?;
        let end = entry["expires"].as_str()?;
        (EDITIONS.contains(&plan) && expiry(end).is_ok()).then(|| json!({"plan": plan, "expires": end}))
    }).collect()
}

fn with_history(store: &Store<'_>, mut response: Value) -> Value {
    response["licenseHistory"] = json!(history(store));
    response
}

/// Initialise si nécessaire l'identité locale et revalide la preuve de licence.
pub fn status(dir: &Path) -> Result<Value> {
    let store = Store::open(dir)?;
    let device = store.device()?;
    let name = store.name()?;
    let trusted = trusted_key()?;
    let now = OffsetDateTime::now_utc();
    let bytes = store.read(LICENCE, TOKEN_LIMIT)?;
    let (claims, lifecycle) = match bytes.as_deref() {
        None => (None, "missing"),
        Some(raw) => match std::str::from_utf8(raw).map_err(|_| INVALID.to_owned())
            .and_then(|text| verify_token(text, &trusted, &device, now)) {
            Ok(claims) => (Some(claims), "active"),
            Err(reason) if reason == EXPIRED => (None, "expired"),
            Err(_) => (None, "invalid"),
        }
    };
    let mut response = with_history(&store, state(&device, &name, claims)?);
    response["licenseStatus"] = json!(lifecycle);
    Ok(response)
}

fn activate_with(dir: &Path, text: &str, trusted: &[u8], now: OffsetDateTime) -> Result<Value> {
    let token = normalized_token(text)?;
    let store = Store::open(dir)?;
    let device = store.device()?;
    let claims = verify_token(token, trusted, &device, now)?;
    let name = store.name()?;
    store.replace(LICENCE, token.as_bytes())?;
    let response = state(&device, &name, Some(claims))?;
    let mut entries = history(&store);
    let item = json!({"plan": response["plan"], "expires": response["expires"]});
    if entries.first() != Some(&item) {
        entries.insert(0, item);
        entries.truncate(32);
        // Metadata is best-effort after the signed activation commits.
        let _ = store.replace("activation-history.json", &serde_json::to_vec(&entries).map_err(|_| STORE)?);
    }
    Ok(with_history(&store, response))
}

pub fn activate(dir: &Path, text: &str) -> Result<Value> {
    activate_with(dir, text, &trusted_key()?, OffsetDateTime::now_utc())
}

pub fn rename_device(dir: &Path, name: &str) -> Result<Value> {
    let name = valid_name(name)?;
    let store = Store::open(dir)?;
    let device = store.device()?;
    let claims = store.current(&trusted_key()?, &device, OffsetDateTime::now_utc())?;
    store.replace(LABEL, name.as_bytes())?;
    Ok(with_history(&store, state(&device, name, claims)?))
}

/// Retire l'activation locale. Le consentement est contrôlé par l'appelant IPC.
pub fn deactivate(dir: &Path) -> Result<Value> {
    let store = Store::open(dir)?;
    let device = store.device()?;
    let name = store.name()?;
    discard(&store.dir.join(LICENCE))?;
    Ok(with_history(&store, state(&device, &name, None)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    struct Fixture(std::path::PathBuf);

    impl Fixture {
        fn new() -> Self {
            let mut random = [0u8; DEVICE_BYTES];
            SystemRandom::new().fill(&mut random).unwrap();
            let path = std::env::temp_dir().join(format!("sw-licence-{}", URL_SAFE_NO_PAD.encode(random)));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn issue(key: &Ed25519KeyPair, device: &str) -> String {
        let message = signing_message(device, "Advanced", "2099-01-01T00:00:00Z").unwrap();
        let proof = URL_SAFE_NO_PAD.encode(key.sign(message.as_bytes()).as_ref());
        format!("{message}.{proof}")
    }

    fn fixture_key() -> Ed25519KeyPair {
        let private = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).unwrap();
        Ed25519KeyPair::from_pkcs8(private.as_ref()).unwrap()
    }

    #[test]
    fn identity_and_name_persist_and_local_reset_keeps_them() {
        let fixture = Fixture::new();
        let dir = fixture.0.join("licensing");
        let original = status(&dir).unwrap();
        assert_eq!(original["plan"], "Free");
        assert!(original["expires"].is_null());
        assert!(valid_device(original["deviceId"].as_str().unwrap()));
        assert_eq!(status(&dir).unwrap(), original);
        assert_eq!(rename_device(&dir, " Bureau ").unwrap()["devices"][0]["name"], "Bureau");
        assert_eq!(rename_device(&dir, "Bad\nname").unwrap_err(), NAME_INVALID);
        let reset = deactivate(&dir).unwrap();
        assert_eq!(reset["deviceId"], original["deviceId"]);
        assert_eq!(reset["devices"][0]["name"], "Bureau");
    }

    #[test]
    fn signature_device_edition_and_expiration_are_enforced() {
        let key = fixture_key();
        let wrong_key = fixture_key();
        let pubkey = key.public_key().as_ref();
        let id = URL_SAFE_NO_PAD.encode([3u8; DEVICE_BYTES]);
        let other_id = URL_SAFE_NO_PAD.encode([4u8; DEVICE_BYTES]);
        let token = issue(&key, &id);
        let now = OffsetDateTime::now_utc();
        let verifies = |text: &str, device: &str, at| {
            verify_token(text, pubkey, device, at).map(|license| license.plan)
        };
        assert_eq!(verifies(&token, &id, now), Ok("Advanced"));
        assert_eq!(verifies(&token, &other_id, now), Err(OTHER_DEVICE.into()));
        assert_eq!(verifies(&token, &id, expiry("2099-01-01T00:00:00Z").unwrap()), Err(EXPIRED.into()));
        assert!(verify_token(&token, wrong_key.public_key().as_ref(), &id, now).is_err());
        assert_eq!(verifies(&token.replace("SWL1", "SWL2"), &id, now), Err(INVALID.into()));
        let (message, proof) = token.rsplit_once('.').unwrap();
        let other_payload = signing_message(&id, "Enterprise", "2099-01-01T00:00:00Z").unwrap();
        assert_eq!(verifies(&format!("{other_payload}.{proof}"), &id, now), Err(INVALID.into()));
        let mut tampered_proof = URL_SAFE_NO_PAD.decode(proof).unwrap();
        tampered_proof[2] ^= 1;
        let tampered = format!("{message}.{}", URL_SAFE_NO_PAD.encode(tampered_proof));
        assert_eq!(verifies(&tampered, &id, now), Err(INVALID.into()));
        assert!(signing_message(&id, "Free", "2099-01-01T00:00:00Z").is_err());
        assert!(signing_message(&id, "Standard", "2099-01-01T01:00:00+01:00").is_err());
    }

    #[test]
    fn activation_is_atomic_and_failed_replacement_keeps_valid_licence() {
        let fixture = Fixture::new();
        let dir = fixture.0.join("licensing");
        let first = status(&dir).unwrap();
        let device = first["deviceId"].as_str().unwrap();
        let key = fixture_key();
        let trusted = key.public_key().as_ref();
        let token = issue(&key, device);
        let now = OffsetDateTime::now_utc();
        let activated = activate_with(&dir, &format!("\u{feff}{token}\r\n"), trusted, now).unwrap();
        assert_eq!(activated["plan"], "Advanced");
        assert_eq!(activated["licenseHistory"], json!([{"plan":"Advanced","expires":"2099-01-01T00:00:00Z"}]));
        assert_eq!(activated["expires"], "2099-01-01T00:00:00Z");
        assert_eq!(activate_with(&dir, "invalid", trusted, now).unwrap_err(), INVALID);
        let store = Store::open(&dir).unwrap();
        assert!(Store::open(&dir).is_err());
        assert_eq!(store.read(LICENCE, TOKEN_LIMIT).unwrap().unwrap(), token.as_bytes());
        assert_eq!(store.current(trusted, device, now).unwrap().unwrap().plan, "Advanced");
        assert!(store.current(trusted, device, expiry("2099-01-01T00:00:00Z").unwrap()).unwrap().is_none());
        store.replace(LICENCE, &vec![b'0'; TOKEN_LIMIT + 100]).unwrap();
        assert!(store.current(trusted, device, now).unwrap().is_none());
        drop(store);
        assert_eq!(deactivate(&dir).unwrap()["plan"], "Free");
        assert!(!dir.join(LICENCE).exists());
    }
}
