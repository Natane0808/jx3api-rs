//! 蹲宠数据模型。
//!
//! 对应接口：`/share/stay`。官方未提供命名结构，保留原始 JSON。

/// 蹲宠查询结果（原始 JSON）。
pub type ShareStay = serde_json::Value;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::ApiResponse;

    fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> ApiResponse<T> {
        serde_json::from_str(raw).expect("夹具应当能解析")
    }

    #[test]
    fn parses_fixture() {
        // 上游当前对蹲宠返回 500「蹲宠数据暂不可用」，夹具是错误响应，只断言包络可解析。
        let envelope: ApiResponse<ShareStay> =
            parse(include_str!("../../tests/fixtures/share_stay.json"));
        assert_eq!(envelope.code, 500);
        assert!(!envelope.msg.is_empty(), "应带错误描述");
    }

    #[test]
    fn is_raw_json() {
        let value: ShareStay = serde_json::json!({"server": "长安城"});
        assert_eq!(value["server"], "长安城");
    }
}
