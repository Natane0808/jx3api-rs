//! 接口巡检工具：把官网每个接口打一遍，打印「信封类型 + 关键字段」。
//!
//! 用途：域名或信封形态再变时，5 分钟内摸清现状，并生成 `docs/coverage.md` 的表格行。
//!
//! ```text
//! cargo run --example probe                      # 只探测免费档接口（不带令牌）
//! cargo run --example probe -- --all             # 连 VIP 一起探测（需要 JX3API_TOKEN，会消耗额度）
//! cargo run --example probe -- --markdown        # 输出 Markdown 表格，便于贴进 docs/coverage.md
//! cargo run --example probe -- --server 长安城 --name 某角色
//! ```
//!
//! 参数来源优先级：命令行 `--server` / `--name` → 进程环境变量 → 仓库根目录 `.env`
//! （`.env` 已被 `.gitignore` 忽略，**不会入库**）。
//!
//! 本示例**不写入任何个人数据**：所有查询值都来自运行时配置。

use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;

/// 规范快照（编译期内嵌，保证示例不依赖工作目录）。
const SPEC: &str = include_str!("../openapi/openapi.json");

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = args.iter().any(|a| a == "--all");
    let markdown = args.iter().any(|a| a == "--markdown");
    let only: Option<String> = args
        .iter()
        .position(|a| a == "--only")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let value_of = |flag: &str| -> Option<String> {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };

    let server = value_of("--server").or_else(|| var("JX3API_SERVER"));
    let name = value_of("--name").or_else(|| var("JX3API_ROLE"));
    let token = var("JX3API_TOKEN").or_else(|| var("API_TOKEN"));

    if all && token.is_none() {
        eprintln!("提示：--all 需要 JX3API_TOKEN；本次只探测免费档接口。");
    }
    let use_token = all && token.is_some();

    let client = {
        let mut builder = jx3_api::Client::builder().timeout(Duration::from_secs(20));
        if use_token {
            builder = builder.token(token.clone().unwrap());
        }
        builder.build()?
    };

    let spec: Value = serde_json::from_str(SPEC)?;
    let paths = spec
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("规范里没有 paths")?;

    let mut placeholders: HashMap<&str, String> = HashMap::new();
    if let Some(value) = &server {
        placeholders.insert("server", value.clone());
    }
    if let Some(value) = &name {
        placeholders.insert("name", value.clone());
        placeholders.insert("role", value.clone());
    }
    if let Some(value) = var("JX3API_SCHOOL") {
        placeholders.insert("school", value);
    }

    if markdown {
        println!("| 上游路径 | 档位 | 探测结果 | 信封 | 备注 |");
        println!("| --- | --- | --- | --- | --- |");
    } else {
        println!(
            "{:<28} {:>5}  {:<9} {:<8} 备注",
            "上游路径", "档位", "结果", "信封"
        );
        println!("{}", "-".repeat(96));
    }

    let mut ok = 0usize;
    let mut skipped = 0usize;
    let mut failed = 0usize;

    for (path, item) in paths {
        let Some(get) = item.get("get") else {
            continue;
        };
        let level = get
            .get("x-level")
            .and_then(Value::as_i64)
            .unwrap_or_default();
        let level_name = match level {
            0 => "免费",
            1 => "VIP1",
            _ => "VIP2",
        };

        if let Some(filter) = &only {
            if !path.contains(filter.as_str()) {
                continue;
            }
        }

        // 免费档不需要令牌；VIP 档只有 --all + 有令牌时才探测
        if level > 0 && !use_token {
            skipped += 1;
            emit(
                markdown,
                path,
                level_name,
                "未探测",
                "-",
                "需要令牌（加 --all）",
            );
            continue;
        }

        let mut query = match build_query(get, &placeholders) {
            Ok(query) => query,
            Err(missing) => {
                // 预设里可能已经提供了该必填参数
                if preset_for(path).is_empty() {
                    skipped += 1;
                    emit(markdown, path, level_name, "未探测", "-", &missing);
                    continue;
                }
                Vec::new()
            }
        };
        for (key, value) in preset_for(path) {
            query.retain(|(k, _)| k != key);
            query.push(((*key).to_owned(), (*value).to_owned()));
        }
        match client.request::<Value>(path, &query).await {
            Ok(response) => {
                ok += 1;
                let kind = envelope_kind(response.time);
                let note = describe(&response.data);
                emit(markdown, path, level_name, "✅ 200", kind, &note);
            }
            Err(err) => {
                let note = err.message();
                match err.kind() {
                    jx3_api::error::ErrorKind::Business => {
                        failed += 1;
                        emit(
                            markdown,
                            path,
                            level_name,
                            "⚠️ 业务错误",
                            kind_of_error(&err),
                            &note,
                        );
                    }
                    _ => {
                        failed += 1;
                        emit(
                            markdown,
                            path,
                            level_name,
                            "❌ 调用失败",
                            kind_of_error(&err),
                            &note,
                        );
                    }
                }
            }
        }
    }

    if !markdown {
        println!("{}", "-".repeat(96));
        println!("汇总：成功 {ok} / 失败 {failed} / 未探测 {skipped}");
    }
    Ok(())
}

/// 每个接口的补充参数：让巡检拿到「成功响应」而不是「参数不正确」。
///
/// 值都是公开的游戏词汇（区服 / 心法 / 物品 / 榜单名），不含个人数据。
const PRESETS: &[(&str, &[(&str, &str)])] = &[
    ("/active/celebs", &[("name", "楚天社")]),
    ("/exam/search", &[("subject", "古琴"), ("limit", "3")]),
    ("/food/list", &[("name", "花间游")]),
    ("/home/flower", &[("name", "绣球花"), ("server", "长安城")]),
    ("/school/matrix", &[("kungfu", "花间游")]),
    ("/school/skills", &[("kungfu", "花间游")]),
    ("/school/talent", &[("kungfu", "花间游")]),
    ("/trial/bosses", &[("floor", "20")]),
    ("/rank/trials", &[("kungfu", "花间游")]),
    (
        "/rank/records",
        &[("name", "老江湖五十强"), ("server", "长安城")],
    ),
    (
        "/rank/guild",
        &[("name", "本周浩气五十强"), ("server", "长安城")],
    ),
    ("/rank/castle", &[("name", "不空关"), ("server", "长安城")]),
    (
        "/rank/battle",
        &[("name", "绝境名士录"), ("server", "长安城")],
    ),
    (
        "/rank/jianghu",
        &[("name", "江湖浪客榜"), ("server", "长安城")],
    ),
    (
        "/trade/item/records",
        &[("name", "金发·溶金卷波"), ("server", "长安城")],
    ),
    ("/trade/item/search", &[("name", "蝶金")]),
    ("/trade/records", &[("name", "蝶金"), ("server", "长安城")]),
    (
        "/trade/manufacture",
        &[("name", "蝶金"), ("server", "长安城")],
    ),
    ("/trade/wanbaolou", &[("id", "10001")]),
    ("/tieba/random", &[("tags", "818"), ("limit", "3")]),
    (
        "/tieba/item/records",
        &[("name", "金发·溶金卷波"), ("server", "长安城")],
    ),
    ("/tieba/item/sales", &[("name", "金发·溶金卷波")]),
    ("/event/statistics", &[("name", "黑白路")]),
    ("/event/strategy", &[("name", "黑白路")]),
    ("/fraud/detail", &[("uid", "1000001")]),
    (
        "/calcd/detail",
        &[
            ("server", "长安城"),
            ("kungfu", "花间游"),
            ("type", "秘境挑战"),
            ("name", "漓心"),
        ],
    ),
    (
        "/calcd/records",
        &[("server", "长安城"), ("kungfu", "花间游"), ("name", "漓心")],
    ),
    ("/role/achievement", &[("class", "1"), ("class_", "1")]),
];

/// 取某路径的预设参数。
fn preset_for(path: &str) -> &'static [(&'static str, &'static str)] {
    PRESETS
        .iter()
        .find(|(p, _)| *p == path)
        .map(|(_, params)| *params)
        .unwrap_or(&[])
}
/// 按需打印一行（文本或 Markdown）。
fn emit(markdown: bool, path: &str, level: &str, status: &str, envelope: &str, note: &str) {
    if markdown {
        println!("| `{path}` | {level} | {status} | {envelope} | {note} |");
    } else {
        println!("{path:<28} {level:>5}  {status:<9} {envelope:<8} {note}");
    }
}

/// 从规范里取参数，拼成查询串；缺必填参数时返回原因。
fn build_query(
    get: &Value,
    placeholders: &HashMap<&str, String>,
) -> Result<Vec<(String, String)>, String> {
    let mut query = Vec::new();
    let Some(params) = get.get("parameters").and_then(Value::as_array) else {
        return Ok(query);
    };

    for param in params {
        let name = param
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        // token / ticket 由 Client 注入或本示例不提供
        if name == "token" || name == "ticket" {
            continue;
        }
        let required = param
            .get("required")
            .and_then(Value::as_bool)
            .unwrap_or_default();
        let schema = param.get("schema").cloned().unwrap_or(Value::Null);

        let value = schema
            .get("default")
            .filter(|v| !v.is_null())
            .map(json_to_string)
            .or_else(|| placeholders.get(name).cloned());

        match value {
            Some(value) => query.push((name.to_owned(), value)),
            None if required => {
                return Err(format!(
                    "缺少必填参数 `{name}`，请用 --server / --name 提供"
                ));
            }
            None => {}
        }
    }
    Ok(query)
}

/// JSON 标量转查询串。
fn json_to_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// 推断信封类型：v1 没有 `time` 字段（归一化后为 0），v2 通常带时间戳。
///
/// 注意：v2 响应若恰好不带 `time` 也会显示为 v1，仅作为肉眼参考。
fn envelope_kind(time: i64) -> &'static str {
    if time == 0 { "v1" } else { "v2" }
}

/// 描述 data 的形状，便于肉眼核对。
fn describe(data: &Option<Value>) -> String {
    match data {
        None => "data 为空".to_owned(),
        Some(Value::Array(items)) => {
            let keys = items
                .first()
                .and_then(Value::as_object)
                .map(|map| map.keys().take(6).cloned().collect::<Vec<_>>().join(","))
                .unwrap_or_default();
            format!("数组 {} 项；字段 {keys}", items.len())
        }
        Some(Value::Object(map)) => {
            let keys = map.keys().take(6).cloned().collect::<Vec<_>>().join(",");
            format!("对象 {} 字段；{}", map.len(), keys)
        }
        Some(other) => format!("标量 {}", other),
    }
}

fn kind_of_error(err: &jx3_api::Error) -> &'static str {
    use jx3_api::error::ErrorKind;
    match err.kind() {
        ErrorKind::Network => "网络",
        ErrorKind::Http => "HTTP",
        ErrorKind::Business => "业务",
        ErrorKind::Decode => "解析",
        ErrorKind::Local => "本地",
    }
}

/// 读取配置：进程环境变量优先，其次仓库根目录 `.env`。
fn var(key: &str) -> Option<String> {
    if let Ok(value) = std::env::var(key) {
        let value = value.trim().to_owned();
        if !value.is_empty() {
            return Some(value);
        }
    }
    dotenv().get(key).cloned()
}

/// 解析仓库根目录的 `.env`（不存在时返回空表）。
fn dotenv() -> &'static HashMap<String, String> {
    use std::sync::OnceLock;
    static DOTENV: OnceLock<HashMap<String, String>> = OnceLock::new();
    DOTENV.get_or_init(|| {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
        let Ok(text) = std::fs::read_to_string(path) else {
            return HashMap::new();
        };
        text.lines()
            .filter_map(|line| {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    return None;
                }
                let (key, value) = line.split_once('=')?;
                Some((
                    key.trim().to_owned(),
                    value.trim().trim_matches('"').trim_matches('\'').to_owned(),
                ))
            })
            .collect()
    })
}
