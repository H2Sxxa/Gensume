// Agent Workspace, JOB-identified storage for the agent to use for its operations.
use anyhow::{Context, Result};
use std::path::PathBuf;
use tempfile::{TempDir, tempdir_in};
use tokio::{sync::OnceCell, task::JoinSet};
pub struct Workspace {
    path: PathBuf,
}

static WORKSPACE: OnceCell<Workspace> = OnceCell::const_new();

impl Workspace {
    pub async fn init(path: PathBuf) -> Result<&'static Workspace> {
        // Clearup any existing job directories in the workspace.
        // Maynot need semaphore here, since this is only called once at the start of the agent.
        let js = JoinSet::new();
        let mut rd = tokio::fs::read_dir(path).await?;
        while let Some(entry) = rd.next_entry().await? {
            if entry.file_type().await?.is_dir()
                && entry.file_name().to_string_lossy().starts_with("job-")
            {
                js.spawn(async move {
                    tokio::fs::remove_dir_all(entry.path()).await?;
                });
            }
        }
        js.join_all().await;

        Ok(WORKSPACE.get_or_init(|| Workspace { path }).await)
    }

    pub fn alloc_job() -> Result<TempDir> {
        let path = WORKSPACE
            .get()
            .context("The workspace is not initialized")?
            .path
            .join(format!("job-{}", uuid::Uuid::new_v4()));
        let dir = tempdir_in(path)?;
        Ok(dir)
    }
}
