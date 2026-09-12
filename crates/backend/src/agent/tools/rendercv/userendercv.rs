use std::fmt::Display;

// Now we get full resume, then use rendercv to generate specify format resume
use rig::tool::Tool;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::agent::{models::resume::Resume, tools::rendercv::schema::validate_cv_yaml};
#[derive(Debug, Serialize, Deserialize)]
pub struct RenderCV;

#[derive(Serialize, Deserialize)]

pub enum RenderCVArgs {
    // Got Resume from LLM, then write to file
    Write(Resume),
    // Yaml
    Lint(Value),
    // Yaml -> PDF/PNG/...
    Render(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub enum RenderCVOutput {
    Write(String),
    Lint(String),
    Render(String),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RenderCVError;

impl Display for RenderCVError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RenderCVError")
    }
}

impl std::error::Error for RenderCVError {}

impl Tool for RenderCV {
    const NAME: &'static str = "rendercv";

    type Args = RenderCVArgs;
    type Output = RenderCVOutput;
    type Error = RenderCVError;

    fn description(&self) -> String {
        "A tool to render a resume into a specified format.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({})
    }

    async fn call(
        &self,
        context: &mut rig::prelude::ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        Ok(match args {
            // Call subagent to write resume to vfs? use skills.sh/rendercv to write
            RenderCVArgs::Write(resume) => todo!(),
            RenderCVArgs::Lint(value) => RenderCVOutput::Lint(match validate_cv_yaml(&value) {
                Ok(_) => "OK".to_string(),
                Err(err) => format!("Invalid YAML: {}", err),
            }),
            RenderCVArgs::Render(_) => todo!(),
        })
    }
}
