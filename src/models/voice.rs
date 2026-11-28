//! 统战语音数据模型。
//!
//! 对应接口：`/voice/channels`。官方未提供命名结构，保留原始 JSON。

/// 统战语音频道列表（原始 JSON）。
pub type VoiceChannels = serde_json::Value;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::ApiResponse;

    fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> ApiResponse<T> {
        serde_json::from_str(raw).expect("夹具应当能解析")
    }

    #[test]
    fn parses_fixture() {
        let envelope: ApiResponse<VoiceChannels> =
            parse(include_str!("../../tests/fixtures/voice_channels.json"));
        assert!(envelope.is_success());
        let data = envelope.data.expect("data 不应为空");
        assert!(data.is_array() || data.is_object(), "应为数组或对象");
    }

    #[test]
    fn is_raw_json() {
        let value: VoiceChannels = serde_json::json!([{"server": "长安城"}]);
        assert_eq!(value[0]["server"], "长安城");
    }
}
