use crate::{cargo_toml::update_dependency_if_exists, cargo_toml::add_lib, cargo_toml::add_workspace_member, challenge::challenge_exists, constants::*};
use anyhow::bail;
use dload::Downloader;
use futures::future::join_all;
use std::{fs, io::ErrorKind, path::Path, println};

const FILES: [&'static str; 4] = [
    "description.md",
    "Cargo.toml",
    "src/starter.rs",
    "tests/tests.rs"
];

pub async fn get_challenge(challenge: &str) -> anyhow::Result<()> {
    if !challenge_exists(challenge).await? {
        println!("Challenge does not exist 🥺\n\nPlease make sure you've written the challenge name correctly.");
        return Ok(());
    }

    // Before the download, update the workspace Cargo.toml
    // (if exists), by adding the project to the member list   
    let workspace_file_path = format!("./Cargo.toml");
    let mut workspace_cargo_toml = match get_workspace_config(&workspace_file_path) {
        Ok(value) => value,
        Err(value) => return Err(value),
    };

    add_workspace_member(&mut workspace_cargo_toml, challenge)?;
    let _ = fs::write(&workspace_file_path, &workspace_cargo_toml);

    let project_path = Path::new(&challenge);
    if project_path.exists() {
        let is_empty = project_path.read_dir()?.next().is_none();
        if !is_empty {
            bail!(
                "Directory '{}' exists, did not download.",
                challenge
            );
        }
    }

    let futures: Vec<_> = FILES
        .iter()
        .map(|file| {
            let url = format!("{}/{}/{}", GITHUB_CHALLENGES_BASE_URL, challenge, file);
            let challenge_var = challenge.to_string();
            async move { download_file(&url, &challenge_var).await }
        })
        .collect();

    let results = join_all(futures).await;

    // After the download, update the Cargo.toml file
    // if syntest was a dependency, update it's value to
    // https://github.com/dcodesdev/rustfinity.com
    let file_path = format!("{}/Cargo.toml", challenge);
    let mut cargo_toml = fs::read_to_string(&file_path)?;
    add_lib(&mut cargo_toml)?;
    update_dependency_if_exists(&mut cargo_toml)?;
    let _ = fs::write(&file_path, &cargo_toml);

    // Check all results are successful
    if results.iter().all(Result::is_ok) {
        println!("Challenge Cargo.toml path is: {}", file_path);
        println!("Workspace Cargo.toml path is: {}", workspace_file_path);
        println!("Challenge downloaded 🥳");
        println!();
        println!("To submit your challenge, run:"); 
        println!("rustfinity submit {}", challenge);
    } else {
        println!("One or more files failed to download");
    }

    Ok(())
}

async fn download_file(url: &str, challenge: &str) -> anyhow::Result<Downloader> {
    let is_src = url.contains("/src/");
    let is_test = url.contains("/tests/");

    let output_dir = if is_src {
        format!("{}/src", challenge).to_string()
    } else if is_test {
        format!("{}/tests", challenge).to_string()
    } else {
        challenge.to_string()
    };

    let file_name = url
        .split("/")
        .last()
        .ok_or(anyhow::anyhow!("Failed to get file name"))?;

    let dl = Downloader::new();

    let file_name = if file_name == "starter.rs" {
        "lib.rs"
    } else {
        file_name
    };

    dl.set_output_dir(&output_dir)
        .file_name(file_name)
        .download(url)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to download file: {}", e))
}

fn get_workspace_config(workspace_file_path: &str) -> Result<String, anyhow::Error> {
    let workspace_cargo_toml = match fs::read_to_string(workspace_file_path) {
        Ok(contents) => contents,
        Err(error) => { 
            match error.kind() {
                ErrorKind::NotFound => {
                    println!("Workspace root '{}' could not be found.", workspace_file_path);     
                }
                ErrorKind::PermissionDenied => {
                    println!("Permission denied reading '{}'.", workspace_file_path);
                }
                _ => {
                    println!("While reading '{}', an unexpected error occurred: {}", workspace_file_path, error);
                }    
            } 
            return Err(anyhow::Error::new(error)); 
        }   
    };
    Ok(workspace_cargo_toml)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;
    use tempfile::tempdir;

    mod download {
        const CHALLENGES: [&'static str; 7] = [
            "printing-hello-world",
            "character-counting-string",
            "mathematical-operations",
            "fizz-buzz",
            "fibonacci",
            "the-from-trait",
            "animal-sanctuary-registry",
        ];

        use super::*;
        use std::{env, fs, path::Path};

        #[tokio::test]
        #[serial]
        async fn test_downloads_challenge() {
            // rm temp dir if exists
            let temp_dir = tempdir().expect("Failed to create temp dir");
            let temp_path = temp_dir.path();
            env::set_current_dir(&temp_path).ok();

            let test_challenge = |challenge: String| async move {
                get_challenge(&challenge)
                    .await
                    .expect("Failed to download challenge");

                let paths_to_exist = [
                    "description.md",
                    "Cargo.toml",
                    "src/lib.rs",
                    "tests/tests.rs",
                    "../Cargo.toml" //workspace config
                ];

                for file in paths_to_exist.iter() {
                    let path = Path::new(&challenge).join(file);
                    assert!(path.exists(), "File does not exist: {:?}", path);

                    // all files shouldn't have the content "404: Not Found"
                    let contents = fs::read_to_string(&path).unwrap();
                    assert!(!contents.contains("404: Not Found"));
                }


            };

            let handles = CHALLENGES
                .iter()
                .map(|c| tokio::spawn(test_challenge(c.to_string())))
                .collect::<Vec<_>>();

            futures::future::join_all(handles).await;
        }
    }

    mod download_file {
        use super::*;
        use std::{env, fs, path::Path};

        #[tokio::test]
        #[serial]
        async fn test_downloads_file() {
            let temp_dir = tempdir().expect("Failed to create temp dir");
            let temp_path = temp_dir.path();
            env::set_current_dir(&temp_path).ok();

            let challenge = "printing-hello-world";
            let url = format!(
                "{}/{}/description.md",
                GITHUB_CHALLENGES_BASE_URL, challenge
            );

            let result = download_file(&url, challenge).await;

            assert!(result.is_ok());

            let path = format!("{}/description.md", challenge);
            assert!(Path::new(&path).exists());

            // read the contents of the file
            let contents = fs::read_to_string(&path).unwrap();

            // the file shouldn't have the content "404: Not Found"
            assert!(!contents.contains("404: Not Found"));
        }

        #[tokio::test]
        #[serial]
        async fn test_renames_starter() {
            let temp_dir = tempdir().expect("Failed to create temp dir");
            let temp_path = temp_dir.path();
            env::set_current_dir(&temp_path).ok();

            let challenge = "printing-hello-world";
            let url = format!(
                "{}/{}/src/starter.rs",
                GITHUB_CHALLENGES_BASE_URL, challenge
            );

            let result = download_file(&url, challenge).await;

            assert!(result.is_ok());

            let path = format!("{}/src/lib.rs", challenge);
            assert!(Path::new(&path).exists());

            // read the contents of the file
            let contents = fs::read_to_string(&path).unwrap();

            // the file shouldn't have the content "404: Not Found"
            assert!(!contents.contains("404: Not Found"));
        }
    }
}
