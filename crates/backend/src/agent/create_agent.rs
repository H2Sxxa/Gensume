use anyhow::Result;
use rig::providers::openai;
use rig::{AgentBuilder, prelude::*};

// providers
// https://www.rig.rs/docs/integrations/model_providers
// TODO: Read from dotenv file, or use a config file to store the API key

pub fn create_flash() -> Result<AgentBuilder> {
    let client = openai::Client::from_env()?;
    return Ok(client.agent("model"));
}

pub fn create() -> Result<AgentBuilder> {
    let client = openai::Client::from_env()?;
    return Ok(client.agent("model"));
}
