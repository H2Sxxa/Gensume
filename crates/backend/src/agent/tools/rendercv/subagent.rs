use anyhow::Result;
use rig::prelude::*;
use rig::providers::openai;

// TODO: Use a flash model instead of this

pub fn writing_rendercv_yaml_agent() -> Result<Agent> {
    let client = openai::Client::from_env()?;
    let resume_agent = client
        .agent("gpt-5.6")
        .preamble(include_str!("write-rendercv-yaml.md"))
        .build();
    Ok(resume_agent)
}
