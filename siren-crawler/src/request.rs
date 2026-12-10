use crate::data_structure::receive::ApiResponse;
use anyhow::{Context, Result};
use once_cell::sync::Lazy;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderValue, REFERER};
use serde::de::DeserializeOwned;

pub static CLIENT: Lazy<Client> = Lazy::new(|| {
    // 1. 创建 HeaderMap 并插入 Referer 头
    let mut headers = HeaderMap::new();

    // 2. 构建 Referer 的 HeaderValue
    let referer = HeaderValue::from_static("https://monster-siren.hypergryph.com/music");

    // 3. 将 Referer 插入 HeaderMap
    headers.insert(REFERER, referer);

    // 4. 构建 Client，添加 User-Agent + 全局默认头
    Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .default_headers(headers)
        .build()
        .expect("构建 HTTP client 时失败") // 构建失败直接 panic
});

/// # Errors
/// 此函数返回的错误已经包含了充分的上下文信息，无需再包裹额外的 context。
pub async fn get_json<JsonType: DeserializeOwned>(url: &str) -> Result<JsonType> {
    let response_json: ApiResponse<JsonType> = CLIENT
        .get(url) // 发起请求
        .send()
        .await // 等待数据接收完成
        .context("发送 HTTP 请求失败")?
        .error_for_status() // 检查状态码
        .context("服务器返回错误状态码")?
        .json() // 解析json
        .await
        .context("json解析失败")?;

    // 当 code 等于 0 和 msg 等于 "" 时代表得到正确的响应
    match response_json.code == 0 && response_json.msg.is_empty() {
        true => Ok(response_json.data),
        false => anyhow::bail!(
            "收到错误的回复：code: {}, msg: {}",
            response_json.code,
            response_json.msg,
        ),
    }
}
