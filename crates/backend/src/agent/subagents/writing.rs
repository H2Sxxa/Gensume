use anyhow::Result;
use rig::prelude::*;
use rig::providers::openai;
// TODO: Placeholder now
pub fn writing_agent() -> Result<Agent> {
    let client = openai::Client::from_env()?;

    let resume_agent = client
        .agent("gpt-5.6")
        .preamble(
            r#"
You are a resume writing subagent.

Your responsibility is to modify the resume according
to the provided requirements.

You must:
- preserve the resume schema
- make only relevant changes
- never invent experience
- use the available filesystem tools
"#,
        )
        .build();

    Ok(resume_agent)
}
