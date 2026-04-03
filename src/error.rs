use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("HTTP请求失败: {0}")]
    ReqwestError(#[from] reqwest::Error),

    #[error("JSON解析失败: {0}")]
    JsonParseError(#[from] serde_json::Error),

    #[error("错误的code或msg: code={0}, msg={1}")]
    InvalidCodeOrMsg(i32, String),
}
