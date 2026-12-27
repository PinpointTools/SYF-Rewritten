use reqwest::header::{ACCEPT, HeaderMap, HeaderValue, ORIGIN, REFERER, USER_AGENT};
use std::path::PathBuf;

const BROWSER_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/121.0.0.0 Safari/537.36";

#[derive(Clone, Debug)]
pub struct UploadRequest {
    pub provider: String,
    pub file_path: Option<PathBuf>,
    pub litterbox_expire: String,
}

fn default_headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(USER_AGENT, HeaderValue::from_static(BROWSER_USER_AGENT));
    headers.insert(ACCEPT, HeaderValue::from_static("*/*"));
    headers.insert(ORIGIN, HeaderValue::from_static("https://catbox.moe"));
    headers.insert(REFERER, HeaderValue::from_static("https://catbox.moe/"));
    headers
}

pub async fn upload_box(
    req: &UploadRequest,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let file_path = req.file_path.as_deref().ok_or("no file selected")?;

    let (endpoint, is_litterbox) = match req.provider.as_str() {
        "catbox" => ("https://catbox.moe/user/api.php", false),
        "litterbox" => (
            "https://litterbox.catbox.moe/resources/internals/api.php",
            true,
        ),
        other => return Err(format!("unsupported box provider: {other}").into()),
    };

    let mut form = reqwest::multipart::Form::new().text("reqtype", "fileupload");

    if is_litterbox {
        if req.litterbox_expire.is_empty() {
            return Err("litterbox expiry is not set".into());
        }
        form = form.text("time", req.litterbox_expire.clone());
    }

    form = form.file("fileToUpload", file_path).await?;

    let response = reqwest::Client::new()
        .post(endpoint)
        .headers(default_headers())
        .multipart(form)
        .send()
        .await?;

    let status = response.status();
    let body = response.text().await?;
    let trimmed = body.trim();

    if !status.is_success() {
        return Err(if trimmed.is_empty() {
            format!("Server Error: {status}").into()
        } else {
            format!("Server Error: {status} - {trimmed}").into()
        });
    }

    if trimmed.is_empty() {
        return Err("Server returned empty response.".into());
    }

    Ok(trimmed.to_owned())
}

pub async fn upload_buzzheavier(
    req: &UploadRequest,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let file_path = req.file_path.as_deref().ok_or("no file selected")?;
    let name = file_path
        .file_name()
        .ok_or("path has no filename")?
        .to_string_lossy();

    // `reqwest::Url` handles encoding spaces and special characters in the filename.
    let mut url = reqwest::Url::parse("https://w.buzzheavier.com")?;
    url.path_segments_mut()
        .map_err(|_| "invalid upload URL")?
        .push(&name);

    let bytes = tokio::fs::read(file_path).await?;

    let response = reqwest::Client::new()
        .put(url)
        .headers(default_headers())
        .body(bytes)
        .send()
        .await?;

    let status = response.status();
    let body = response.text().await?;

    if !status.is_success() {
        let trimmed = body.trim();
        return Err(if trimmed.is_empty() {
            format!("Server Error: {status}").into()
        } else {
            format!("Server Error: {status} - {trimmed}").into()
        });
    }

    let json: serde_json::Value = serde_json::from_str(&body)?;
    let file_id = json["data"]["id"]
        .as_str()
        .ok_or("Could not find file ID in response.")?;

    if file_id.is_empty() {
        return Err("Could not find file ID in response.".into());
    }

    Ok(format!("https://buzzheavier.com/{file_id}"))
}
