//! 排行榜相关接口。
//!
//! 对应 OpenAPI 中的 `/rank/*`。上游在 2026-11-11 把榜单拆成了多条路径：
//!
//! | 旧路径 | 新路径 | 说明 |
//! | --- | --- | --- |
//! | `/rank/statistics` | `/rank/records` | 个人排行（按 `name` 选榜单） |
//! | — | `/rank/guild` | 帮会排行 |
//! | — | `/rank/castle` | 据点贡献 |
//! | — | `/rank/battle` | 绝境战场 |
//! | `/rank/arena` | `/rank/ladder` | 跨服名剑 |
//! | `/rank/championship` | `/rank/contest` | 武林争霸 |
//! | `/rank/constable`、`/rank/outlaw` | `/rank/jianghu` | 统一用 `name` 区分（捕快荣誉榜 / 江湖浪客榜） |
//!
//! 各榜单的返回结构由上游按榜单类型决定，官方未固化，因此统一以原始 JSON 返回。

use std::sync::Arc;

use serde::Serialize;

use crate::client::{Client, Inner};
use crate::error::Result;
use crate::models::rank::RankData;

/// 通用榜单查询参数。
///
/// 不同榜单只用到其中一部分字段：`records` / `guild` / `castle` / `battle` /
/// `jianghu` 用 `name`，`ladder` 用 `mode`，`contest` 用 `camp`，`trials` 用 `kungfu`。
#[derive(Debug, Clone, Default, Serialize)]
pub struct RankQuery {
    /// 榜单名称，例如 `帮会威望榜`。必填于按名称查询的榜单。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 主服名 / 别名 / 次服名；留空查询全服。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server: Option<String>,
    /// 名剑模式（`/rank/ladder`），默认 `0`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<i64>,
    /// 阵营（`/rank/contest`）：`1` / `2`，默认 `1`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camp: Option<i64>,
    /// 心法完整名称（`/rank/trials`）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kungfu: Option<String>,
}

impl RankQuery {
    /// 创建查询参数。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置榜单名称。
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// 设置区服。
    pub fn server(mut self, server: impl Into<String>) -> Self {
        self.server = Some(server.into());
        self
    }

    /// 设置名剑模式。
    pub fn mode(mut self, mode: i64) -> Self {
        self.mode = Some(mode);
        self
    }

    /// 设置阵营（`1` / `2`）。
    pub fn camp(mut self, camp: i64) -> Self {
        self.camp = Some(camp);
        self
    }

    /// 设置心法名称。
    pub fn kungfu(mut self, kungfu: impl Into<String>) -> Self {
        self.kungfu = Some(kungfu.into());
        self
    }
}

/// 排行榜接口。
///
/// 通过 [`Client::rank`] 获取。
#[derive(Debug, Clone)]
pub struct RankApi {
    inner: Arc<Inner>,
}

impl RankApi {
    pub(crate) fn new(inner: Arc<Inner>) -> Self {
        Self { inner }
    }

    /// 个人排行（VIP1，`/rank/records`，原 `/rank/statistics`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌、缺少 `name`，或服务端返回错误码。
    pub async fn records(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/records", query).await
    }

    /// 帮会排行（VIP1，`/rank/guild`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌、缺少 `name`，或服务端返回错误码。
    pub async fn guild(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/guild", query).await
    }

    /// 据点贡献（VIP1，`/rank/castle`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌、缺少 `name`，或服务端返回错误码。
    pub async fn castle(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/castle", query).await
    }

    /// 绝境战场（VIP1，`/rank/battle`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌、缺少 `name`，或服务端返回错误码。
    pub async fn battle(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/battle", query).await
    }

    /// 江湖排行（VIP2，`/rank/jianghu`）。
    ///
    /// `name` 取 `捕快荣誉榜` 或 `江湖浪客榜`（原 `/rank/constable` 与 `/rank/outlaw`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌、缺少 `name`，或服务端返回错误码。
    pub async fn jianghu(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/jianghu", query).await
    }

    /// 跨服名剑（VIP2，`/rank/ladder`，原 `/rank/arena`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌，或服务端返回错误码。
    pub async fn ladder(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/ladder", query).await
    }

    /// 武林争霸（VIP2，`/rank/contest`，原 `/rank/championship`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌，或服务端返回错误码。
    pub async fn contest(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/contest", query).await
    }

    /// 试炼之地（VIP1，`/rank/trials`）。
    ///
    /// 上游把 `school` 改成了 `kungfu`（心法完整名称）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌、缺少 `kungfu`，或服务端返回错误码。
    pub async fn trials(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/trials", query).await
    }

    /// 决斗挑战（VIP2，`/rank/wanted`）。
    ///
    /// # Errors
    ///
    /// 网络异常、缺少令牌，或服务端返回错误码。
    pub async fn wanted(&self, query: &RankQuery) -> Result<RankData> {
        self.inner.get("/rank/wanted", query).await
    }
}

impl Client {
    /// 排行榜接口（`/rank/*`）。
    pub fn rank(&self) -> RankApi {
        RankApi::new(self.inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_serializes_only_set_fields() {
        let encoded = serde_urlencoded::to_string(RankQuery::default()).unwrap();
        assert!(encoded.is_empty());

        let encoded = serde_urlencoded::to_string(
            RankQuery::new().name("帮会威望榜").server("长安城").mode(0),
        )
        .unwrap();
        assert!(encoded.contains("name="));
        assert!(encoded.contains("server="));
        assert!(encoded.contains("mode=0"));
    }
}
