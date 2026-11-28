//! Local profiles are scoped to one Windows user's application data directory.
//! Sessions live in memory. The Windows user who owns the store can also modify it.
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::{
    pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::ptr;
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Cursor, Read, Write},
    num::NonZeroU32,
    os::windows::fs::{MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
    FILE_SHARE_READ, FILE_SHARE_WRITE,
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
};

type Result<T> = std::result::Result<T, String>;
const STORE_ERROR: &str = "account_storage_error";
const INVALID: &str = "account_invalid_request";
const BAD_PHOTO: &str = "account_photo_invalid";
const BAD_CREDENTIALS: &str = "account_invalid_credentials";
const SIGN_IN: &str = "account_sign_in_required";
const RATE_LIMITED: &str = "account_rate_limited";
const ITERATIONS: NonZeroU32 = NonZeroU32::new(600_000).unwrap();
const PHOTO_PREFIX: &str = "data:image/png;base64,";
const MAX_PNG: usize = 256 * 1024;
const MAX_PHOTO_CHARS: usize = PHOTO_PREFIX.len() + MAX_PNG.div_ceil(3) * 4;
const MAX_STORE: usize = 16 * 1024 * 1024;
const MAX_SEALED: usize = MAX_STORE + 64 * 1024;
const ACCOUNT_FILE: &str = "accounts.dpapi";
const MAX_USERS: usize = 32;

/// The versioned public price catalog accompanies account state. It grants no rights.
pub fn commercial_catalog() -> Value {
    serde_json::from_str(include_str!("../commercial/plans.json"))
        .expect("valid SystemWorks price catalog")
}
const FAILURE_LIMIT: u8 = 5;
const DELAY_SECONDS: u64 = 60;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    attempts: Attempts,
    name: String,
    photo: Option<String>,
    salt: [u8; 16],
    verifier: [u8; 32],
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Attempts {
    count: u8,
    until: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Database {
    schema: u32,
    pbkdf2_sha256_iterations: u32,
    users: BTreeMap<String, Profile>,
    // Unknown usernames share one bucket, keeping invalid input from growing the store.
    unknown_attempts: Attempts,
}

impl Default for Database {
    fn default() -> Self {
        Self {
            schema: 1,
            pbkdf2_sha256_iterations: ITERATIONS.get(),
            users: BTreeMap::new(),
            unknown_attempts: Attempts::default(),
        }
    }
}

struct Session {
    dir: PathBuf,
    username: String,
    // A password change creates a new salt and invalidates sessions in all other processes.
    credential_version: [u8; 16],
}

#[derive(Default)]
pub struct Accounts {
    session: Mutex<Option<Session>>,
}

fn checked(file: File, directory: bool) -> io::Result<File> {
    let meta = file.metadata()?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || meta.is_dir() != directory {
        return Err(io::Error::other("unexpected account store file type"));
    }
    Ok(file)
}

fn pin_dir(path: &Path) -> Result<File> {
    fs::create_dir_all(path).map_err(|_| STORE_ERROR)?;
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .and_then(|f| checked(f, true))
        .map_err(|_| STORE_ERROR.to_owned())
}

// DPAPI's default scope is the current Windows user. The filesystem ACL can also
// grant other local identities read access to the user's application data directory.
pub(crate) enum Protection {
    Seal,
    Open,
}

pub(crate) fn protect(bytes: &mut [u8], operation: Protection) -> Result<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(bytes.len()).map_err(|_| STORE_ERROR)?,
        pbData: bytes.as_mut_ptr(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // The SDK borrows input for the synchronous call and allocates the result with LocalAlloc.
    let ok = unsafe {
        match operation {
            Protection::Seal => CryptProtectData(
                &input,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            ),
            Protection::Open => CryptUnprotectData(
                &input,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            ),
        }
    };
    if ok == 0 || output.pbData.is_null() {
        return Err(STORE_ERROR.into());
    }
    let limit = match operation {
        Protection::Seal => MAX_SEALED,
        Protection::Open => MAX_STORE,
    };
    let length = output.cbData as usize;
    let result = if length == 0 || length > limit {
        Err(STORE_ERROR.into())
    } else {
        // DPAPI returned an initialized buffer of precisely cbData bytes.
        Ok(unsafe { std::slice::from_raw_parts(output.pbData, length) }.to_vec())
    };
    unsafe { LocalFree(output.pbData.cast()) };
    result
}

struct Store<'a> {
    path: &'a Path,
    _directories: [File; 2],
    _lock: File,
}

impl<'a> Store<'a> {
    fn open(path: &'a Path) -> Result<Self> {
        let parent = pin_dir(path.parent().ok_or(STORE_ERROR)?)?;
        let dir = pin_dir(path)?;
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(path.join("accounts.lock"))
            .and_then(|f| checked(f, false))
            .map_err(|_| STORE_ERROR)?;
        lock.try_lock().map_err(|_| "account_busy")?;
        Ok(Self {
            path,
            _directories: [parent, dir],
            _lock: lock,
        })
    }

    fn load(&self) -> Result<Database> {
        let file = match OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(self.path.join(ACCOUNT_FILE))
            .and_then(|f| checked(f, false))
        {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Database::default()),
            Err(_) => return Err(STORE_ERROR.into()),
        };
        let mut raw = Vec::new();
        file.take(MAX_SEALED as u64 + 1)
            .read_to_end(&mut raw)
            .map_err(|_| STORE_ERROR)?;
        if raw.len() > MAX_SEALED {
            return Err(STORE_ERROR.into());
        }
        let raw = protect(&mut raw, Protection::Open)?;
        let db: Database = serde_json::from_slice(&raw).map_err(|_| STORE_ERROR)?;
        if db.schema != 1
            || db.pbkdf2_sha256_iterations != ITERATIONS.get()
            || db.users.len() > MAX_USERS
            || db.unknown_attempts.count > FAILURE_LIMIT
        {
            return Err(STORE_ERROR.into());
        }
        for (id, profile) in &db.users {
            if profile.attempts.count > FAILURE_LIMIT
                || normalize_username(id).as_ref() != Ok(id)
                || name(&profile.name).ok() != Some(profile.name.as_str())
                || profile
                    .photo
                    .as_deref()
                    .is_some_and(|p| p.len() > MAX_PHOTO_CHARS || !p.starts_with(PHOTO_PREFIX))
            {
                return Err(STORE_ERROR.into());
            }
        }
        Ok(db)
    }

    fn save(&self, db: &Database) -> Result<()> {
        let mut raw = serde_json::to_vec(db).map_err(|_| STORE_ERROR)?;
        if raw.len() > MAX_STORE {
            return Err("account_limit".into());
        }
        let sealed = protect(&mut raw, Protection::Seal)?;
        let pending = self.path.join("accounts.pending");
        // Holding the process-wide file lock makes a leftover pending entry a stale, uncommitted write.
        match fs::remove_file(&pending) {
            Ok(()) => (),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(_) => return Err(STORE_ERROR.into()),
        }
        let mut file = File::create_new(&pending).map_err(|_| STORE_ERROR)?;
        file.write_all(&sealed)
            .and_then(|_| file.sync_all())
            .map_err(|_| STORE_ERROR)?;
        drop(file);
        fs::rename(&pending, self.path.join(ACCOUNT_FILE)).map_err(|_| STORE_ERROR.to_owned())
    }
}

fn field<'a>(request: &'a Value, key: &str) -> Result<&'a str> {
    request
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| INVALID.into())
}

fn normalize_username(raw: &str) -> Result<String> {
    if raw.len() > 128 {
        return Err("account_username_invalid".into());
    }
    let trimmed = raw.trim();
    if !(3..=32).contains(&trimmed.len())
        || !trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
    {
        return Err("account_username_invalid".into());
    }
    Ok(trimmed.to_ascii_lowercase())
}

fn name(raw: &str) -> Result<&str> {
    if raw.len() > 512 {
        return Err("account_name_invalid".into());
    }
    let trimmed = raw.trim();
    if !(1..=64).contains(&trimmed.chars().count()) || trimmed.chars().any(char::is_control) {
        return Err("account_name_invalid".into());
    }
    Ok(trimmed)
}

fn new_password(raw: &str, username: &str) -> Result<()> {
    if raw.len() > 512 {
        return Err("account_password_weak".into());
    }
    let folded = raw.to_lowercase();
    let first = raw.chars().next();
    let common = [
        "123456789012345",
        "1234567890123456",
        "passwordpassword",
        "password123456789",
        "motdepasse123456",
        "azertyazertyazerty",
        "qwertyuiopasdfgh",
        "letmeinletmeinletmein",
    ];
    if !(15..=128).contains(&raw.chars().count())
        || raw.chars().any(char::is_control)
        || raw.trim().is_empty()
        || folded == username
        || common.contains(&folded.as_str())
        || raw.chars().all(|c| Some(c) == first)
    {
        return Err("account_password_weak".into());
    }
    Ok(())
}

fn photo(value: Option<&Value>) -> Result<Option<String>> {
    let Some(value) = value.filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let url = value.as_str().ok_or(BAD_PHOTO)?;
    if url.len() > MAX_PHOTO_CHARS {
        return Err(BAD_PHOTO.into());
    }
    let encoded = url.strip_prefix(PHOTO_PREFIX).ok_or(BAD_PHOTO)?;
    let bytes = STANDARD.decode(encoded).map_err(|_| BAD_PHOTO)?;
    if bytes.len() > MAX_PNG {
        return Err(BAD_PHOTO.into());
    }
    let mut decoder = png::Decoder::new_with_limits(
        Cursor::new(bytes),
        png::Limits {
            bytes: 4 * 1024 * 1024,
        },
    );
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let header = decoder.read_header_info().map_err(|_| BAD_PHOTO)?;
    if header.width == 0 || header.height == 0 || header.width > 512 || header.height > 512 {
        return Err(BAD_PHOTO.into());
    }
    let mut reader = decoder.read_info().map_err(|_| BAD_PHOTO)?;
    if reader.info().animation_control.is_some() {
        return Err(BAD_PHOTO.into());
    }
    let size = reader
        .output_buffer_size()
        .filter(|n| *n <= 512 * 512 * 4)
        .ok_or(BAD_PHOTO)?;
    let mut pixels = vec![0; size];
    let frame = reader.next_frame(&mut pixels).map_err(|_| BAD_PHOTO)?;
    reader.finish().map_err(|_| BAD_PHOTO)?;
    // Save only pixel data. Ancillary metadata and any bytes after the input IEND are discarded.
    let mut clean = Vec::new();
    let mut encoder = png::Encoder::new(&mut clean, frame.width, frame.height);
    encoder.set_color(frame.color_type);
    encoder.set_depth(frame.bit_depth);
    let mut writer = encoder.write_header().map_err(|_| BAD_PHOTO)?;
    writer
        .write_image_data(&pixels[..frame.buffer_size()])
        .map_err(|_| BAD_PHOTO)?;
    writer.finish().map_err(|_| BAD_PHOTO)?;
    if clean.len() > MAX_PNG {
        return Err(BAD_PHOTO.into());
    }
    Ok(Some(format!("{PHOTO_PREFIX}{}", STANDARD.encode(clean))))
}

fn credentials(password: &str) -> Result<([u8; 16], [u8; 32])> {
    let mut salt = [0; 16];
    SystemRandom::new()
        .fill(&mut salt)
        .map_err(|_| STORE_ERROR)?;
    let mut hash = [0; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        ITERATIONS,
        &salt,
        password.as_bytes(),
        &mut hash,
    );
    Ok((salt, hash))
}

fn verify(store: &Store<'_>, db: &mut Database, username: &str, password: &str) -> Result<()> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| STORE_ERROR)?
        .as_secs();
    let user = db.users.get_mut(username);
    let (salt, hash, attempts, known) = match user {
        Some(user) => (&user.salt, &user.verifier, &mut user.attempts, true),
        None => (&[0u8; 16], &[0u8; 32], &mut db.unknown_attempts, false),
    };
    if attempts.until > now {
        return Err(RATE_LIMITED.into());
    }
    // Use a same-cost dummy verifier for unknown users. A dummy match never authenticates.
    if password.len() > 512 {
        return Err(BAD_CREDENTIALS.into());
    }
    let matches = pbkdf2::verify(
        pbkdf2::PBKDF2_HMAC_SHA256,
        ITERATIONS,
        salt,
        password.as_bytes(),
        hash,
    )
    .is_ok();
    if matches && known {
        *attempts = Attempts::default();
        return Ok(());
    }
    if attempts.until != 0 {
        *attempts = Attempts::default();
    }
    attempts.count += 1;
    let limited = attempts.count >= FAILURE_LIMIT;
    if limited {
        attempts.until = now.saturating_add(DELAY_SECONDS);
    }
    store.save(db)?;
    Err(if limited {
        RATE_LIMITED
    } else {
        BAD_CREDENTIALS
    }
    .into())
}

fn signed_out() -> Value {
    json!({"signedIn":false, "username":null, "name":null, "photo":null})
}

fn state(username: &str, profile: &Profile) -> Value {
    json!({"signedIn":true,"username":username,"name":profile.name,"photo":profile.photo})
}

impl Accounts {
    /// Serve a request from the local trusted application bridge. The application chooses dir.
    pub fn handle(&self, dir: &Path, request: &Value) -> Result<Value> {
        let action = field(request, "action")?;
        let fields: &[&str] = match action {
            "state" | "logout" => &[],
            "register" => &["username", "name", "password", "photo"],
            "login" => &["username", "password"],
            "profile" => &["name", "photo"],
            "password" => &["currentPassword", "newPassword"],
            _ => return Err(INVALID.into()),
        };
        if request
            .as_object()
            .ok_or(INVALID)?
            .keys()
            .any(|k| k != "action" && !fields.contains(&k.as_str()))
        {
            return Err(INVALID.into());
        }
        let mut session = self.session.lock().map_err(|_| STORE_ERROR)?;
        if action == "logout" {
            *session = None;
            return Ok(signed_out());
        }
        if session.is_none() && action == "state" {
            return Ok(signed_out());
        }
        let store = Store::open(dir)?;
        let mut db = store.load()?;
        let active = session
            .as_ref()
            .filter(|s| {
                s.dir == dir
                    && db
                        .users
                        .get(&s.username)
                        .is_some_and(|p| p.salt == s.credential_version)
            })
            .map(|s| s.username.to_owned());
        if active.is_none() {
            *session = None;
        }
        match action {
            "state" => Ok(active
                .as_deref()
                .map(|id| state(id, &db.users[id]))
                .unwrap_or_else(signed_out)),
            "register" | "login" => {
                if active.is_some() {
                    return Err("account_already_signed_in".into());
                }
                let id = normalize_username(field(request, "username")?)?;
                let password = field(request, "password")?;
                if action == "register" {
                    if db.users.contains_key(&id) {
                        return Err("account_exists".into());
                    }
                    if db.users.len() == MAX_USERS {
                        return Err("account_limit".into());
                    }
                    new_password(password, &id)?;
                    let name = name(field(request, "name")?)?.to_owned();
                    let photo = photo(request.get("photo"))?;
                    let (salt, verifier) = credentials(password)?;
                    db.users.insert(
                        id.clone(),
                        Profile {
                            name,
                            photo,
                            salt,
                            verifier,
                            attempts: Attempts::default(),
                        },
                    );
                } else {
                    verify(&store, &mut db, &id, password)?;
                }
                store.save(&db)?;
                let profile = &db.users[&id];
                *session = Some(Session {
                    dir: dir.to_owned(),
                    username: id.clone(),
                    credential_version: profile.salt,
                });
                Ok(state(&id, profile))
            }
            "profile" | "password" => {
                let id = active.ok_or(SIGN_IN)?;
                if action == "password" {
                    let old = field(request, "currentPassword")?;
                    let new = field(request, "newPassword")?;
                    new_password(new, &id)?;
                    if old == new {
                        return Err("account_password_weak".into());
                    }
                    verify(&store, &mut db, &id, old)?;
                    let (salt, verifier) = credentials(new)?;
                    let profile = db.users.get_mut(&id).ok_or(SIGN_IN)?;
                    profile.salt = salt;
                    profile.verifier = verifier;
                } else {
                    if request.get("name").is_none() && request.get("photo").is_none() {
                        return Err(INVALID.into());
                    }
                    let profile = db.users.get_mut(&id).ok_or(SIGN_IN)?;
                    if let Some(value) = request.get("name") {
                        profile.name =
                            name(value.as_str().ok_or("account_name_invalid")?)?.to_owned();
                    }
                    if let Some(value) = request.get("photo") {
                        profile.photo = photo(Some(value))?;
                    }
                }
                store.save(&db)?;
                let profile = &db.users[&id];
                *session = Some(Session {
                    dir: dir.to_owned(),
                    username: id.clone(),
                    credential_version: profile.salt,
                });
                Ok(state(&id, profile))
            }
            _ => Err(INVALID.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PASS: &str = "Les étoiles suivent une orbite.";
    const NEW_PASS: &str = "La lune dépasse les collines.";

    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let mut suffix = [0u8; 12];
            SystemRandom::new().fill(&mut suffix).unwrap();
            let id = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(suffix);
            let dir = std::env::temp_dir().join(format!("sw-accounts-{id}"));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn register(accounts: &Accounts, dir: &Path, username: &str) -> Result<Value> {
        accounts.handle(
            dir,
            &json!({"action":"register","username":username,"password":PASS,"name":" Léa "}),
        )
    }
    fn login(accounts: &Accounts, dir: &Path, username: &str, password: &str) -> Result<Value> {
        accounts.handle(
            dir,
            &json!({"action":"login","username":username,"password":password}),
        )
    }
    fn picture(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&vec![0; width as usize * height as usize])
            .unwrap();
        writer.finish().unwrap();
        bytes
    }

    #[test]
    fn credentials_sessions_and_current_password_are_required() {
        let fixture = Fixture::new();
        let dir = &fixture.0;
        let a = Accounts::default();
        let b = Accounts::default();
        let fresh = a.handle(dir, &json!({"action":"state"})).unwrap();
        assert_eq!(fresh, signed_out());
        assert!(!dir.join(ACCOUNT_FILE).exists());
        assert_eq!(
            a.handle(dir, &json!({"action":"profile","name":"X"})),
            Err(SIGN_IN.into())
        );
        let state = register(&a, dir, " ALPHA ").unwrap();
        assert_eq!(state["username"], "alpha");
        assert_eq!(state["name"], "Léa");
        assert_eq!(register(&b, dir, "Alpha"), Err("account_exists".into()));
        assert_eq!(b.handle(dir, &json!({"action":"state"})).unwrap(), fresh);
        let mut encrypted = fs::read(dir.join(ACCOUNT_FILE)).unwrap();
        assert!(serde_json::from_slice::<Value>(&encrypted).is_err());
        assert!(!encrypted.windows(5).any(|part| part == b"alpha"));
        let decoded = protect(&mut encrypted, Protection::Open).unwrap();
        let bytes = String::from_utf8(decoded).unwrap();
        assert!(!bytes.contains(PASS));
        assert_eq!(
            serde_json::from_str::<Value>(&bytes).unwrap()["pbkdf2_sha256_iterations"],
            600000
        );
        assert_eq!(
            login(&b, dir, "alpha", "incorrect"),
            Err(BAD_CREDENTIALS.into())
        );
        assert_eq!(login(&b, dir, "ALPHA", PASS).unwrap()["signedIn"], true);
        assert_eq!(
            a.handle(
                dir,
                &json!({"action":"password","currentPassword":"incorrect","newPassword":NEW_PASS})
            ),
            Err(BAD_CREDENTIALS.into())
        );
        assert_eq!(
            a.handle(
                dir,
                &json!({"action":"password","currentPassword":PASS,"newPassword":NEW_PASS})
            )
            .unwrap()["signedIn"],
            true
        );
        assert_eq!(b.handle(dir, &json!({"action":"state"})).unwrap(), fresh);
        assert_eq!(a.handle(dir, &json!({"action":"logout"})).unwrap(), fresh);
        assert_eq!(login(&a, dir, "alpha", PASS), Err(BAD_CREDENTIALS.into()));
        assert_eq!(
            login(&a, dir, "alpha", NEW_PASS).unwrap()["username"],
            "alpha"
        );
    }

    #[test]
    fn rate_limit_survives_a_new_instance_and_is_scoped_to_the_target_profile() {
        let fixture = Fixture::new();
        let dir = &fixture.0;
        register(&Accounts::default(), dir, "alpha").unwrap();
        register(&Accounts::default(), dir, "bravo").unwrap();
        for _ in 1..FAILURE_LIMIT {
            assert_eq!(
                login(&Accounts::default(), dir, "ALPHA", "wrong"),
                Err(BAD_CREDENTIALS.into())
            );
        }
        assert_eq!(
            login(&Accounts::default(), dir, "alpha", "wrong"),
            Err(RATE_LIMITED.into())
        );
        assert_eq!(
            login(&Accounts::default(), dir, "bravo", PASS).unwrap()["signedIn"],
            true
        );
        assert_eq!(
            login(&Accounts::default(), dir, "alpha", PASS),
            Err(RATE_LIMITED.into())
        );
        {
            let store = Store::open(dir).unwrap();
            let mut db = store.load().unwrap();
            assert_ne!(db.users["alpha"].salt, db.users["bravo"].salt);
            assert_ne!(db.users["alpha"].verifier, db.users["bravo"].verifier);
            db.users.get_mut("alpha").unwrap().attempts.until = 1;
            store.save(&db).unwrap();
        }
        assert_eq!(
            login(&Accounts::default(), dir, "alpha", PASS).unwrap()["signedIn"],
            true
        );
    }

    #[test]
    fn profile_changes_are_atomic_and_png_uploads_only_keep_pixels() {
        let fixture = Fixture::new();
        let a = Accounts::default();
        register(&a, &fixture.0, "alpha").unwrap();
        let mut bytes = picture(2, 2);
        bytes.extend_from_slice(b"private-metadata-after-image");
        let original = format!("{PHOTO_PREFIX}{}", STANDARD.encode(bytes));
        let state = a
            .handle(
                &fixture.0,
                &json!({"action":"profile","name":"Julia","photo":original}),
            )
            .unwrap();
        assert_eq!(state["name"], "Julia");
        let clean = state["photo"].as_str().unwrap();
        assert_ne!(clean, original);
        assert!(photo(Some(&json!(clean))).unwrap().is_some());
        assert_eq!(
            a.handle(
                &fixture.0,
                &json!({"action":"profile","name":"Other","photo":"https://example.invalid/avatar"})
            ),
            Err(BAD_PHOTO.into())
        );
        assert_eq!(
            a.handle(&fixture.0, &json!({"action":"state"})).unwrap(),
            state
        );
        let state = a
            .handle(&fixture.0, &json!({"action":"profile","photo":null}))
            .unwrap();
        assert!(state["photo"].is_null());
    }

    #[test]
    fn bounded_inputs_and_truncated_pngs_are_rejected() {
        assert!(new_password(PASS, "alpha").is_ok());
        for weak in [
            "abc",
            "123456789012345",
            "                ",
            "aaaaaaaaaaaaaaaa",
        ] {
            assert_eq!(
                new_password(weak, "alpha"),
                Err("account_password_weak".into())
            );
        }
        assert!(new_password(&"a".repeat(4096), "alpha").is_err());
        assert!(normalize_username("a/b").is_err());
        assert!(name("line\nbreak").is_err());
        let full = picture(2, 2);
        let mut invalid = vec![
            full[..full.len() - 7].to_vec(),
            picture(513, 1),
            vec![0; MAX_PNG + 1],
        ];
        invalid.push(b"<svg/>".to_vec());
        for bytes in invalid {
            assert_eq!(
                photo(Some(&json!(format!(
                    "{PHOTO_PREFIX}{}",
                    STANDARD.encode(bytes)
                )))),
                Err(BAD_PHOTO.into())
            );
        }
    }

    #[test]
    fn registration_fails_safely_if_another_process_owns_the_lock() {
        const ENV: &str = "SYSTEMWORKS_ACCOUNT_TEST_STORE";
        if let Some(path) = std::env::var_os(ENV) {
            assert_eq!(
                register(&Accounts::default(), Path::new(&path), "alpha"),
                Err("account_busy".into())
            );
            return;
        }
        let fixture = Fixture::new();
        let held = Store::open(&fixture.0).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--test-threads",
                "1",
                "registration_fails_safely_if_another_process_owns_the_lock",
            ])
            .env(ENV, &fixture.0)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "child process failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"));
        assert!(!fixture.0.join(ACCOUNT_FILE).exists());
        drop(held);
        assert_eq!(
            register(&Accounts::default(), &fixture.0, "alpha").unwrap()["signedIn"],
            true
        );
    }

    #[test]
    fn protected_store_rejects_changed_ciphertext_without_resetting_accounts() {
        let fixture = Fixture::new();
        register(&Accounts::default(), &fixture.0, "alpha").unwrap();
        let file = fixture.0.join(ACCOUNT_FILE);
        let mut encrypted = fs::read(&file).unwrap();
        let last = encrypted.len() - 1;
        encrypted[last] ^= 0x80;
        fs::write(&file, &encrypted).unwrap();
        assert_eq!(
            login(&Accounts::default(), &fixture.0, "alpha", PASS),
            Err(STORE_ERROR.into())
        );
        assert_eq!(fs::read(&file).unwrap(), encrypted);
    }

    #[test]
    fn independent_stores_lock_and_corrupt_data_is_preserved() {
        let fixture = Fixture::new();
        let lock = Store::open(&fixture.0).unwrap();
        assert_eq!(
            register(&Accounts::default(), &fixture.0, "alpha"),
            Err("account_busy".into())
        );
        drop(lock);
        fs::write(fixture.0.join(ACCOUNT_FILE), b"incomplete").unwrap();
        assert_eq!(
            register(&Accounts::default(), &fixture.0, "alpha"),
            Err(STORE_ERROR.into())
        );
        assert_eq!(
            fs::read(fixture.0.join(ACCOUNT_FILE)).unwrap(),
            b"incomplete"
        );
    }
}
