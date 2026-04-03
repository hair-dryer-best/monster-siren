use crate::data_structure::receive::ApiResponse;
use crate::error::ApiError;
use once_cell::sync::Lazy;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderValue, REFERER};
use serde::de::DeserializeOwned;

pub static CLIENT: Lazy<Client> = Lazy::new(|| {
    // 1. 创建 HeaderMap 并插入 Referer 头
    let mut headers = HeaderMap::new();

    // 2. 构建 Referer 的 HeaderValue（两种方式，按需选择）
    let referer = HeaderValue::from_static("https://monster-siren.hypergryph.com/music");

    // 3. 将 Referer 插入 HeaderMap
    headers.insert(REFERER, referer);

    // 4. 构建 Client，添加 User-Agent + 全局默认头
    Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .default_headers(headers) // 关键：设置全局默认请求头
        .build()
        .expect("Failed to build HTTP client")
});

pub async fn get_json<JsonType: DeserializeOwned>(url: &str) -> Result<JsonType, ApiError> {
    let response_json: ApiResponse<JsonType> = CLIENT
        .get(url) // 发起请求
        .send()
        .await? // 检查状态码
        .error_for_status()?
        .json() // 解析json
        .await?;

    // 当 code 等于 0 和 msg 等于 "" 时代表得到正确的响应
    match response_json.code == 0 && response_json.msg.is_empty() {
        true => Ok(response_json.data),
        false => Err(ApiError::InvalidCodeOrMsg(
            response_json.code,
            response_json.msg,
        )),
    }
}
