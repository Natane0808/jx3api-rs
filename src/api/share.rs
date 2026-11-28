//! 蹲宠（宠物刷新）接口。
//!
//! 对应 OpenAPI 中的 `/share/stay`（VIP2）。

use std::sync::Arc;

use crate::client::{Client, Inner};
use crate::error::Result;
use crate::models::share::ShareStay;

/// 蹲宠接口。
///
/// 通过 [`Client::share`] 获取。
#[derive(Debug, Clone)]
pub struct ShareApi {
    inner: Arc<Inner>,
}

impl ShareApi {
    pub(crate) fn new(inner: Arc<Inner>) -> Self {
        Self { inner }
    }

    /// 蹲宠查询（VIP2）。
    ///
    /// # 参数
    ///
    /// * `server` —— 主服名 / 别名 / 次服名，**必填**。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌、缺少 `server`，或服务端返回错误码。
    ///
    /// # 示例
    ///
    /// ```no_run
    /// # use jx3_api::Client;
    /// # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
    /// let client = Client::builder().token("jx3api::xxxx").build()?;
    /// let stay = client.share().stay("长安城").await?;
    /// println!("{stay}");
    /// # Ok(())
    /// # }
    /// ```
    pub async fn stay(&self, server: impl AsRef<str>) -> Result<ShareStay> {
        let query = vec![("server", server.as_ref().to_owned())];
        self.inner.get("/share/stay", &query).await
    }
}

impl Client {
    /// 蹲宠接口（`/share/stay`）。
    pub fn share(&self) -> ShareApi {
        ShareApi::new(self.inner())
    }
}
