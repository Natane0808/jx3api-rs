//! 敏感信息脱敏。
//!
//! 令牌与推栏 ticket 可能出现在 URL 查询串、JSON 请求体或上游的错误描述里。
//! 本模块提供 [`redact`]，在把文本写进错误信息、日志或报告之前先做掩码。
//!
//! 规则（无正则依赖，纯字符扫描）：
//!
//! * `token=…` / `ticket=…`（查询串形态）→ 值替换为 `***`；
//! * `"token":"…"` / `'ticket': '…'`（JSON / JS 形态）→ 值替换为 `***`；
//! * 任何位置裸露的 `jx3api::<字母数字>` → 替换为 `jx3api::****`。
//!
//! ```rust
//! use jx3_api::redact::redact;
//!
//! let url = "https://www.jx3api.com/role/detail?server=x&token=jx3api::secret123&name=y";
//! let masked = redact(url);
//! assert!(!masked.contains("secret123"));
//! assert!(masked.contains("server=x"), "非敏感参数应保留");
//! ```

/// 被识别的敏感键名（小写比较）。
const SENSITIVE_KEYS: [&str; 2] = ["token", "ticket"];

/// 裸令牌前缀。
const TOKEN_PREFIX: &str = "jx3api::";

/// 把文本里的令牌 / ticket 替换成掩码。
pub fn redact(input: &str) -> String {
    let masked = mask_keyed_values(input);
    mask_bare_tokens(&masked)
}

/// 判断 `c` 能否作为键名的一部分（用于词边界判断）。
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// 跳过空白。
fn skip_ws(chars: &[char], mut i: usize) -> usize {
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    i
}

/// 从 `start` 起匹配敏感键，返回 `(键结束位置, 分隔符位置)`。
fn match_sensitive_key(chars: &[char], start: usize) -> Option<(usize, usize)> {
    // 词边界：前一个字符不能是单词字符
    if start > 0 && is_word_char(chars[start - 1]) {
        return None;
    }
    for key in SENSITIVE_KEYS {
        let key_chars: Vec<char> = key.chars().collect();
        let end = start + key_chars.len();
        if end > chars.len() {
            continue;
        }
        if !chars[start..end]
            .iter()
            .zip(&key_chars)
            .all(|(a, b)| a.eq_ignore_ascii_case(b))
        {
            continue;
        }
        // 键名可能带引号："token": / 'token' :
        let mut after_key = end;
        if after_key < chars.len() && (chars[after_key] == '"' || chars[after_key] == '\'') {
            after_key += 1;
        }
        let sep = skip_ws(chars, after_key);
        if sep < chars.len() && (chars[sep] == '=' || chars[sep] == ':') {
            return Some((end, sep));
        }
    }
    None
}

/// 把 `key=value` / `"key":"value"` 里的 value 掩码。
fn mask_keyed_values(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < chars.len() {
        let Some((_key_end, sep)) = match_sensitive_key(&chars, i) else {
            out.push(chars[i]);
            i += 1;
            continue;
        };

        // 输出 key 与分隔符（含中间空白）
        for c in &chars[i..=sep] {
            out.push(*c);
        }

        let mut j = skip_ws(&chars, sep + 1);
        out.extend(chars[sep + 1..j].iter());

        // 值：带引号则到匹配引号为止，否则到终止符为止
        let (value_start, value_end, quote) =
            if j < chars.len() && (chars[j] == '"' || chars[j] == '\'') {
                let quote = chars[j];
                let start = j + 1;
                let mut k = start;
                while k < chars.len() && chars[k] != quote {
                    k += 1;
                }
                (start, k, Some(quote))
            } else {
                let start = j;
                let mut k = start;
                while k < chars.len()
                    && !matches!(chars[k], '&' | '"' | '\'' | ',' | '}' | ']' | ';')
                    && !chars[k].is_whitespace()
                {
                    k += 1;
                }
                (start, k, None)
            };

        if value_end > value_start {
            out.push_str("***");
        }
        if let Some(quote) = quote {
            out.push(quote);
        }
        j = value_end + usize::from(quote.is_some());
        i = j.max(i + 1);
    }

    out
}

/// 把裸露的 `jx3api::xxxx` 掩码。
fn mask_bare_tokens(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;

    while let Some(pos) = rest.find(TOKEN_PREFIX) {
        let (head, tail) = rest.split_at(pos);
        out.push_str(head);
        out.push_str(TOKEN_PREFIX);

        let after = &tail[TOKEN_PREFIX.len()..];
        let value_len = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .map(char::len_utf8)
            .sum::<usize>();
        let (value, remainder) = after.split_at(value_len);

        // 已经掩码过的不重复处理
        if value.is_empty() || value.contains("****") {
            out.push_str(value);
        } else {
            out.push_str("****");
        }
        rest = remainder;
    }

    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_query_parameters() {
        let url = "https://www.jx3api.com/role/detail?server=x&token=jx3api::secret123&name=y";
        let out = redact(url);
        assert!(!out.contains("secret123"), "令牌必须被掩码：{out}");
        assert!(out.contains("server=x"));
        assert!(out.contains("name=y"));
        assert!(out.contains("token="));
    }

    #[test]
    fn masks_json_bodies() {
        let body = r#"{"token":"jx3api::deadbeef","text":"hi"}"#;
        let out = redact(body);
        assert!(!out.contains("deadbeef"), "令牌必须被掩码：{out}");
        assert!(out.contains(r#""text":"hi""#));
    }

    #[test]
    fn masks_ticket_and_spaced_forms() {
        let cases = [
            ("ticket=abc123", "abc123"),
            (r#""ticket": "abc123""#, "abc123"),
            ("ticket : abc123", "abc123"),
            ("TOKEN=abc123", "abc123"),
        ];
        for (input, secret) in cases {
            let out = redact(input);
            assert!(!out.contains(secret), "未掩码 {input} -> {out}");
        }
    }

    #[test]
    fn masks_bare_tokens() {
        let out = redact("上游返回 jx3api::0606abcd1234 已失效");
        assert!(!out.contains("0606abcd1234"), "{out}");
        assert!(out.contains(TOKEN_PREFIX));
        assert!(out.contains("已失效"));
    }

    #[test]
    fn leaves_plain_text_untouched() {
        let input = "接口 [/active/calendar] 返回错误 [404]: Not Found";
        assert_eq!(redact(input), input);
    }

    #[test]
    fn keeps_url_structure() {
        let out = redact("https://h/p?a=1&token=xyz&b=2");
        assert!(out.starts_with("https://h/p?a=1&token="));
        assert!(out.ends_with("&b=2"), "{out}");
    }
}
