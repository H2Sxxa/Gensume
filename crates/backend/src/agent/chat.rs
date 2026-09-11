use anyhow::Result;
// providers
// https://www.rig.rs/docs/integrations/model_providers
use rig::{
    client::{AgentClientExt, Nothing},
    providers::openai,
};
pub struct GensumeAgent {
    user_id: String,
}

impl GensumeAgent {
    pub fn new(user_id: String) -> Result<Self> {
        // let agent = openai::Client::new("api_key")?.agent("model");

        Ok(Self { user_id })
    }
}
