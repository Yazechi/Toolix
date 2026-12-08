use futures_util::StreamExt;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::{ClientConfig, DigitallySignedStruct, SignatureScheme};
use rustls_pki_types::{CertificateDer, ServerName, UnixTime};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio_rustls::TlsConnector;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x08000000;

fn hide_window(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cmd;
    }
}

fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("Toolix/2.0 (Desktop Suite)")
        .timeout(Duration::from_secs(25))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))
}

// =========================================================================
// 1. CORS-FREE NATIVE NETWORK TOOLS
// =========================================================================

#[derive(Serialize)]
pub struct HttpHeadersResult {
    status: u16,
    status_text: String,
    final_url: String,
    elapsed_ms: u128,
    headers: Vec<(String, String)>,
    cors_headers: HashMap<String, String>,
}

#[tauri::command]
async fn native_http_headers(
    url: String,
    method: Option<String>,
) -> Result<HttpHeadersResult, String> {
    let target = if url.starts_with("http://") || url.starts_with("https://") {
        url
    } else {
        format!("https://{url}")
    };

    let client = http_client()?;
    let start = Instant::now();
    let m = method.unwrap_or_else(|| "GET".to_string()).to_uppercase();
    let req_method = reqwest::Method::from_bytes(m.as_bytes()).unwrap_or(reqwest::Method::GET);

    let res = client
        .request(req_method, &target)
        .header("Origin", "https://toolix.local")
        .send()
        .await
        .map_err(|e| format!("Request failed: {e}"))?;

    let elapsed_ms = start.elapsed().as_millis();
    let status = res.status().as_u16();
    let status_text = res.status().canonical_reason().unwrap_or("").to_string();
    let final_url = res.url().to_string();

    let mut headers = Vec::new();
    let mut cors_headers = HashMap::new();
    for (k, v) in res.headers().iter() {
        let key = k.as_str().to_string();
        let val = v.to_str().unwrap_or("<binary>").to_string();
        if key.to_lowercase().starts_with("access-control-") {
            cors_headers.insert(key.clone(), val.clone());
        }
        headers.push((key, val));
    }

    Ok(HttpHeadersResult {
        status,
        status_text,
        final_url,
        elapsed_ms,
        headers,
        cors_headers,
    })
}

#[tauri::command]
async fn native_ip_info(ip: Option<String>) -> Result<serde_json::Value, String> {
    let client = http_client()?;
    let target = ip.unwrap_or_default().trim().to_string();
    let url = if target.is_empty() {
        "https://ipwho.is/".to_string()
    } else {
        format!("https://ipwho.is/{target}")
    };
    let res = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("IP lookup failed: {e}"))?;
    res.json::<serde_json::Value>()
        .await
        .map_err(|e| format!("Invalid JSON: {e}"))
}

#[tauri::command]
async fn native_dns_lookup(
    domain: String,
    record_type: Option<String>,
) -> Result<serde_json::Value, String> {
    let client = http_client()?;
    let rtype = record_type.unwrap_or_else(|| "A".to_string());
    let url = format!(
        "https://cloudflare-dns.com/dns-query?name={}&type={}",
        domain.trim(),
        rtype.trim()
    );
    let res = client
        .get(&url)
        .header("Accept", "application/dns-json")
        .send()
        .await
        .map_err(|e| format!("DNS query failed: {e}"))?;
    res.json::<serde_json::Value>()
        .await
        .map_err(|e| format!("Invalid DNS JSON: {e}"))
}

#[tauri::command]
async fn native_whois(domain: String) -> Result<String, String> {
    let clean = domain
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("")
        .to_string();
    if clean.is_empty() {
        return Err("Please enter a valid domain".into());
    }

    // Try RDAP first (structured & fast), fallback to raw TCP WHOIS port 43
    let client = http_client()?;
    if let Ok(res) = client
        .get(format!("https://rdap.org/domain/{clean}"))
        .header("Accept", "application/rdap+json")
        .send()
        .await
    {
        if res.status().is_success() {
            if let Ok(json) = res.json::<serde_json::Value>().await {
                return serde_json::to_string_pretty(&json).map_err(|e| e.to_string());
            }
        }
    }

    // Raw WHOIS TCP port 43 via whois.iana.org
    let mut stream = tokio::time::timeout(
        Duration::from_secs(8),
        TcpStream::connect("whois.iana.org:43"),
    )
    .await
    .map_err(|_| "WHOIS connection timed out".to_string())?
    .map_err(|e| format!("WHOIS connect error: {e}"))?;

    stream
        .write_all(format!("{clean}\r\n").as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf).await.map_err(|e| e.to_string())?;

    // Follow referral server if present
    if let Some(refer_line) = buf.lines().find(|l| l.to_lowercase().starts_with("refer:")) {
        let server = refer_line.split(':').nth(1).unwrap_or("").trim();
        if !server.is_empty() {
            if let Ok(Ok(mut s2)) = tokio::time::timeout(
                Duration::from_secs(8),
                TcpStream::connect(format!("{server}:43")),
            )
            .await
            {
                let _ = s2.write_all(format!("{clean}\r\n").as_bytes()).await;
                let mut buf2 = String::new();
                if s2.read_to_string(&mut buf2).await.is_ok() && !buf2.trim().is_empty() {
                    return Ok(buf2);
                }
            }
        }
    }
    Ok(buf)
}

#[derive(Debug)]
struct CertCaptureVerifier {
    captured: Arc<Mutex<Option<Vec<u8>>>>,
}

impl ServerCertVerifier for CertCaptureVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        if let Ok(mut guard) = self.captured.lock() {
            *guard = Some(end_entity.as_ref().to_vec());
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![
            SignatureScheme::RSA_PKCS1_SHA256,
            SignatureScheme::RSA_PKCS1_SHA384,
            SignatureScheme::RSA_PKCS1_SHA512,
            SignatureScheme::ECDSA_NISTP256_SHA256,
            SignatureScheme::ECDSA_NISTP384_SHA384,
            SignatureScheme::ECDSA_NISTP521_SHA512,
            SignatureScheme::RSA_PSS_SHA256,
            SignatureScheme::RSA_PSS_SHA384,
            SignatureScheme::RSA_PSS_SHA512,
            SignatureScheme::ED25519,
        ]
    }
}

#[derive(Serialize)]
pub struct SslCheckResult {
    host: String,
    port: u16,
    subject: String,
    issuer: String,
    valid_from: String,
    valid_to: String,
    is_valid_now: bool,
    serial_hex: String,
}

#[tauri::command]
async fn native_ssl_check(host: String, port: Option<u16>) -> Result<SslCheckResult, String> {
    let clean = host
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_string();
    let p = port.unwrap_or(443);

    let captured = Arc::new(Mutex::new(None));
    let verifier = Arc::new(CertCaptureVerifier {
        captured: captured.clone(),
    });

    let config = ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|e| format!("TLS config error: {e}"))?
    .dangerous()
    .with_custom_certificate_verifier(verifier)
    .with_no_client_auth();

    let connector = TlsConnector::from(Arc::new(config));
    let tcp = tokio::time::timeout(
        Duration::from_secs(8),
        TcpStream::connect(format!("{clean}:{p}")),
    )
    .await
    .map_err(|_| "TLS connection timed out".to_string())?
    .map_err(|e| format!("TCP connect failed: {e}"))?;

    let server_name =
        ServerName::try_from(clean.clone()).map_err(|_| "Invalid hostname for TLS".to_string())?;
    let _tls = tokio::time::timeout(Duration::from_secs(8), connector.connect(server_name, tcp))
        .await
        .map_err(|_| "TLS handshake timed out".to_string())?
        .map_err(|e| format!("TLS handshake failed: {e}"))?;

    let der = captured
        .lock()
        .map_err(|_| "Lock error".to_string())?
        .clone()
        .ok_or_else(|| "No peer certificate received".to_string())?;

    let (_, cert) = x509_parser::parse_x509_certificate(&der)
        .map_err(|e| format!("Certificate parse error: {e}"))?;

    Ok(SslCheckResult {
        host: clean,
        port: p,
        subject: cert.subject().to_string(),
        issuer: cert.issuer().to_string(),
        valid_from: cert
            .validity()
            .not_before
            .to_rfc2822()
            .unwrap_or_else(|_| cert.validity().not_before.to_string()),
        valid_to: cert
            .validity()
            .not_after
            .to_rfc2822()
            .unwrap_or_else(|_| cert.validity().not_after.to_string()),
        is_valid_now: cert.validity().is_valid(),
        serial_hex: cert.serial.to_str_radix(16),
    })
}

#[derive(Serialize)]
pub struct PortScanResult {
    port: u16,
    open: bool,
    latency_ms: u128,
}

#[tauri::command]
async fn native_port_scan(
    host: String,
    ports: Vec<u16>,
    timeout_ms: Option<u64>,
) -> Result<Vec<PortScanResult>, String> {
    let clean = host
        .trim()
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("")
        .to_string();
    let t_ms = timeout_ms.unwrap_or(1500);

    let mut handles = Vec::new();
    for port in ports.into_iter().take(64) {
        let h = clean.clone();
        handles.push(tokio::spawn(async move {
            let start = Instant::now();
            let res = tokio::time::timeout(
                Duration::from_millis(t_ms),
                TcpStream::connect(format!("{h}:{port}")),
            )
            .await;
            let open = matches!(res, Ok(Ok(_)));
            PortScanResult {
                port,
                open,
                latency_ms: start.elapsed().as_millis(),
            }
        }));
    }

    let mut out = Vec::new();
    for handle in handles {
        if let Ok(r) = handle.await {
            out.push(r);
        }
    }
    out.sort_by_key(|r| r.port);
    Ok(out)
}

// =========================================================================
// 2. AUTO-DOWNLOADING YT-DLP & FFMPEG + UNIVERSAL MEDIA DOWNLOADER
// =========================================================================

fn bin_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_local_data_dir()
        .map_err(|e| format!("App data dir error: {e}"))?
        .join("bin");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed creating bin dir: {e}"))?;
    Ok(dir)
}

fn ytdlp_path(app: &AppHandle) -> Result<PathBuf, String> {
    let name = if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else {
        "yt-dlp"
    };
    Ok(bin_dir(app)?.join(name))
}

fn ffmpeg_path(app: &AppHandle) -> Result<PathBuf, String> {
    let name = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };
    Ok(bin_dir(app)?.join(name))
}

fn mark_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = fs::metadata(path) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = fs::set_permissions(path, perms);
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

#[derive(Serialize, Clone)]
pub struct MediaDepsStatus {
    ytdlp_installed: bool,
    ffmpeg_installed: bool,
    ytdlp_path: String,
    ffmpeg_path: String,
    downloads_dir: String,
}

#[derive(Serialize, Clone)]
struct ProgressPayload {
    stage: String,
    percent: f64,
    message: String,
}

#[tauri::command]
async fn media_check_deps(app: AppHandle) -> Result<MediaDepsStatus, String> {
    let yt = ytdlp_path(&app)?;
    let ff = ffmpeg_path(&app)?;
    let dl = app
        .path()
        .download_dir()
        .unwrap_or_else(|_| bin_dir(&app).unwrap_or_default());

    Ok(MediaDepsStatus {
        ytdlp_installed: yt.exists(),
        ffmpeg_installed: ff.exists(),
        ytdlp_path: yt.to_string_lossy().to_string(),
        ffmpeg_path: ff.to_string_lossy().to_string(),
        downloads_dir: dl.to_string_lossy().to_string(),
    })
}

async fn download_file_with_progress(
    app: &AppHandle,
    url: &str,
    dest: &Path,
    stage: &str,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .user_agent("Toolix/2.0")
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|e| e.to_string())?;

    let res = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Download failed ({url}): {e}"))?;
    if !res.status().is_success() {
        return Err(format!("Download HTTP error {}: {url}", res.status()));
    }

    let total = res.content_length().unwrap_or(0);
    let mut downloaded: u64 = 0;
    let mut file = File::create(dest).map_err(|e| format!("File create error: {e}"))?;
    let mut stream = res.bytes_stream();
    let mut last_emit = Instant::now();

    while let Some(chunk) = stream.next().await {
        let data = chunk.map_err(|e| format!("Stream error: {e}"))?;
        file.write_all(&data).map_err(|e| format!("Write error: {e}"))?;
        downloaded += data.len() as u64;
        if last_emit.elapsed() >= Duration::from_millis(120) {
            let pct = if total > 0 {
                (downloaded as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            let _ = app.emit(
                "media-setup-progress",
                ProgressPayload {
                    stage: stage.to_string(),
                    percent: pct,
                    message: format!(
                        "Downloading {stage}... {:.1} MB{}",
                        downloaded as f64 / 1_048_576.0,
                        if total > 0 {
                            format!(" / {:.1} MB", total as f64 / 1_048_576.0)
                        } else {
                            String::new()
                        }
                    ),
                },
            );
            last_emit = Instant::now();
        }
    }
    Ok(())
}

#[tauri::command]
async fn media_ensure_deps(app: AppHandle) -> Result<MediaDepsStatus, String> {
    let bdir = bin_dir(&app)?;
    let yt = ytdlp_path(&app)?;
    let ff = ffmpeg_path(&app)?;

    // 1. Download yt-dlp if missing
    if !yt.exists() {
        let yt_url = if cfg!(target_os = "windows") {
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe"
        } else if cfg!(target_os = "macos") {
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_macos"
        } else {
            "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_linux"
        };
        let tmp = bdir.join("yt-dlp.download");
        download_file_with_progress(&app, yt_url, &tmp, "yt-dlp").await?;
        fs::rename(&tmp, &yt).map_err(|e| format!("Rename yt-dlp failed: {e}"))?;
        mark_executable(&yt);
    }

    // 2. Download ffmpeg if missing
    if !ff.exists() {
        if cfg!(target_os = "windows") {
            let archive_path = bdir.join("ffmpeg.zip");
            download_file_with_progress(
                &app,
                "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
                &archive_path,
                "ffmpeg",
            )
            .await?;
            let _ = app.emit(
                "media-setup-progress",
                ProgressPayload {
                    stage: "ffmpeg".into(),
                    percent: 98.0,
                    message: "Extracting ffmpeg.exe & ffprobe.exe...".into(),
                },
            );
            let f = File::open(&archive_path).map_err(|e| e.to_string())?;
            let mut archive = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
            for i in 0..archive.len() {
                let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
                let name = entry.name().to_string();
                if name.ends_with("/bin/ffmpeg.exe") || name.ends_with("/bin/ffprobe.exe") {
                    let fname = Path::new(&name).file_name().unwrap();
                    let mut out = File::create(bdir.join(fname)).map_err(|e| e.to_string())?;
                    std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
                }
            }
            let _ = fs::remove_file(&archive_path);
        } else if cfg!(target_os = "macos") {
            let archive_path = bdir.join("ffmpeg.zip");
            download_file_with_progress(
                &app,
                "https://evermeet.cx/ffmpeg/getrelease/zip",
                &archive_path,
                "ffmpeg",
            )
            .await?;
            let f = File::open(&archive_path).map_err(|e| e.to_string())?;
            let mut archive = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
            for i in 0..archive.len() {
                let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
                if entry.name().ends_with("ffmpeg") {
                    let mut out = File::create(&ff).map_err(|e| e.to_string())?;
                    std::io::copy(&mut entry, &mut out).map_err(|e| e.to_string())?;
                    mark_executable(&ff);
                }
            }
            let _ = fs::remove_file(&archive_path);
        } else {
            let archive_path = bdir.join("ffmpeg.tar.xz");
            download_file_with_progress(
                &app,
                "https://github.com/yt-dlp/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-linux64-gpl.tar.xz",
                &archive_path,
                "ffmpeg",
            )
            .await?;
            let f = File::open(&archive_path).map_err(|e| e.to_string())?;
            let dec = xz2::read::XzDecoder::new(f);
            let mut archive = tar::Archive::new(dec);
            for entry_res in archive.entries().map_err(|e| e.to_string())? {
                let mut entry = entry_res.map_err(|e| e.to_string())?;
                let p = entry.path().map_err(|e| e.to_string())?.to_path_buf();
                let s = p.to_string_lossy();
                if s.ends_with("/bin/ffmpeg") || s.ends_with("/bin/ffprobe") {
                    let fname = p.file_name().unwrap();
                    let dest = bdir.join(fname);
                    entry.unpack(&dest).map_err(|e| e.to_string())?;
                    mark_executable(&dest);
                }
            }
            let _ = fs::remove_file(&archive_path);
        }
    }

    let _ = app.emit(
        "media-setup-progress",
        ProgressPayload {
            stage: "done".into(),
            percent: 100.0,
            message: "yt-dlp & ffmpeg ready!".into(),
        },
    );

    media_check_deps(app).await
}

#[tauri::command]
async fn media_update_ytdlp(app: AppHandle) -> Result<String, String> {
    let yt = ytdlp_path(&app)?;
    if !yt.exists() {
        media_ensure_deps(app.clone()).await?;
    }
    let mut cmd = Command::new(&yt);
    cmd.arg("-U");
    hide_window(&mut cmd);
    let out = cmd.output().await.map_err(|e| e.to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    Ok(format!("{stdout}{stderr}").trim().to_string())
}

#[derive(Serialize, Deserialize)]
pub struct MediaInfo {
    title: String,
    uploader: String,
    extractor: String,
    duration: f64,
    thumbnail: String,
    webpage_url: String,
}

#[tauri::command]
async fn media_fetch_info(
    app: AppHandle,
    url: String,
    browser_cookies: Option<String>,
) -> Result<MediaInfo, String> {
    let status = media_ensure_deps(app.clone()).await?;
    let mut cmd = Command::new(&status.ytdlp_path);
    cmd.args(["--dump-json", "--no-playlist", "--no-warnings"]);
    if let Some(browser) = browser_cookies.filter(|b| !b.is_empty() && b != "none") {
        cmd.args(["--cookies-from-browser", &browser]);
    }
    cmd.arg(&url);
    hide_window(&mut cmd);

    let out = cmd.output().await.map_err(|e| format!("yt-dlp error: {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("yt-dlp failed: {}", err.trim()));
    }
    let json: serde_json::Value =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("JSON parse error: {e}"))?;
    Ok(MediaInfo {
        title: json["title"].as_str().unwrap_or("Untitled Media").to_string(),
        uploader: json["uploader"]
            .as_str()
            .or_else(|| json["channel"].as_str())
            .unwrap_or("Unknown")
            .to_string(),
        extractor: json["extractor_key"]
            .as_str()
            .or_else(|| json["extractor"].as_str())
            .unwrap_or("Web")
            .to_string(),
        duration: json["duration"].as_f64().unwrap_or(0.0),
        thumbnail: json["thumbnail"].as_str().unwrap_or("").to_string(),
        webpage_url: json["webpage_url"].as_str().unwrap_or(&url).to_string(),
    })
}

#[tauri::command]
async fn media_download(
    app: AppHandle,
    url: String,
    format: String,
    quality: String,
    browser_cookies: Option<String>,
) -> Result<String, String> {
    let status = media_ensure_deps(app.clone()).await?;
    let bdir = bin_dir(&app)?;
    let dl_dir = app
        .path()
        .download_dir()
        .map_err(|e| format!("Cannot locate Downloads folder: {e}"))?;
    fs::create_dir_all(&dl_dir).ok();

    let out_template = dl_dir
        .join("%(title).120s [%(id)s].%(ext)s")
        .to_string_lossy()
        .to_string();

    let mut cmd = Command::new(&status.ytdlp_path);
    cmd.arg("--newline")
        .arg("--no-playlist")
        .arg("--ffmpeg-location")
        .arg(bdir.to_string_lossy().to_string())
        .arg("-o")
        .arg(&out_template);

    if let Some(browser) = browser_cookies.filter(|b| !b.is_empty() && b != "none") {
        cmd.args(["--cookies-from-browser", &browser]);
    }

    match format.as_str() {
        "mp3" | "m4a" | "wav" | "opus" => {
            cmd.args(["-x", "--audio-format", &format, "--audio-quality", "0"]);
        }
        _ => {
            let f_spec = match quality.as_str() {
                "2160" => "bestvideo[height<=2160]+bestaudio/best[height<=2160]/best",
                "1440" => "bestvideo[height<=1440]+bestaudio/best[height<=1440]/best",
                "1080" => "bestvideo[height<=1080]+bestaudio/best[height<=1080]/best",
                "720" => "bestvideo[height<=720]+bestaudio/best[height<=720]/best",
                "480" => "bestvideo[height<=480]+bestaudio/best[height<=480]/best",
                _ => "bestvideo+bestaudio/best",
            };
            cmd.args(["-f", f_spec, "--merge-output-format", "mp4"]);
        }
    }

    cmd.arg(&url)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    hide_window(&mut cmd);

    let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn yt-dlp: {e}"))?;
    let stdout = child.stdout.take().ok_or("Missing stdout")?;
    let stderr = child.stderr.take().ok_or("Missing stderr")?;

    let app_clone = app.clone();
    let stdout_task = tokio::spawn(async move {
        let mut reader = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            let _ = app_clone.emit("media-dl-log", line);
        }
    });

    let app_clone2 = app.clone();
    let stderr_task = tokio::spawn(async move {
        let mut reader = BufReader::new(stderr).lines();
        let mut errs = Vec::new();
        while let Ok(Some(line)) = reader.next_line().await {
            let _ = app_clone2.emit("media-dl-log", line.clone());
            errs.push(line);
        }
        errs.join("\n")
    });

    let exit = child.wait().await.map_err(|e| e.to_string())?;
    let _ = stdout_task.await;
    let err_log = stderr_task.await.unwrap_or_default();

    if !exit.success() {
        return Err(format!("Download failed:\n{}", err_log.trim()));
    }

    Ok(dl_dir.to_string_lossy().to_string())
}

#[tauri::command]
async fn open_downloads_folder(app: AppHandle) -> Result<(), String> {
    let dl_dir = app
        .path()
        .download_dir()
        .map_err(|e| format!("Downloads dir error: {e}"))?;
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(&dl_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&dl_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&dl_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            native_http_headers,
            native_ip_info,
            native_dns_lookup,
            native_whois,
            native_ssl_check,
            native_port_scan,
            media_check_deps,
            media_ensure_deps,
            media_update_ytdlp,
            media_fetch_info,
            media_download,
            open_downloads_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running Toolix");
}
