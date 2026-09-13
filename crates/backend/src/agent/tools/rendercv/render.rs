use std::sync::LazyLock;

use crate::agent::workspace::Workspace;
use anyhow::Result;
use tokio::sync::Semaphore;
pub struct RenderCVService {
    semaphore: Semaphore,
}
static SERVICE: LazyLock<RenderCVService> = LazyLock::new(|| RenderCVService::new());

impl RenderCVService {
    fn new() -> Self {
        Self {
            // TODO: Configure it!
            semaphore: Semaphore::new(4),
        }
    }

    async fn render(&self, data: String) -> Result<()> {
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

        Ok(())
    }
}
