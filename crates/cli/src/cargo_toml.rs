use std::println;

use crate::constants::GITHUB_REPO_URL;

pub fn update_dependency_if_exists(cargo_toml: &mut String) -> anyhow::Result<()> {
    let mut updated_content = cargo_toml
        .lines()
        .map(|line| {
            if line.contains("syntest") {
                format!("syntest = {{ git = \"{}\" }}", GITHUB_REPO_URL).to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<String>>()
        .join("\n");

    updated_content.push_str("\n");

    *cargo_toml = updated_content;

    Ok(())
}

pub fn add_lib(cargo_toml: &mut String) -> anyhow::Result<()> {
    let mut is_package: bool = false;
    let mut lib_exists: bool = false;

    let mut updated_content = cargo_toml
        .lines()
        .map(|line| {
            if line.contains("[package]") {
                is_package = true;
            }
            if line.contains("[lib]") {
                lib_exists = true;
                format!("[lib]\ndoctest = false\ntest = false").to_string()
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<String>>()
        .join("\n");

    if!lib_exists {
        updated_content.push_str("\n\n[lib]\ndoctest = false\ntest = false\n");
    } 

    if is_package {
        *cargo_toml = updated_content;
    }  else {
        println!("No edits to package config made.")
    } 

    Ok(())
}

pub fn add_workspace_member(workspace_cargo_toml: &mut String, challenge: &str) -> anyhow::Result<()> {
    let mut is_workspace: bool = false;
    let mut member_preexists: bool  = false;
    //let pattern = format!("name = \"{}\"", &challenge);

    let cargo_toml_content = workspace_cargo_toml
        .lines()
        .map_while(|line| {
            if line.contains("[workspace]") {
                is_workspace = true;
            }

            if line.contains(&challenge) {
                member_preexists = true;
                //Some(line.to_string())
                println!("challenge already listed as workspace member.");
                None
            } else if line.ends_with("\"") && !line.contains("=") {
                Some(format!("{},", line.to_string()).to_string())
            }
            else if line.starts_with("]") && !member_preexists {
                Some(format!("\t\"{}\"\n]", challenge).to_string())
            } else {
                Some(line.to_string())
            }
        })
        .collect::<Vec<String>>()
        .join("\n");

    if !member_preexists && is_workspace {
        *workspace_cargo_toml = cargo_toml_content;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_update_dependency_if_exists() {
        let mut cargo_toml = r#"
[package]
name = "rustfinity"
version = "0.1.0"

[dependencies]
syntest = "1.0"
"#
        .to_string();

        // update existing dependency
        update_dependency_if_exists(&mut cargo_toml).unwrap();

        let expected = r#"
[package]
name = "rustfinity"
version = "0.1.0"

[dependencies]
syntest = { git = "https://www.github.com/dcodesdev/rustfinity.com" }
"#;

        assert_eq!(cargo_toml, expected);
    }
}
