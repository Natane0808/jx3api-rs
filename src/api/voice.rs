//! 统战语音接口（原「统战歪歪」）。
//!
//! 对应 OpenAPI 中的 `/voice/channels`。上游在 2026-11-09 把该接口从
//! `/duowan/statistics` 迁到 `/voice/channels`，返回体结构由数组内含分服分组
//! 改为频道数组，且官方未给出命名结构，因此以原始 JSON 承载。

use std::sync::Arc;

use crate::client::{Client, Inner};
use crate::error::Result;
use crate::models::voice::VoiceChannels;

/// 统战语音接口。
///
/// 通过 [`Client::voice`] 获取。
#[derive(Debug, Clone)]
pub struct VoiceApi {
    inner: Arc<Inner>,
}

impl VoiceApi {
    pub(crate) fn new(inner: Arc<Inner>) -> Self {
        Self { inner }
    }

    /// 统战语音频道（免费，原 `/duowan/statistics`）。
    ///
    /// # 参数
    ///
    /// * `server` —— 主服名 / 别名 / 次服名；留空返回各服各阵营的首个频道。
    ///
    /// # Errors
    ///
    /// 网络异常或服务端返回错误码。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// # use jx3_api::Client;
    /// # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = Client::new()?;
    /// let channels = client.voice().channels(Some("长安城")).await?;
    /// println!("{channels}");
    /// # Ok(())
    /// # }
    /// ```
    pub async fn channels(&self, server: Option<&str>) -> Result<VoiceChannels> {
        let mut query: Vec<(&str, String)> = Vec::new();
        if let Some(server) = server {
            if !server.is_empty() {
                query.push(("server", server.to_owned()));
            }
        }
        self.inner.get("/voice/channels", &query).await
    }
}

impl Client {
    /// 统战语音接口（`/voice/channels`）。
    pub fn voice(&self) -> VoiceApi {
        VoiceApi::new(self.inner())
    }
}
