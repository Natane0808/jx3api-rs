//! 家园数据模型。
//!
//! 对应接口：`/home/flower`、`/home/furniture`、`/home/travel`。

use serde::{Deserialize, Serialize};

/// 家园鲜花行情条目。
///
/// 对应接口：`GET /home/flower?server=长安城`，按地图归组后作为
/// `HashMap<String, Vec<HomeFlowerItem>>` 的值。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeFlowerItem {
    /// 鲜花名称，例如 `一级牵牛花`。
    pub name: String,
    /// 可染色颜色，以中文逗号分隔；部分作物（如 `芜菁`）为 `null`。
    pub color: Option<String>,
    /// 单价。
    #[serde(deserialize_with = "crate::serde_util::flexible_f64")]
    pub price: f64,
    /// 产出的家园线路编号。
    pub line: Vec<String>,
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::response::ApiResponse;

    fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> ApiResponse<T> {
        serde_json::from_str(raw).expect("夹具应当能解析")
    }

    #[test]
    fn parses_flower_fixture() {
        let envelope: ApiResponse<HashMap<String, Vec<HomeFlowerItem>>> =
            parse(include_str!("../../tests/fixtures/home_flower.json"));
        assert!(envelope.is_success());
        let maps = envelope.data.expect("data 不应为空");
        assert_eq!(maps.len(), 5);
        let guangdong = maps.get("广陵邑").expect("应包含广陵邑地图");
        assert_eq!(guangdong.len(), 23);
        let first = &guangdong[0];
        assert_eq!(first.name, "一级牵牛花");
        assert_eq!(first.color.as_deref(), Some("红，粉，紫"));
        assert_eq!(first.price, 1.5);
        assert_eq!(first.line.len(), 3);
        // 部分作物的 color 为 null。
        assert!(guangdong.iter().any(|item| item.color.is_none()));
    }
}
