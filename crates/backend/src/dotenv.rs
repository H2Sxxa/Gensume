use std::{env::current_dir, path::PathBuf};

pub fn load_env() -> anyhow::Result<()> {
    let current = current_dir()?;
    let path: PathBuf;
    let mayenv = current.join(".env");
    if mayenv.exists() {
        path = mayenv;
    } else {
        path = current.join("crates").join("backend").join(".env");
    }
    println!("Loading .env file from {:?}", path);
    dotenvy::from_path(&path)?;

    let env = dotenvy::var("ENV").unwrap_or_else(|_| "development".to_string());
    dotenvy::from_path(path.with_file_name(format!(".env.{}", env)))?;

    Ok(())
}

pub fn host() -> String {
    dotenvy::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string())
}

pub fn port() -> String {
    dotenvy::var("PORT").unwrap_or_else(|_| "3000".to_string())
}
