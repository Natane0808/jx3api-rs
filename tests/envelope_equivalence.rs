//! 双信封等价性测试。
//!
//! 上游有两种包络（v1 `{status,detail}` / v2 `{code,msg,data,time}`）。本测试用
//! **同一份语义数据**的两份夹具，断言解析出的模型完全相等 —— 这样任何一侧的
//! 解析回归都会立刻暴露。
//!
//! 夹具命名：`tests/fixtures/<endpoint>.v1.json` 与 `<endpoint>.v2.json`。

use jx3_api::ApiResponse;

/// 读一份夹具并断言是成功响应。
fn parse_ok<T: serde::de::DeserializeOwned>(raw: &str) -> T {
    let response: ApiResponse<T> = serde_json::from_str(raw).expect("夹具应当能解析");
    assert!(response.is_success(), "夹具应当是成功响应");
    response.data.expect("data 不应为空")
}

#[test]
fn active_calendar_v1_equals_v2() {
    let v1: jx3_api::models::ActiveCalendar =
        parse_ok(include_str!("fixtures/active_calendar.v1.json"));
    let v2: jx3_api::models::ActiveCalendar =
        parse_ok(include_str!("fixtures/active_calendar.v2.json"));

    assert_eq!(v1, v2, "v1 与 v2 夹具应解析出完全相同的模型");
    assert!(!v1.war.is_empty(), "大战不应为空");
    assert!(!v1.date.is_empty(), "日期不应为空");
    // 下游「今日」页依赖 orecar（不是 mine）
    assert!(!v1.orecar.is_empty(), "矿车字段 orecar 不应为空");
}

#[test]
fn server_status_v1_equals_v2() {
    let v1: jx3_api::models::ServerCheckResult =
        parse_ok(include_str!("fixtures/server_status_check.v1.json"));
    let v2: jx3_api::models::ServerCheckResult =
        parse_ok(include_str!("fixtures/server_status_check.v2.json"));

    assert_eq!(v1, v2, "v1 与 v2 夹具应解析出完全相同的模型");

    let entries = v1.as_slice();
    assert!(!entries.is_empty(), "至少应有一个区服条目");
    assert!(!entries[0].server.is_empty(), "区服名不应为空");
}

/// 同一份 JSON 里两种包络的 `code`/`msg`/`data`/`time` 归一化结果要可预期。
#[test]
fn envelope_fields_are_normalized() {
    let v1: ApiResponse<serde_json::Value> =
        serde_json::from_str(r#"{"status":200,"detail":{"a":1}}"#).unwrap();
    assert_eq!(v1.code, 200);
    assert_eq!(v1.time, 0, "v1 不返回 time");
    assert!(v1.msg.is_empty(), "v1 成功响应没有 msg");

    let v2: ApiResponse<serde_json::Value> =
        serde_json::from_str(r#"{"code":200,"msg":"success","data":{"a":1},"time":42}"#).unwrap();
    assert_eq!(v2.code, 200);
    assert_eq!(v2.time, 42);
    assert_eq!(v2.msg, "success");

    assert_eq!(v1.data, v2.data, "两种信封的业务数据应一致");
}

/// 业务错误必须能被识别为业务错误，且 `message()` 是上游原话。
#[test]
fn v1_business_error_is_readable() {
    let raw = r#"{"status":404,"detail":"Not Found"}"#;
    let response: ApiResponse<serde_json::Value> = serde_json::from_str(raw).unwrap();
    assert!(!response.is_success());
    assert_eq!(response.code, 404);
    assert_eq!(response.msg, "Not Found");
}
