use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read},
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

const MAX_INPUT: u64 = 128 * 1024 * 1024;
const MAX_OUTPUT: u64 = 128 * 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(20);
const OPEN_FAILED: &str =
    "PowerPoint 문서를 PDF로 변환할 수 없습니다. PowerPoint에서 문서를 열고 PDF로 저장해 주세요.";
const PROTECTED: &str = "Windows에서 보호 표시가 있는 문서입니다. PowerPoint에서 문서를 열어 확인한 뒤 PDF로 저장해 주세요.";

// Reuse the last successful export during this app session.
struct CachedPresentation {
    path: PathBuf,
    digest: [u8; 32],
    pdf: Vec<u8>,
    engine: Engine,
}
static CACHE: Mutex<Option<CachedPresentation>> = Mutex::new(None);
static HANSHOW_EXPORT: Mutex<()> = Mutex::new(());

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    PowerPoint = 1,
    LibreOffice = 2,
    WebPpt = 3,
}

fn registry_string(root: windows_sys::Win32::System::Registry::HKEY, key: &str) -> Option<String> {
    use windows_sys::Win32::System::Registry::{
        RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RRF_SUBKEY_WOW6432KEY, RRF_SUBKEY_WOW6464KEY,
        RegGetValueW,
    };
    let key: Vec<u16> = key.encode_utf16().chain(Some(0)).collect();
    let mut value = vec![0u16; 32768];
    [RRF_SUBKEY_WOW6464KEY, RRF_SUBKEY_WOW6432KEY]
        .into_iter()
        .find_map(|view| {
            let mut length = (value.len() * 2) as u32;
            let code = unsafe {
                RegGetValueW(
                    root,
                    key.as_ptr(),
                    std::ptr::null(),
                    view | RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
                    std::ptr::null_mut(),
                    value.as_mut_ptr().cast(),
                    &mut length,
                )
            };
            if code != 0 {
                return None;
            }
            let end = value.iter().position(|unit| *unit == 0)?;
            String::from_utf16(&value[..end]).ok()
        })
}

fn installed_app(executable: &str, paths: &[&str]) -> Option<PathBuf> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    let key = format!("SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths\\{executable}");
    let registered = [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE]
        .into_iter()
        .filter_map(|root| registry_string(root, &key))
        .map(|path| PathBuf::from(path.trim_matches('"')));
    let standard = ["ProgramW6432", "ProgramFiles", "ProgramFiles(x86)"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .flat_map(|root| paths.iter().map(move |path| root.join(path)));
    registered.chain(standard).find(|path| {
        path.is_absolute()
            && path.is_file()
            && path
                .file_name()
                .is_some_and(|name| name.eq_ignore_ascii_case(executable))
    })
}

pub fn launch_hanshow(path: &Path) -> Result<(), &'static str> {
    let hancom = installed_app(
        "HShow.exe",
        &[
            "Hnc/Office 2024/HOffice130/Bin/HShow.exe",
            "Hnc/Office 2022/HOffice120/Bin/HShow.exe",
            "Hnc/Office 2020/HOffice110/Bin/HShow.exe",
        ],
    )
    .ok_or("설치된 한쇼를 찾지 못했습니다. 한쇼에서 저장한 PDF를 비교용으로 불러올 수 있습니다.")?;
    Command::new(hancom)
        .arg(path)
        .spawn()
        .map_err(|_| "한쇼를 실행하지 못했습니다.")?;
    Ok(())
}

fn verify_file_origin(path: &Path) -> Result<(), &'static str> {
    let mut zone_stream = OsString::from(path.as_os_str());
    zone_stream.push(":Zone.Identifier");
    match File::open(zone_stream) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        _ => Err(PROTECTED),
    }
}

fn read_source(path: &Path, extension: &str) -> Result<Vec<u8>, &'static str> {
    let mut source = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_INPUT + 1).read_to_end(&mut source))
        .map_err(|_| "PowerPoint 파일을 읽을 수 없습니다.")?;
    if source.len() as u64 > MAX_INPUT {
        return Err("PowerPoint 문서는 128 MB까지 열 수 있습니다.");
    }
    let signature = if extension == "ppt" {
        &b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1"[..]
    } else {
        &b"PK\x03\x04"[..]
    };
    if !source.starts_with(signature) {
        return Err("PowerPoint 파일 형식이 확장자와 일치하지 않거나 문서가 손상되었습니다.");
    }
    Ok(source)
}

pub fn open(path: &Path, extension: &str, direct: bool) -> Result<(Engine, Vec<u8>), &'static str> {
    let source = read_source(path, extension)?;
    // Protected/unknown-origin documents may be rendered as passive images in WebView.
    // Never forward them to unattended Office conversion or reuse a prior PDF.
    if direct || verify_file_origin(path).is_err() {
        return Ok((Engine::WebPpt, source));
    }
    let digest = Sha256::digest(&source).into();
    let mut cache = CACHE
        .try_lock()
        .map_err(|_| "다른 PowerPoint 문서를 변환 중입니다.")?;
    if let Some(entry) = cache.as_ref()
        && entry.path == path
        && entry.digest == digest
    {
        return Ok((entry.engine, entry.pdf.clone()));
    }
    let converted = if registry_string(
        windows_sys::Win32::System::Registry::HKEY_CLASSES_ROOT,
        "PowerPoint.Application\\CLSID",
    )
    .is_some()
    {
        match powerpoint_pdf(path) {
            Ok(pdf) => Some((Engine::PowerPoint, pdf)),
            Err(error) => {
                log::warn!("PowerPoint export: {error}");
                None
            }
        }
    } else {
        None
    };
    let converted = converted.or_else(|| {
        let soffice = installed_app("soffice.exe", &["LibreOffice/program/soffice.exe"])?;
        let console = soffice.with_extension("com");
        let launcher = if console.is_file() {
            &console
        } else {
            &soffice
        };
        match libreoffice_pdf(launcher, path) {
            Ok(pdf) => Some((Engine::LibreOffice, pdf)),
            Err(error) => {
                log::warn!("LibreOffice export: {error}");
                None
            }
        }
    });
    if let Some((engine, pdf)) = converted {
        *cache = Some(CachedPresentation {
            path: path.to_owned(),
            digest,
            pdf: pdf.clone(),
            engine,
        });
        Ok((engine, pdf))
    } else {
        Ok((Engine::WebPpt, source))
    }
}

fn powerpoint_pdf(path: &Path) -> Result<Vec<u8>, &'static str> {
    let temp = tempfile::tempdir().map_err(|_| "변환에 필요한 임시 폴더를 만들 수 없습니다.")?;
    let output = temp.path().join("slides.pdf");
    office_pdf(path, &output, include_str!("powerpoint_export.ps1"))
}

pub fn hanshow_pdf(path: &Path) -> Result<Vec<u8>, &'static str> {
    let _export = HANSHOW_EXPORT
        .try_lock()
        .map_err(|_| "한쇼에서 다른 문서를 변환 중입니다.")?;
    verify_file_origin(path).map_err(|_| "Windows 보호 표시를 확인할 수 없거나 보호된 파일입니다. 한쇼에서 직접 PDF로 저장해 주세요.")?;
    if registry_string(
        windows_sys::Win32::System::Registry::HKEY_CLASSES_ROOT,
        "HShow.Application\\CLSID",
    )
    .is_none()
    {
        return Err("이 PC에서 한쇼의 자동 PDF 변환을 사용할 수 없습니다.");
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !matches!(extension.as_str(), "ppt" | "pptx") {
        return Err("PPT 또는 PPTX 프레젠테이션을 선택해 주세요.");
    }
    let source = read_source(path, &extension)?;
    let temp = tempfile::tempdir().map_err(|_| "변환에 필요한 임시 폴더를 만들 수 없습니다.")?;
    let input = temp.path().join("slides").with_extension(extension);
    let output = temp.path().join("slides.pdf");
    fs::write(&input, source).map_err(|_| "한쇼에서 열 임시 문서를 만들 수 없습니다.")?;
    office_pdf(&input, &output, include_str!("hanshow_export.ps1")).map_err(|error| {
        log::warn!("Hancom Show PDF export: {error}");
        "한쇼 자동 PDF 변환을 완료하지 못했습니다. 한쇼에서 직접 PDF로 저장한 파일을 비교할 수 있습니다."
    })
}

fn office_pdf(path: &Path, output: &Path, script: &str) -> Result<Vec<u8>, &'static str> {
    let powershell = PathBuf::from(std::env::var_os("SystemRoot").ok_or(OPEN_FAILED)?)
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let mut command = Command::new(powershell);
    command
        .args(["-NoProfile", "-NonInteractive", "-Sta", "-Command", script])
        .env("CROWSHOW_PPT_SOURCE", path)
        .env("CROWSHOW_PPT_OUTPUT", &output)
        .current_dir(output.parent().ok_or(OPEN_FAILED)?);
    run_export(command, output)
}

fn libreoffice_pdf(soffice: &Path, path: &Path) -> Result<Vec<u8>, &'static str> {
    let temp = tempfile::tempdir().map_err(|_| "변환에 필요한 임시 폴더를 만들 수 없습니다.")?;
    let profile = temp.path().join("profile");
    fs::create_dir_all(profile.join("user")).map_err(|_| OPEN_FAILED)?;
    fs::write(profile.join("user/registrymodifications.xcu"),
        r#"<?xml version="1.0" encoding="UTF-8"?><oor:items xmlns:oor="http://openoffice.org/2001/registry"><item oor:path="/org.openoffice.Office.Common/Security/Scripting"><prop oor:name="MacroSecurityLevel" oor:op="fuse"><value>3</value></prop></item></oor:items>"#).map_err(|_| OPEN_FAILED)?;
    let profile_url = reqwest::Url::from_directory_path(&profile).map_err(|_| OPEN_FAILED)?;
    let output = temp
        .path()
        .join(path.file_name().ok_or(OPEN_FAILED)?)
        .with_extension("pdf");
    let mut command = Command::new(soffice);
    command
        .arg(format!("-env:UserInstallation={profile_url}"))
        .args([
            "--headless",
            "--nologo",
            "--nodefault",
            "--norestore",
            "--convert-to",
            "pdf:impress_pdf_Export",
            "--outdir",
        ])
        .arg(temp.path())
        .arg(path)
        .current_dir(temp.path());
    run_export(command, &output)
}

fn run_export(mut command: Command, output: &Path) -> Result<Vec<u8>, &'static str> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(0x0800_0000)
        .spawn()
        .map_err(|_| OPEN_FAILED)?;
    let deadline = Instant::now() + TIMEOUT;
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break Ok(()),
            Ok(Some(status)) if status.code() == Some(2) => {
                break Err("변환기를 시작할 수 없습니다.");
            }
            Ok(Some(_)) | Err(_) => break Err(OPEN_FAILED),
            Ok(None) if Instant::now() >= deadline => {
                break Err("변환 제한 시간을 초과했습니다.");
            }
            Ok(None) => thread::sleep(Duration::from_millis(75)),
        }
    };
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
        result?;
    }
    let mut pdf = Vec::new();
    File::open(output)
        .and_then(|file| file.take(MAX_OUTPUT + 1).read_to_end(&mut pdf))
        .map_err(|_| OPEN_FAILED)?;
    if pdf.len() as u64 > MAX_OUTPUT {
        return Err("변환한 PDF가 128 MB 제한을 초과했습니다.");
    }
    if !pdf.starts_with(b"%PDF-") {
        return Err(OPEN_FAILED);
    }
    Ok(pdf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_mismatched_file_before_launching_office() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("example.pptx");
        std::fs::write(&path, b"%PDF-1.7").unwrap();
        assert_eq!(
            open(&path, "pptx", false).unwrap_err(),
            "PowerPoint 파일 형식이 확장자와 일치하지 않거나 문서가 손상되었습니다."
        );
    }

    #[test]
    fn checks_windows_protection_before_conversion_or_cache_lookup() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("example.pptx");
        std::fs::write(&path, b"PK\x03\x04").unwrap();
        std::fs::write(
            directory.path().join("example.pptx:Zone.Identifier"),
            b"[ZoneTransfer]\r\nZoneId=3\r\n",
        )
        .unwrap();
        assert_eq!(verify_file_origin(&path).unwrap_err(), PROTECTED);
        assert_eq!(
            open(&path, "pptx", false).unwrap(),
            (Engine::WebPpt, b"PK\x03\x04".to_vec())
        );
    }
}
