//! Outil propriétaire hors ligne. Le programme d'installation client ne distribue pas ce binaire.

use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ring::{
    rand::SystemRandom,
    signature::{Ed25519KeyPair, KeyPair},
};
use std::{
    env,
    ffi::{OsString, c_void},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::{MetadataExt, OpenOptionsExt},
        io::FromRawHandle,
    },
    path::{Path, PathBuf},
    process::ExitCode,
    ptr::null_mut,
};
use systemworks::licensing::{owner_message, owner_trial_message, signing_message};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, ERROR_ALREADY_EXISTS, GENERIC_WRITE, GetLastError, HANDLE,
        INVALID_HANDLE_VALUE, LocalFree,
    },
    Security::{
        Authorization::{
            ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
            SDDL_REVISION_1,
        },
        GetTokenInformation, SECURITY_ATTRIBUTES, TOKEN_QUERY, TOKEN_USER, TokenUser,
    },
    Storage::FileSystem::{
        CREATE_NEW, CreateDirectoryW, CreateFileW, FILE_ATTRIBUTE_NORMAL,
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT,
        FILE_SHARE_READ, FILE_SHARE_WRITE,
    },
    System::{
        Com::CoTaskMemFree,
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
    UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath},
};

type Result<T> = std::result::Result<T, String>;
const KEY_FILE_LIMIT: u64 = 1024;

struct Token(HANDLE);
impl Drop for Token {
    fn drop(&mut self) {
        // SAFETY: Ce handle est possédé par Token.
        unsafe { CloseHandle(self.0) };
    }
}

struct LocalMemory(*mut c_void);
impl Drop for LocalMemory {
    fn drop(&mut self) {
        // SAFETY: Les deux fonctions de conversion Win32 allouent via LocalAlloc.
        unsafe { LocalFree(self.0) };
    }
}

fn current_user_sid() -> Result<String> {
    let mut handle = null_mut();
    // SAFETY: Le pseudo-handle désigne le processus courant. Le handle token est en sortie.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut handle) } == 0 {
        return Err("Jeton du compte inaccessible.".into());
    }
    let token = Token(handle);
    let mut size = 0;
    // SAFETY: Première passe de dimensionnement sans tampon de données.
    unsafe { GetTokenInformation(token.0, TokenUser, null_mut(), 0, &mut size) };
    if size < size_of::<TOKEN_USER>() as u32 || size > 64 * 1024 {
        return Err("Impossible de déterminer l'identité du compte.".into());
    }
    let mut words = vec![0usize; (size as usize).div_ceil(size_of::<usize>())];
    // SAFETY: Le tampon est aligné et contient au moins size octets.
    if unsafe { GetTokenInformation(token.0, TokenUser, words.as_mut_ptr().cast(), size, &mut size) } == 0 {
        return Err("Impossible de lire l'identité du compte.".into());
    }
    // SAFETY: Après succès, le tampon commence par TOKEN_USER et contient le SID référencé.
    let info = unsafe { &*words.as_ptr().cast::<TOKEN_USER>() };
    let mut wide = null_mut();
    // SAFETY: SID garanti par GetTokenInformation. La chaîne de sortie est allouée par Windows.
    if unsafe { ConvertSidToStringSidW(info.User.Sid, &mut wide) } == 0 || wide.is_null() {
        return Err("Impossible d'encoder le SID du compte.".into());
    }
    let _memory = LocalMemory(wide.cast());
    // SAFETY: Win32 retourne une chaîne UTF-16 terminée par NUL et au plus 184 caractères.
    let mut length = 0;
    while length < 184 && unsafe { *wide.add(length) } != 0 {
        length += 1;
    }
    // SAFETY: La boucle a vérifié chacun de ces caractères.
    let text = String::from_utf16(unsafe { std::slice::from_raw_parts(wide, length) })
        .map_err(|_| "SID Windows invalide.")?;
    if !text.starts_with("S-1-") || !text[4..].bytes().all(|byte| byte.is_ascii_digit() || byte == b'-') {
        return Err("SID Windows invalide.".into());
    }
    Ok(text)
}

fn private_descriptor() -> Result<LocalMemory> {
    let user = current_user_sid()?;
    let sddl: Vec<u16> = format!("O:{user}D:P(A;;FA;;;{user})")
        .encode_utf16()
        .chain([0])
        .collect();
    let mut descriptor = null_mut();
    // SAFETY: Le SDDL est terminé par NUL et le descripteur est une sortie Win32.
    let result = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(), SDDL_REVISION_1, &mut descriptor, null_mut(),
        )
    };
    if result == 0 || descriptor.is_null() {
        return Err("Impossible de créer les permissions privées.".into());
    }
    Ok(LocalMemory(descriptor))
}

fn private_attributes(descriptor: &LocalMemory) -> SECURITY_ATTRIBUTES {
    SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: 0,
    }
}

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain([0]).collect()
}

fn checked(file: File, directory: bool) -> io::Result<File> {
    let meta = file.metadata()?;
    if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || meta.is_dir() != directory {
        return Err(io::Error::other("unexpected path type"));
    }
    Ok(file)
}

fn local_app_data() -> Result<PathBuf> {
    let mut wide = null_mut();
    // SAFETY: GUID constant, jeton courant et pointeur de sortie inscriptible.
    let result = unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, 0, null_mut(), &mut wide) };
    if result < 0 || wide.is_null() {
        // SAFETY: La documentation exige de libérer la sortie même après un échec.
        unsafe { CoTaskMemFree(wide.cast()) };
        return Err("Répertoire LOCALAPPDATA indisponible.".into());
    }
    let mut length = 0;
    // SAFETY: La sortie allouée par Windows est une chaîne UTF-16 terminée par NUL.
    while unsafe { *wide.add(length) } != 0 {
        length += 1;
    }
    let path = PathBuf::from(OsString::from_wide(unsafe { std::slice::from_raw_parts(wide, length) }));
    // SAFETY: La copie Rust est indépendante et la chaîne appartient à l'appelant.
    unsafe { CoTaskMemFree(wide.cast()) };
    if !path.is_absolute() {
        return Err("Répertoire LOCALAPPDATA indisponible.".into());
    }
    Ok(path)
}

struct OwnerStore {
    dir: PathBuf,
    _anchors: [File; 2],
}

impl OwnerStore {
    fn open(create: bool) -> Result<Self> {
        let local = local_app_data()?;
        let base = open_directory(&local)?;
        let dir = local.join("SystemWorks-Owner");
        if create {
            let descriptor = private_descriptor()?;
            let attrs = private_attributes(&descriptor);
            let path = wide_path(&dir);
            // SAFETY: Chemin terminé par NUL et descripteur vivant pendant l'appel.
            if unsafe { CreateDirectoryW(path.as_ptr(), &attrs) } == 0
                && unsafe { GetLastError() } != ERROR_ALREADY_EXISTS
            {
                return Err("Impossible de créer le répertoire propriétaire.".into());
            }
        }
        let anchor = open_directory(&dir)?;
        Ok(Self {
            dir,
            _anchors: [anchor, base],
        })
    }

    fn key_path(&self, name: &str) -> Result<PathBuf> {
        if name.is_empty()
            || name.len() > 48
            || !name.bytes().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-'
            })
        {
            return Err("Nom de clé invalide. Utiliser a-z, 0-9 et le trait d'union.".into());
        }
        // Le préfixe exclut également les noms de périphériques Windows réservés.
        Ok(self.dir.join(format!("key-{name}.pk8")))
    }

    fn generate(&self, name: &str) -> Result<Ed25519KeyPair> {
        let path = self.key_path(name)?;
        let wide = wide_path(&path);
        let secret = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new())
            .map_err(|_| "Impossible de générer la clé.")?;
        let pair =
            Ed25519KeyPair::from_pkcs8(secret.as_ref()).map_err(|_| "Clé générée invalide.")?;
        let descriptor = private_descriptor()?;
        let attrs = private_attributes(&descriptor);
        // SAFETY: Le chemin est terminé par NUL. CREATE_NEW interdit tout écrasement.
        // Le descripteur DACL et SECURITY_ATTRIBUTES restent en mémoire pendant l'appel.
        let raw = unsafe {
            CreateFileW(
                wide.as_ptr(), GENERIC_WRITE, 0, &attrs, CREATE_NEW, FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        if raw == INVALID_HANDLE_VALUE {
            return Err("Impossible de créer la clé privée. Aucun fichier existant n'est écrasé.".into());
        }
        // SAFETY: CreateFileW a rendu un handle valide dont File prend possession.
        let mut file = unsafe { File::from_raw_handle(raw) };
        let written = file.write_all(secret.as_ref()).and_then(|_| file.sync_all());
        drop(file);
        if written.is_err() {
            let _ = fs::remove_file(&path);
            return Err("Écriture de la clé interrompue.".into());
        }
        Ok(pair)
    }

    fn read_key(&self, name: &str) -> Result<Ed25519KeyPair> {
        let file = OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
            .open(self.key_path(name)?)
            .and_then(|file| checked(file, false))
            .map_err(|_| "Clé privée inaccessible.")?;
        let mut bytes = Vec::new();
        file.take(KEY_FILE_LIMIT + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Clé privée illisible.")?;
        if bytes.len() as u64 > KEY_FILE_LIMIT {
            return Err("Clé privée invalide.".into());
        }
        Ed25519KeyPair::from_pkcs8(&bytes).map_err(|_| "Clé privée invalide.".into())
    }
}

fn open_directory(path: &Path) -> Result<File> {
    OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
        .open(path)
        .and_then(|file| checked(file, true))
        .map_err(|_| "Répertoire propriétaire indisponible.".into())
}

fn command(args: &[String]) -> Result<String> {
    match args {
        [command, name] if command == "generate-key" => {
            let pair = OwnerStore::open(true)?.generate(name)?;
            Ok(URL_SAFE_NO_PAD.encode(pair.public_key().as_ref()))
        }
        [command, name] if command == "public-key" => {
            let pair = OwnerStore::open(false)?.read_key(name)?;
            Ok(URL_SAFE_NO_PAD.encode(pair.public_key().as_ref()))
        }
        [command, key, device, item, expires] if matches!(command.as_str(), "issue" | "owner-edition" | "owner-trial") => {
            let message = match command.as_str() {
                "owner-edition" => owner_message(device, item, expires)?,
                "owner-trial" => owner_trial_message(device, item, expires)?,
                _ => signing_message(device, item, expires)?,
            };
            let key = OwnerStore::open(false)?.read_key(key)?;
            let sign = URL_SAFE_NO_PAD.encode(key.sign(message.as_bytes()).as_ref());
            Ok(format!("{message}.{sign}"))
        }
        _ => Err(concat!(
            "Usage : sw-license-admin generate-key NOM | public-key NOM | ",
            "issue NOM APPAREIL ÉDITION EXPIRATION_UTC | ",
            "owner-edition NOM APPAREIL ÉDITION EXPIRATION_UTC | ",
            "owner-trial NOM APPAREIL FONCTION EXPIRATION_UTC"
        ).into()),
    }
}

fn main() -> ExitCode {
    let Some(args) = env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().ok())
        .collect::<Option<Vec<_>>>()
    else {
        eprintln!("Arguments invalides.");
        return ExitCode::from(2);
    };
    match command(&args) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
