use anyhow::Result;
use base64::prelude::BASE64_STANDARD;
use base64::Engine;
use std::fs;
use std::path::Path;
use webbrowser;

pub async fn submit_challenge(dir: String) -> Result<()> {
    //let slug = dir::get_current_dir()?;
    let path = dir;
    let filename = "/src/lib.rs";
    let joined = format!("{}{}", path, filename);

    let lib_path = Path::new(&joined);
    let code = fs::read_to_string(lib_path)?;

    let base64_code = BASE64_STANDARD.encode(code);
    let encoded_code = urlencoding::encode(&base64_code);

    let url = format!(
        "https://www.rustfinity.com/practice/rust/challenges/{}/description?code={}",
        path, encoded_code
    );

    webbrowser::open(&url)?;

    Ok(())
}
