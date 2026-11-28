//! 微博动态数据模型。
//!
//! 对应接口：`/weibo/records`。官方未提供命名结构，保留原始 JSON。

/// 微博动态列表（原始 JSON）。
pub type WeiboRecords = serde_json::Value;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::ApiResponse;

    fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> ApiResponse<T> {
        serde_json::from_str(raw).expect("夹具应当能解析")
    }

    #[test]
    fn parses_fixture() {
        let envelope: ApiResponse<WeiboRecords> =
            parse(include_str!("../../tests/fixtures/weibo_records.json"));
        assert!(envelope.is_success());
        assert!(envelope.data.is_some(), "data 不应为空");
    }

    #[test]
    fn is_raw_json() {
        let value: WeiboRecords = serde_json::json!([{"text": "更新"}]);
        assert_eq!(value[0]["text"], "更新");
    }
}
