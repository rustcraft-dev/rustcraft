//! ed25519 through `openssl`, as the launcher's binaries have been signed since the launcher 0.1: the private key
//! is a PEM file (PKCS#8, as `openssl genpkey -algorithm ed25519` writes it), a signature is 64
//! bytes written in hex.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU32, Ordering},
};

/// The DER of an ed25519 public key before its 32 bytes (SubjectPublicKeyInfo, RFC 8410).
const PUBLIC_PREFIX: &str = "302a300506032b6570032100";

/// A folder of the system's temporary folder, private, removed when dropped.
pub struct Temporary(pub PathBuf);

impl Temporary {
    pub fn new() -> Result<Self, String> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "rustcraft-ship-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).map_err(|err| format!("{}: {err}", path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o700));
        }
        Ok(Self(path))
    }
}

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn openssl(args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("openssl")
        .args(args)
        .output()
        .map_err(|err| format!("openssl: {err}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        Err(format!(
            "openssl {}: {}",
            args.first().unwrap_or(&""),
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    let text = text.trim();
    if !text.len().is_multiple_of(2) {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(text.get(i..i + 2)?, 16).ok())
        .collect()
}

/// A private key for signing.
pub struct Key {
    path: PathBuf,
    // holds the file of a key given in a variable until the key is dropped
    _folder: Option<Temporary>,
}

impl Key {
    pub fn from_file(path: &Path) -> Result<Self, String> {
        if !path.is_file() {
            return Err(format!("{}: no such key", path.display()));
        }
        Ok(Self {
            path: path.to_path_buf(),
            _folder: None,
        })
    }

    /// The key whose PEM text is the value of the environment variable `name`, written to a
    /// private temporary file for openssl, removed with the key.
    pub fn from_variable(name: &str) -> Result<Self, String> {
        let pem = std::env::var(name).map_err(|_| format!("the variable {name} holds no key"))?;
        if pem.trim().is_empty() {
            return Err(format!("the variable {name} is empty"));
        }
        let folder = Temporary::new()?;
        let path = folder.0.join("key.pem");
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        use std::io::Write;
        let mut file = options
            .open(&path)
            .map_err(|err| format!("{}: {err}", path.display()))?;
        writeln!(file, "{}", pem.trim()).map_err(|err| err.to_string())?;
        Ok(Self {
            path,
            _folder: Some(folder),
        })
    }

    /// The raw public key (32 bytes), in hex.
    pub fn public_hex(&self) -> Result<String, String> {
        let key = self.path.to_string_lossy();
        let der = openssl(&["pkey", "-in", &key, "-pubout", "-outform", "DER"])?;
        if der.len() < 32 || !hex(&der).starts_with(PUBLIC_PREFIX) {
            return Err("the signing key is not an ed25519 key".into());
        }
        Ok(hex(&der[der.len() - 32..]))
    }

    /// The signature of `message`, in hex.
    pub fn sign(&self, message: &[u8]) -> Result<String, String> {
        let folder = Temporary::new()?;
        let input = folder.0.join("message");
        let output = folder.0.join("signature");
        fs::write(&input, message).map_err(|err| err.to_string())?;
        openssl(&[
            "pkeyutl",
            "-sign",
            "-inkey",
            &self.path.to_string_lossy(),
            "-rawin",
            "-in",
            &input.to_string_lossy(),
            "-out",
            &output.to_string_lossy(),
        ])?;
        let signature = fs::read(&output).map_err(|err| err.to_string())?;
        if signature.len() != 64 {
            return Err("openssl wrote no ed25519 signature".into());
        }
        Ok(hex(&signature))
    }
}

/// Whether `signature` (hex) is the signature of `message` by the public key `public` (hex).
pub fn verify(public: &str, message: &[u8], signature: &str) -> Result<bool, String> {
    let (Some(key), Some(signature)) = (unhex(public), unhex(signature)) else {
        return Ok(false);
    };
    if key.len() != 32 || signature.len() != 64 {
        return Ok(false);
    }
    let folder = Temporary::new()?;
    let der = folder.0.join("public.der");
    let input = folder.0.join("message");
    let sig = folder.0.join("signature");
    let mut bytes = unhex(PUBLIC_PREFIX).expect("hex");
    bytes.extend_from_slice(&key);
    fs::write(&der, bytes).map_err(|err| err.to_string())?;
    fs::write(&input, message).map_err(|err| err.to_string())?;
    fs::write(&sig, signature).map_err(|err| err.to_string())?;
    let status = Command::new("openssl")
        .args(["pkeyutl", "-verify", "-pubin", "-keyform", "DER", "-inkey"])
        .arg(&der)
        .args(["-rawin", "-in"])
        .arg(&input)
        .arg("-sigfile")
        .arg(&sig)
        .output()
        .map_err(|err| format!("openssl: {err}"))?;
    Ok(status.status.success())
}

/// The public key the launcher embeds (`PUBLIC_KEY_HEX` of its selfupdate.rs), which every
/// launcher installed checks the signatures with.
pub fn embedded_public_key(root: &Path) -> Result<String, String> {
    for source in [
        "launcher/src/selfupdate.rs",
        "apps/launcher/src/selfupdate.rs",
    ] {
        let Ok(text) = fs::read_to_string(root.join(source)) else {
            continue;
        };
        let after = text
            .split_once("PUBLIC_KEY_HEX: &str =")
            .map(|(_, after)| after.trim_start());
        if let Some(hex) = after
            .and_then(|after| after.strip_prefix('"'))
            .and_then(|after| after.get(..64))
        {
            if unhex(hex).is_some_and(|key| key.len() == 32) {
                return Ok(hex.to_string());
            }
        }
        return Err(format!(
            "no PUBLIC_KEY_HEX in {source}: say where it went here"
        ));
    }
    Err("the launcher's selfupdate.rs is not found: say where it went here".into())
}
