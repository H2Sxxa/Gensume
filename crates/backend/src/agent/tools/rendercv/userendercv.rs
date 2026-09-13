use std::fmt::Display;

// Now we get full resume, then use rendercv to generate specify format resume
use rig::{completion::Prompt, tool::Tool};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::agent::{
    models::resume::Resume,
    tools::rendercv::{render::SERVICE, schema::validate_cv_yaml},
};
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
        "Writing, linting, and rendering Resume in RenderCV format.".to_string()
    }

    fn parameters(&self) -> serde_json::Value {
        json!({})
    }

    async fn call(
        &self,
        _context: &mut rig::prelude::ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        Ok(match args {
            // TODO: Optimize the error handling
            RenderCVArgs::Write(resume) => {
                let subagent = match super::subagent::writing_rendercv_yaml_agent() {
                    Ok(agent) => agent,
                    Err(err) => return Err(RenderCVError),
                };
                return match subagent
                    .prompt(format!(
                        "Write the following resume in YAML format:\n{}",
                        serde_json::to_string(&resume)
                            .unwrap_or_else(|_| "Error serializing resume".into())
                    ))
                    .await
                {
                    Ok(output) => Ok(RenderCVOutput::Write(output)),
                    Err(err) => Err(RenderCVError),
                };
            }
            RenderCVArgs::Lint(value) => RenderCVOutput::Lint(match validate_cv_yaml(&value) {
                Ok(_) => "OK".to_string(),
                Err(err) => format!("Invalid YAML:\n{}", err),
            }),
            // TODO: Create VFS to render the resume into PDF/PNG/... formats
            // Should check settings of rendercv
            RenderCVArgs::Render(data) => RenderCVOutput::Render(SERVICE.render(data).await?),
        })
    }
}
