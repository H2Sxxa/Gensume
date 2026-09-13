use std::sync::LazyLock;

use crate::agent::workspace::Workspace;
use anyhow::Result;
use tokio::sync::Semaphore;
pub struct RenderCVService {
    semaphore: Semaphore,
}
pub static SERVICE: LazyLock<RenderCVService> = LazyLock::new(|| RenderCVService::new());

impl RenderCVService {
    pub fn new() -> Self {
        Self {
            // TODO: Configure it!
            semaphore: Semaphore::new(4),
        }
    }

    pub async fn render(&self, data: String) -> Result<String> {
        let _permit = self.semaphore.acquire().await?;
        let root = Workspace::alloc_job()?;
        tokio::fs::write(root.path().join("cv.yaml"), data).await?;
        let output = tokio::process::Command::new("rendercv")
            .arg("render")
            .arg("cv.yaml")
            .arg("-o")
            .arg("output")
            .current_dir(root.path())
            .output()
            .await?;
        // TODO: Move To VFS and enable this
        root.disable_cleanup(true);


        Ok(format!(
            "stdout:\n {}\nstderr:\n {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}
