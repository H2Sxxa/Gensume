use anyhow::Result;

pub struct GensumeAgent {
    user_id: String,
}

impl GensumeAgent {
    pub fn new(user_id: String) -> Result<Self> {
        Ok(Self { user_id })
    }
}
