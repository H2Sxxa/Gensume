// Output is RenderCV Yaml, After generate, should use LSP to check
// LSP:
// # yaml-language-server: $schema=https://raw.githubusercontent.com/rendercv/rendercv/refs/tags/v2.8/schema.json

use std::fmt::Display;

use rig::tool::Tool;
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
pub struct Resume;

#[derive(Debug)]
pub struct ResumeError;

impl Display for ResumeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("failed to generate resume")
    }
}
impl std::error::Error for ResumeError {}

impl Tool for Resume {
    const NAME: &'static str = "resume";

    type Args = ();

    type Output = String;

    type Error = ResumeError;

    fn description(&self) -> String {
        "A tool to generate a resume based on user input.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        todo!()
    }

    async fn call(
        &self,
        context: &mut rig::prelude::ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        todo!()
    }
}
