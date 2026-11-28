//! 统一响应包络。
//!
//! 上游有两种包络形态，本模块负责把它们归一化成同一个 `Envelope`：
//!
//! * **v1**（`www.jx3api.com` 当前使用）：`{ "status": 200, "detail": … }`
//!   —— 失败时 `detail` 是错误描述字符串，成功时是业务数据；
//! * **v2**（历史格式，部分旧缓存 / 夹具仍在用）：
//!   `{ "code": 200, "msg": "success", "data": …, "time": … }`。
//!
//! 判定规则：**有 `status` 且没有 `code` 按 v1 解释；有 `code` 按 v2 解释；
//! 两者都没有 → 未知包络**（由调用方报错，并附原文片段）。
//!
//! 归一化只做一次：HTTP 层的 [`crate::client`] 与公开类型 [`ApiResponse`] 都走
//! `Envelope::from_value`，因此同一份 JSON 无论从哪条入口进来，语义都一致。

use serde::Serialize;
use serde::de::{Deserialize, Deserializer, Error as DeError};
use serde_json::Value;

/// 响应原文片段的最大长度（用于错误信息，避免把整页 HTML 塞进日志）。
const SNIPPET_LIMIT: usize = 200;

/// 取一段可直接放进错误信息的原文片段（按字符截断，不会切断 UTF-8）。
pub(crate) fn snippet(input: &str) -> String {
    let trimmed = input.trim();
    let mut out: String = trimmed.chars().take(SNIPPET_LIMIT).collect();
    if trimmed.chars().count() > SNIPPET_LIMIT {
        out.push('…');
    }
    out
}

/// 归一化后的包络。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Envelope {
    /// 业务状态码：v1 取 `status`，v2 取 `code`；`200` 表示成功。
    pub(crate) code: i32,
    /// 业务描述：v1 取 `detail`（为字符串时）/ v2 取 `msg`。
    pub(crate) msg: String,
    /// 业务数据：v1 取 `detail`（成功时） / v2 取 `data`。
    pub(crate) data: Value,
    /// 服务端时间戳（秒）；v1 不返回该字段，此时为 `0`。
    pub(crate) time: i64,
}

impl Envelope {
    /// 从 JSON 根节点识别并归一化包络；无法识别时返回 `None`。
    pub(crate) fn from_value(value: &Value) -> Option<Self> {
        let is_v1 = value.get("status").is_some() && value.get("code").is_none();

        if is_v1 {
            let code = value.get("status").and_then(Value::as_i64)? as i32;
            let detail = value.get("detail").cloned().unwrap_or(Value::Null);
            let (msg, data) = if code == 200 {
                (String::new(), detail)
            } else {
                (detail_message(&detail), Value::Null)
            };
            return Some(Self {
                code,
                msg,
                data,
                time: 0,
            });
        }

        if value.get("code").is_some() {
            let code = value.get("code").and_then(Value::as_i64)? as i32;
            let msg = value
                .get("msg")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let data = value.get("data").cloned().unwrap_or(Value::Null);
            let time = value
                .get("time")
                .and_then(Value::as_i64)
                .unwrap_or_default();
            return Some(Self {
                code,
                msg,
                data,
                time,
            });
        }

        None
    }
}

/// 从 v1 的 `detail` 里取错误描述：字符串直接用，其它形态退化为紧凑 JSON。
fn detail_message(detail: &Value) -> String {
    match detail {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        other => snippet(&other.to_string()),
    }
}

/// JX3API 的统一响应结构。
///
/// 上游有两种包络，反序列化时**都接受**（见模块文档）：
///
/// ```jsonc
/// // v1（当前线上格式）
/// { "status": 200, "detail": { "...": "..." } }
/// // v2（历史格式）
/// { "code": 200, "msg": "success", "data": { "...": "..." }, "time": 1794106931 }
/// ```
///
/// 归一化后字段含义：
///
/// * [`ApiResponse::code`] —— v1 的 `status` 或 v2 的 `code`；
/// * [`ApiResponse::msg`] —— v1 失败时的 `detail` 字符串，或 v2 的 `msg`；
/// * [`ApiResponse::data`] —— v1 成功时的 `detail`，或 v2 的 `data`；
/// * [`ApiResponse::time`] —— 仅 v2 提供，v1 为 `0`。
///
/// SDK 的业务方法默认直接返回 `data`，需要完整包络时使用
/// [`Client::request`](crate::Client::request)。
///
/// 反序列化由手写实现完成，因此 `T` 只需实现 [`Deserialize`]，**不需要**
/// `Default`，便于在测试里用任意模型解析夹具。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ApiResponse<T> {
    /// 业务状态码，`200` 表示成功。
    pub code: i32,
    /// 服务端描述信息；v1 成功响应没有该字段，此时为空字符串。
    pub msg: String,
    /// 业务数据，可能为 `null`。
    #[serde(default)]
    pub data: Option<T>,
    /// 服务端 Unix 时间戳（秒）；v1 包络不返回该字段，此时为 `0`。
    #[serde(default)]
    pub time: i64,
}

impl<'de, T> Deserialize<'de> for ApiResponse<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = Value::deserialize(deserializer)?;
        let Some(envelope) = Envelope::from_value(&value) else {
            return Err(D::Error::custom(format!(
                "响应不是已知的包络格式（既无 `status` 也无 `code`）：{}",
                snippet(&value.to_string())
            )));
        };

        let data = match envelope.data {
            Value::Null => None,
            raw => Some(T::deserialize(raw).map_err(D::Error::custom)?),
        };

        Ok(ApiResponse {
            code: envelope.code,
            msg: envelope.msg,
            data,
            time: envelope.time,
        })
    }
}

impl<T> ApiResponse<T> {
    /// 是否为成功响应。
    pub fn is_success(&self) -> bool {
        self.code == 200
    }

    /// 取出 `data`，不存在时返回 [`Error::EmptyData`](crate::Error::EmptyData)。
    pub fn into_data(self, path: &str) -> crate::Result<T> {
        self.data.ok_or_else(|| crate::Error::EmptyData {
            path: path.to_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_v2_envelope() {
        let raw = r#"{"code":200,"msg":"success","data":{"date":"2026-11-08"},"time":1794106931}"#;
        let resp: ApiResponse<serde_json::Value> = serde_json::from_str(raw).unwrap();
        assert!(resp.is_success());
        assert_eq!(resp.time, 1794106931);
        assert_eq!(resp.data.unwrap()["date"], "2026-11-08");
    }

    #[test]
    fn parses_v1_envelope_object_detail() {
        let raw = r#"{"status":200,"detail":{"date":"2026-11-28","war":"大战！英雄罗汉门"}}"#;
        let resp: ApiResponse<serde_json::Value> = serde_json::from_str(raw).unwrap();
        assert!(resp.is_success());
        assert_eq!(resp.time, 0, "v1 不返回 time");
        assert!(resp.msg.is_empty(), "v1 成功响应没有 msg");
        assert_eq!(resp.data.unwrap()["war"], "大战！英雄罗汉门");
    }

    #[test]
    fn parses_v1_envelope_array_detail() {
        let raw = r#"{"status":200,"detail":[{"map":"楚州"},{"map":"烂柯山"}]}"#;
        let resp: ApiResponse<Vec<serde_json::Value>> = serde_json::from_str(raw).unwrap();
        assert!(resp.is_success());
        assert_eq!(resp.data.unwrap().len(), 2);
    }

    #[test]
    fn v1_error_detail_string_becomes_msg() {
        let raw = r#"{"status":404,"detail":"Not Found"}"#;
        let resp: ApiResponse<serde_json::Value> = serde_json::from_str(raw).unwrap();
        assert!(!resp.is_success());
        assert_eq!(resp.code, 404);
        assert_eq!(resp.msg, "Not Found");
        assert!(resp.data.is_none());
    }

    #[test]
    fn v2_error_keeps_msg() {
        let raw = r#"{"code":404,"msg":"未收录","data":{},"time":1}"#;
        let resp: ApiResponse<serde_json::Value> = serde_json::from_str(raw).unwrap();
        assert!(!resp.is_success());
        assert_eq!(resp.msg, "未收录");
    }

    #[test]
    fn unknown_envelope_is_a_decode_error() {
        let raw = r#"{"hello":"world"}"#;
        let err = serde_json::from_str::<ApiResponse<serde_json::Value>>(raw).unwrap_err();
        let text = err.to_string();
        assert!(text.contains("包络格式"), "错误信息应说明包络未知：{text}");
        assert!(text.contains("hello"), "错误信息应带原文片段：{text}");
    }

    #[test]
    fn snippet_truncates_without_panicking_on_utf8() {
        let long = "剑".repeat(SNIPPET_LIMIT + 50);
        let cut = snippet(&long);
        assert!(cut.ends_with('…'));
        assert_eq!(cut.chars().count(), SNIPPET_LIMIT + 1);
    }

    /// `T` 未实现 `Default` 时也能反序列化（手写实现的关键收益）。
    #[test]
    fn data_type_does_not_need_default() {
        #[derive(Debug, PartialEq, serde::Deserialize)]
        struct NoDefault {
            value: String,
        }

        let raw = r#"{"code":200,"msg":"success","data":{"value":"ok"},"time":1}"#;
        let resp: ApiResponse<NoDefault> = serde_json::from_str(raw).unwrap();
        assert_eq!(resp.data, Some(NoDefault { value: "ok".into() }));

        let raw = r#"{"status":200,"detail":{"value":"ok"}}"#;
        let resp: ApiResponse<NoDefault> = serde_json::from_str(raw).unwrap();
        assert_eq!(resp.data, Some(NoDefault { value: "ok".into() }));
    }
}
