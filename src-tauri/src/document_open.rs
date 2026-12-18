use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    sync::Mutex,
};
use tauri::{AppHandle, Manager, State, ipc::Response};

pub const MAX_PDF_BYTES: u64 = 256 * 1024 * 1024;

pub fn read_pdf_into(file: File, output: &mut Vec<u8>) -> Result<(), &'static str> {
    const TOO_LARGE: &str = "PDF는 256 MiB까지 열 수 있습니다.";
    const READ_ERROR: &str = "PDF 파일을 읽을 수 없습니다.";
    let size = file.metadata().map_err(|_| READ_ERROR)?.len();
    if size > MAX_PDF_BYTES {
        return Err(TOO_LARGE);
    }
    output
        .try_reserve_exact(size as usize)
        .map_err(|_| READ_ERROR)?;
    let read = file
        .take(MAX_PDF_BYTES + 1)
        .read_to_end(output)
        .map_err(|_| READ_ERROR)?;
    if read as u64 > MAX_PDF_BYTES {
        return Err(TOO_LARGE);
    }
    Ok(())
}

#[derive(Default)]
pub struct SelectedPresentation(Mutex<Option<PathBuf>>);

fn document_response(
    path: &Path,
    direct: bool,
    selected: &SelectedPresentation,
) -> Result<Response, String> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("파일 이름을 읽을 수 없습니다.")?;
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let mut response = vec![0]; // Ordinary document. Presentation responses replace this byte.
    response.extend(name.as_bytes());
    response.push(0);
    match extension.as_str() {
        "ppt" | "pptx" => {
            #[cfg(windows)]
            {
                let (engine, bytes) = crate::powerpoint_conversion::open(path, &extension, direct)?;
                response[0] = engine as u8;
                response.extend(bytes);
                *selected
                    .0
                    .lock()
                    .map_err(|_| "최근 프레젠테이션을 기억하지 못했습니다.")? =
                    Some(path.to_owned());
            }
            #[cfg(not(windows))]
            return Err("PowerPoint 변환은 Windows PC용입니다.".into());
        }
        "pdf" if !direct => {
            read_pdf_into(
                File::open(path).map_err(|_| "PDF 파일을 읽을 수 없습니다.")?,
                &mut response,
            )?;
        }
        "hwp" | "hwpx" if !direct => {
            let file = File::open(path).map_err(|_| "문서 파일을 읽을 수 없습니다.")?;
            let limit: u64 = 64 * 1024 * 1024;
            let size = file
                .take(limit.saturating_add(1))
                .read_to_end(&mut response)
                .map_err(|_| "문서 파일을 읽을 수 없습니다.")?;
            if size as u64 > limit {
                return Err("한글 문서는 64 MB까지 열 수 있습니다.".into());
            }
        }
        _ => return Err("PDF, HWP, HWPX, PPT 또는 PPTX 문서를 선택해 주세요.".into()),
    }
    Ok(Response::new(response))
}

#[tauri::command]
pub async fn choose_document(app: AppHandle, direct: bool) -> Result<Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let kind = if direct { "hanshow-review" } else { "document" };
        match crate::notebook_files::dialog(&app, kind, None, "")? {
            Some(path) => document_response(
                Path::new(&path),
                direct,
                &app.state::<SelectedPresentation>(),
            ),
            None => Ok(Response::new(Vec::new())),
        }
    })
    .await
    .map_err(|_| "문서 열기 작업을 완료하지 못했습니다.")?
}

#[tauri::command]
pub fn open_presentation_in_hanshow(
    selected: State<'_, SelectedPresentation>,
) -> Result<(), String> {
    let path = selected
        .0
        .lock()
        .map_err(|_| "선택한 프레젠테이션을 찾을 수 없습니다.")?;
    let path = path
        .as_ref()
        .filter(|path| path.is_file())
        .ok_or("선택한 프레젠테이션 파일이 이동되었거나 없습니다.")?;
    #[cfg(windows)]
    return crate::powerpoint_conversion::launch_hanshow(path).map_err(String::from);
    #[cfg(not(windows))]
    return Err("한쇼 비교는 Windows PC용입니다.".into());
}

#[tauri::command]
pub async fn convert_presentation_in_hanshow(app: AppHandle) -> Result<Response, String> {
    let path = app
        .state::<SelectedPresentation>()
        .0
        .lock()
        .map_err(|_| "선택한 프레젠테이션을 찾을 수 없습니다.")?
        .clone()
        .ok_or("먼저 프레젠테이션을 선택해 주세요.")?;
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        return crate::powerpoint_conversion::hanshow_pdf(&path)
            .map(Response::new)
            .map_err(String::from);
        #[cfg(not(windows))]
        return Err("한쇼 변환은 Windows PC용입니다.".into());
    })
    .await
    .map_err(|_| "한쇼 변환 작업을 완료하지 못했습니다.")?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_limit_is_checked_before_allocating_the_payload() {
        let file = tempfile::tempfile().unwrap();
        file.set_len(MAX_PDF_BYTES + 1).unwrap();
        let mut packet = vec![0];
        assert!(read_pdf_into(file, &mut packet).is_err());
        assert_eq!(packet, [0]);
    }
}
