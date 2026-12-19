//! Real launcher icon fetcher (v1.0.124).
//!
//! The old pure-ZIP scanner matched file names (`ic_launcher.png`, split configs,
//! ...). On Android 8+ launcher icons are usually adaptive XML, and many apps
//! (including R8/AndResGuard-obfuscated APKs) have no plain `ic_launcher.png`
//! at all; the fallback then picked an arbitrary square PNG (a radio button, a
//! QR code, ...). Instead, a tiny Java helper running under `app_process` asks
//! the framework's PackageManager for the resolved icon and renders it to PNG.
//!
//! One helper process is kept alive and reused for every icon request; it reads
//! `[u32 BE len][pkg]` from stdin and writes `[u32 BE len][PNG]` (len = 0 means
//! the package has no icon). If it dies, it is restarted on the next request.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

const HELPER_DEX: &[u8] = include_bytes!("../assets/ihateads-iconhelper.dex");
const HELPER_BIN: &str = "/system/bin/app_process";
const HELPER_CLASS: &str = "io.github.ihateads.iconhelper.IconHelper";
const DEX_NAME: &str = ".ihateads-iconhelper.dex";
const MAX_PKG_LEN: usize = 255;
const MAX_ICON_BYTES: usize = 2 * 1024 * 1024;
const LOCK_TIMEOUT: Duration = Duration::from_secs(10);
const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(8);

struct IconHelper {
    child: Child,
    stdin: ChildStdin,
    stdout: ChildStdout,
}

impl IconHelper {
    async fn spawn(dex: &Path) -> io::Result<Self> {
        let mut cmd = Command::new(HELPER_BIN);
        cmd.arg("/system/bin").arg(HELPER_CLASS);
        cmd.env("CLASSPATH", dex);
        cmd.stdin(Stdio::piped());
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::null());
        cmd.kill_on_drop(true);
        let mut child = cmd.spawn()?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("icon helper stdin unavailable"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("icon helper stdout unavailable"))?;
        Ok(Self { child, stdin, stdout })
    }

    async fn request(&mut self, pkg: &str) -> io::Result<Option<Vec<u8>>> {
        let len = u32::try_from(pkg.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "package name too long"))?;
        self.stdin.write_all(&len.to_be_bytes()).await?;
        self.stdin.write_all(pkg.as_bytes()).await?;
        self.stdin.flush().await?;

        let mut header = [0u8; 4];
        self.stdout.read_exact(&mut header).await?;
        let len = u32::from_be_bytes(header) as usize;
        if len == 0 {
            return Ok(None);
        }
        if len > MAX_ICON_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "icon helper response too large",
            ));
        }
        let mut bytes = vec![0u8; len];
        self.stdout.read_exact(&mut bytes).await?;
        if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "icon helper returned non-PNG data",
            ));
        }
        Ok(Some(bytes))
    }

    async fn stop(mut self) {
        let _ = self.child.kill().await;
    }
}

static HELPER: OnceLock<tokio::sync::Mutex<Option<IconHelper>>> = OnceLock::new();

fn ensure_dex_file() -> io::Result<PathBuf> {
    let dir = crate::config::data_dir();
    let path = dir.join(DEX_NAME);
    if std::fs::read(&path).is_ok_and(|bytes| bytes == HELPER_DEX) {
        return Ok(path);
    }
    std::fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!("{}.{}.tmp", DEX_NAME, std::process::id()));
    std::fs::write(&tmp, HELPER_DEX)?;
    if let Err(e) = std::fs::rename(&tmp, &path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(path)
}

/// Resolve a package's real launcher icon via PackageManager as a PNG (192x192).
/// Returns `None` when the helper is unavailable or the package has no icon.
pub async fn get_icon_png(pkg: &str) -> Option<Vec<u8>> {
    if pkg.is_empty() || pkg.len() > MAX_PKG_LEN {
        return None;
    }
    let mutex = HELPER.get_or_init(|| tokio::sync::Mutex::new(None));
    let Ok(mut guard) = tokio::time::timeout(LOCK_TIMEOUT, mutex.lock()).await else {
        eprintln!("[icon] timed out waiting for icon helper");
        return None;
    };

    // First attempt may fail if a previously idle helper died; restart once.
    for attempt in 0..2 {
        if guard.is_none() {
            let dex = match ensure_dex_file() {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("[icon] failed to stage helper dex: {}", e);
                    return None;
                }
            };
            match IconHelper::spawn(&dex).await {
                Ok(helper) => *guard = Some(helper),
                Err(e) => {
                    eprintln!("[icon] failed to start helper: {}", e);
                    return None;
                }
            }
        }

        let result = {
            let helper = guard.as_mut()?;
            tokio::time::timeout(EXCHANGE_TIMEOUT, helper.request(pkg)).await
        };
        match result {
            Ok(Ok(Some(bytes))) => return Some(bytes),
            Ok(Ok(None)) => return None,
            Ok(Err(e)) => {
                eprintln!("[icon] helper request failed (attempt {}): {}", attempt + 1, e);
                if let Some(helper) = guard.take() {
                    helper.stop().await;
                }
            }
            Err(_) => {
                eprintln!("[icon] helper timed out (attempt {})", attempt + 1);
                if let Some(helper) = guard.take() {
                    helper.stop().await;
                }
            }
        }
    }
    None
}
