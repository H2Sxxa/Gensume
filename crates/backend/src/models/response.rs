use serde::Serialize;

#[derive(Serialize)]
pub struct Response<D> {
    pub data: Option<D>,
    pub code: u16,
    pub message: String,
}

const CODE_OK: u16 = 200;
const CODE_ERROR: u16 = 500;

impl<D> Response<D> {
    pub fn ok(data: D) -> Self {
        Response {
            data: Some(data),
            code: CODE_OK,
            message: "OK".to_string(),
        }
    }

    pub fn error(message: String) -> Self {
        Response {
            data: None,
            code: CODE_ERROR,
            message,
        }
    }
}
