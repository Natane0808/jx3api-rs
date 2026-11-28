//! 新浪微博接口。
//!
//! 对应 OpenAPI 中的 `/weibo/records`（2026-11-14 新增，VIP1）。

use std::sync::Arc;

use crate::client::{Client, Inner};
use crate::error::Result;
use crate::models::weibo::WeiboRecords;

/// 微博接口。
///
/// 通过 [`Client::weibo`] 获取。
#[derive(Debug, Clone)]
pub struct WeiboApi {
    inner: Arc<Inner>,
}

impl WeiboApi {
    pub(crate) fn new(inner: Arc<Inner>) -> Self {
        Self { inner }
    }

    /// 最新微博动态（VIP1）。
    ///
    /// # 参数
    ///
    /// * `limit` —— 返回数量，`1..=50`，默认 `10`。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌，或服务端返回错误码。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// # use jx3_api::Client;
    /// # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = Client::builder().token("jx3api::xxxx").build()?;
    /// let records = client.weibo().records(Some(5)).await?;
    /// println!("{records}");
    /// # Ok(())
    /// # }
    /// ```
    pub async fn records(&self, limit: Option<i64>) -> Result<WeiboRecords> {
        let mut query: Vec<(&str, String)> = Vec::new();
        if let Some(limit) = limit {
            query.push(("limit", limit.to_string()));
        }
        self.inner.get("/weibo/records", &query).await
    }
}

impl Client {
    /// 微博接口（`/weibo/records`）。
    pub fn weibo(&self) -> WeiboApi {
        WeiboApi::new(self.inner())
    }
}
