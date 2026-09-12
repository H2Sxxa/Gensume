use anyhow::Result;
use rig::prelude::*;

use crate::agent::create_agent::create_flash;

pub fn writing_rendercv_yaml_agent() -> Result<Agent> {
    Ok(create_flash()?
        .preamble(include_str!("write-rendercv-yaml.md"))
        .build())
}
