//! 趣味选择接口（答案之书 / 喝什么 / 吃什么）。
//!
//! 对应 OpenAPI 中的 `/choice/*` 路径。上游在 2026-11-09 把这三个接口从
//! `/saohua/answer|drink|eat` 迁到了 `/choice/*`，语义不变。

use std::sync::Arc;

use crate::client::{Client, Inner};
use crate::error::Result;
use crate::models::choice::ChoiceAnswer;

/// 趣味选择接口。
///
/// 通过 [`Client::choice`] 获取。
#[derive(Debug, Clone)]
pub struct ChoiceApi {
    inner: Arc<Inner>,
}

impl ChoiceApi {
    pub(crate) fn new(inner: Arc<Inner>) -> Self {
        Self { inner }
    }

    /// 答案之书（免费）。
    ///
    /// 随机返回一条「答案之书」结果与心灵鸡汤。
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
    /// let answer = client.choice().answer().await?;
    /// println!("{} —— {}", answer.answer, answer.hearten);
    /// # Ok(())
    /// # }
    /// ```
    pub async fn answer(&self) -> Result<ChoiceAnswer> {
        self.inner
            .get("/choice/answer", &Vec::<(&str, String)>::new())
            .await
    }

    /// 喝什么（免费）。
    ///
    /// 返回一组随机饮品名称。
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
    /// println!("今晚喝：{}", client.choice().drink().await?.join("、"));
    /// # Ok(())
    /// # }
    /// ```
    pub async fn drink(&self) -> Result<Vec<String>> {
        self.inner
            .get("/choice/drink", &Vec::<(&str, String)>::new())
            .await
    }

    /// 吃什么（免费）。
    ///
    /// 返回一组随机食物名称。注意路径是 `/choice/food`（不是 `eat`）。
    ///
    /// # Errors
    ///
    /// 网络异常或服务端返回错误码。
    pub async fn food(&self) -> Result<Vec<String>> {
        self.inner
            .get("/choice/food", &Vec::<(&str, String)>::new())
            .await
    }
}

impl Client {
    /// 趣味选择接口（`/choice/*`）。
    pub fn choice(&self) -> ChoiceApi {
        ChoiceApi::new(self.inner())
    }
}
