//! 排行榜数据模型。
//!
//! 对应接口：`/rank/*`（records / guild / castle / battle / jianghu / ladder /
//! contest / trials / wanted）。
//!
//! 各榜单的 `detail` 结构由榜单类型决定，官方未固化，因此统一用原始 JSON 承载：
//! 八类榜单按现有数据返回，榜单名称字段为 `label`，`data` 保留各榜单的原始结构。

/// 任意榜单的原始 JSON。
///
/// 典型形态：
///
/// ```json
/// { "label": "帮会威望榜", "data": [ { "name": "...", "value": 123 } ] }
/// ```
pub type RankData = serde_json::Value;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::ApiResponse;

    fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> ApiResponse<T> {
        serde_json::from_str(raw).expect("夹具应当能解析")
    }

    #[test]
    fn parses_trials_fixture() {
        let envelope: ApiResponse<RankData> =
            parse(include_str!("../../tests/fixtures/rank_trials.json"));
        assert!(envelope.is_success());
        assert!(envelope.data.is_some(), "data 不应为空");
    }

    #[test]
    fn parses_ladder_fixture() {
        let envelope: ApiResponse<RankData> =
            parse(include_str!("../../tests/fixtures/rank_ladder.json"));
        assert!(envelope.is_success());
    }

    #[test]
    fn label_and_data_are_preserved() {
        let value: RankData = serde_json::json!({"label": "帮会威望榜", "data": []});
        assert_eq!(value["label"], "帮会威望榜");
        assert!(value["data"].is_array());
    }
}
