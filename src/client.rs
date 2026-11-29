//! HTTP 客户端与构造器。

use std::sync::{Arc, RwLock};
use std::time::Duration;

use reqwest::Client as HttpClient;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::error::{Error, Result};
use crate::redact::redact;
use crate::response::{ApiResponse, Envelope, snippet};

/// 默认的 API 根地址。
pub const DEFAULT_BASE_URL: &str = "https://www.jx3api.com";

/// 默认请求超时。
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// 默认的 `User-Agent`。
pub const DEFAULT_USER_AGENT: &str = concat!("jx3-api/", env!("CARGO_PKG_VERSION"));

/// JX3API 的同步门面。
///
/// 按业务域拆成若干子句柄，例如：
///
/// ```no_run
/// use jx3_api::Client;
///
/// # async fn demo() -> Result<(), Box<dyn std::error::Error>> {
/// let client = Client::builder().token("jx3api::xxxx").build()?;
/// let calendar = client.active().calendar(Default::default()).await?;
/// println!("{calendar:?}");
/// # Ok(())
/// # }
/// ```
///
/// `Client` 可克隆、可跨线程共享，内部共享同一个连接池。
#[derive(Debug, Clone)]
pub struct Client {
    inner: Arc<Inner>,
}

/// 客户端内部状态，由各业务域句柄共享。
#[derive(Debug)]
pub(crate) struct Inner {
    http: HttpClient,
    base_url: String,
    token: RwLock<Option<String>>,
    ticket: RwLock<Option<String>>,
}

impl Client {
    /// 用默认配置创建客户端（无 token，只能访问免费接口）。
    ///
    /// # Errors
    ///
    /// 底层 HTTP 客户端初始化失败时返回 [`Error::Http`]。
    pub fn new() -> Result<Self> {
        Self::builder().build()
    }

    /// 用指定 token 创建客户端。
    ///
    /// # Errors
    ///
    /// 底层 HTTP 客户端初始化失败时返回 [`Error::Http`]。
    pub fn with_token(token: impl Into<String>) -> Result<Self> {
        Self::builder().token(token).build()
    }

    /// 创建构造器。
    pub fn builder() -> ClientBuilder {
        ClientBuilder::new()
    }

    /// 内部句柄。
    pub(crate) fn inner(&self) -> Arc<Inner> {
        Arc::clone(&self.inner)
    }

    /// 当前使用的 API 根地址。
    pub fn base_url(&self) -> &str {
        &self.inner.base_url
    }

    /// 当前使用的站点令牌。
    pub fn token(&self) -> Option<String> {
        self.inner.token().clone()
    }

    /// 运行时替换站点令牌。
    pub fn set_token(&self, token: Option<String>) {
        self.inner.set_token(token);
    }

    /// 当前使用的推栏 Ticket。
    pub fn ticket(&self) -> Option<String> {
        self.inner.ticket().clone()
    }

    /// 运行时替换推栏 Ticket。
    pub fn set_ticket(&self, ticket: Option<String>) {
        self.inner.set_ticket(ticket);
    }

    /// 调用任意接口并返回完整响应包络。
    ///
    /// 适用于本 SDK 尚未封装的接口：`path` 形如 `/active/calendar`。
    ///
    /// # Errors
    ///
    /// 网络异常、响应无法解析，或服务端返回非 `200` 的业务码。
    pub async fn request<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &impl Serialize,
    ) -> Result<ApiResponse<T>> {
        let parsed = self.inner.request_parsed(path, query).await?;
        let data = match parsed.data {
            Value::Null => None,
            raw => Some(serde_json::from_value(raw)?),
        };
        Ok(ApiResponse {
            code: parsed.code,
            msg: parsed.msg,
            data,
            time: parsed.time,
        })
    }

    /// 调用任意接口并直接返回 `data`。
    ///
    /// # Errors
    ///
    /// 网络异常、响应无法解析，或服务端返回非 `200` 的业务码。
    pub async fn get<T: DeserializeOwned>(&self, path: &str, query: &impl Serialize) -> Result<T> {
        let parsed = self.inner.request_parsed(path, query).await?;
        serde_json::from_value(parsed.data).map_err(Error::from)
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new().expect("默认 HTTP 客户端初始化失败")
    }
}

impl Inner {
    /// 拼接完整 URL，并把 token / ticket 注入查询串。
    fn build_url(&self, path: &str, query: &impl Serialize) -> Result<String> {
        let mut query_string =
            serde_urlencoded::to_string(query).map_err(|err| Error::Encode(err.to_string()))?;

        if let Some(token) = self.token() {
            if !query_string.contains("token=") {
                push_pair(&mut query_string, "token", &token);
            }
        }
        if let Some(ticket) = self.ticket() {
            if !query_string.contains("ticket=") {
                push_pair(&mut query_string, "ticket", &ticket);
            }
        }

        let mut url = self.build_url_plain(path);
        if !query_string.is_empty() {
            url.push('?');
            url.push_str(&query_string);
        }
        Ok(url)
    }

    /// 发起 GET 请求并把 `data` 字段解析成 `T`。
    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &impl Serialize,
    ) -> Result<T> {
        let parsed = self.request_parsed(path, query).await?;
        serde_json::from_value(parsed.data).map_err(Error::from)
    }

    /// 发起 GET 请求并按**列表**解析 `data`。
    ///
    /// 与 [`Inner::get`] 的区别：`data` 为 `null` 时视为「空列表」而不是解析错误。
    /// 上游在「当前没有排期 / 记录」时会返回 `{"status":200,"detail":null}`，
    /// 这属于正常空态，不应让调用方看到 `Error::Decode`。
    pub(crate) async fn get_list<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &impl Serialize,
    ) -> Result<Vec<T>> {
        let parsed = self.request_parsed(path, query).await?;
        null_to_empty(parsed.data)
    }

    /// 发起 GET 请求并返回已解析的业务包络。
    pub(crate) async fn request_parsed(
        &self,
        path: &str,
        query: &impl Serialize,
    ) -> Result<Envelope> {
        let url = self.build_url(path, query)?;
        let response = self
            .http
            .get(&url)
            .headers(self.auth_headers())
            .send()
            .await
            .map_err(|err| network_error(err, &url))?;
        read_parsed(path, response).await
    }

    /// 发起 `POST` 请求（JSON 请求体）并把业务数据解析成 `T`。
    ///
    /// 目前仅用于 `/token/stats`：该接口把令牌放在**请求体**里，且不走
    /// 「token 注入查询串」的通道，因此这里不复用 [`Inner::build_url`]。
    pub(crate) async fn post_json<T: DeserializeOwned>(
        &self,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T> {
        let url = self.build_url_plain(path);
        let response = self
            .http
            .post(&url)
            .headers(self.auth_headers())
            .json(body)
            .send()
            .await
            .map_err(|err| network_error(err, &url))?;
        let parsed = read_parsed(path, response).await?;
        serde_json::from_value(parsed.data).map_err(Error::from)
    }

    /// 鉴权请求头。
    ///
    /// 自 2026-11 起官方规范把 `token` 声明为 **header**（`token: <令牌>`）；
    /// 同时旧的 query 注入仍然被服务端接受，两者都发可兼容新旧入口。
    fn auth_headers(&self) -> reqwest::header::HeaderMap {
        let mut headers = reqwest::header::HeaderMap::new();
        if let Some(token) = self.token() {
            if let Ok(value) = reqwest::header::HeaderValue::from_str(&token) {
                headers.insert("token", value);
            }
        }
        headers
    }
    /// 仅拼接根地址与路径（不附加任何查询参数）。
    fn build_url_plain(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.base_url.trim_end_matches('/'),
            path.trim_start_matches('/')
        )
    }

    /// 当前令牌（供 [`crate::api::token`] 读取）。
    pub(crate) fn token(&self) -> Option<String> {
        self.token.read().ok().and_then(|guard| guard.clone())
    }

    fn set_token(&self, token: Option<String>) {
        if let Ok(mut guard) = self.token.write() {
            *guard = token;
        }
    }

    fn ticket(&self) -> Option<String> {
        self.ticket.read().ok().and_then(|guard| guard.clone())
    }

    fn set_ticket(&self, ticket: Option<String>) {
        if let Ok(mut guard) = self.ticket.write() {
            *guard = ticket;
        }
    }
}

/// 读取响应并归一化包络。
async fn read_parsed(path: &str, response: reqwest::Response) -> Result<Envelope> {
    let status = response.status().as_u16();
    let body = response.text().await?;
    parse_body(path, status, body)
}

/// 解析响应体：归一化上游的两种包络，并按 [`Error`] 的类别报错。
///
/// * v1（`www.jx3api.com` 当前）：`{ "status": 200, "detail": … }`
/// * v2（历史格式）：`{ "code": 200, "msg": "success", "data": …, "time": … }`
///
/// 判定规则是「有 `status` 且没有 `code` 按 v1；有 `code` 按 v2；都没有 → 未知包络」。
/// 归一化逻辑与 [`ApiResponse`] 的反序列化共用 [`Envelope::from_value`]，两条入口语义一致。
///
/// 错误体一律经过 [`redact`]，保证错误里不出现明文令牌。
pub(crate) fn parse_body(path: &str, http_status: u16, body: String) -> Result<Envelope> {
    let value: Value = match serde_json::from_str(&body) {
        Ok(value) => value,
        Err(err) => {
            if (200..300).contains(&http_status) {
                return Err(Error::Decode(err));
            }
            return Err(Error::HttpStatus {
                status: http_status,
                body: redact(&snippet(&body)),
            });
        }
    };

    // json 合法但不是任何已知包络：带原文片段报错，而不是猜成「业务码 0」。
    let Some(envelope) = Envelope::from_value(&value) else {
        return Err(Error::UnexpectedEnvelope {
            path: path.to_owned(),
            snippet: redact(&snippet(&body)),
        });
    };

    if envelope.code != 200 {
        return Err(Error::Api {
            code: envelope.code,
            msg: envelope.msg,
            path: path.to_owned(),
        });
    }

    Ok(envelope)
}

/// 把 reqwest 的传输层错误翻译成可读的中文 [`Error::Network`]。
///
/// `Display` 形如「域名解析失败：api.jx3api.com」，可直接展示给终端用户；
/// 无法归类时退回 [`Error::Http`] 以保留原始 `source` 链。
fn network_error(err: reqwest::Error, url: &str) -> Error {
    let host = host_of(url);
    let chain = source_chain(&err);
    let detail = Some(redact(&snippet(chain.trim())));

    let classify = |message: &str| Error::Network {
        host: host.clone(),
        message: message.to_owned(),
        detail: detail.clone(),
    };

    if err.is_timeout() {
        return classify("请求超时");
    }

    if is_tls_failure(&chain) {
        // 证书库读不到 / 根证书不匹配 / 握手失败 —— 下游最需要区分的场景
        let message = if chain.contains("certificate store")
            || chain.contains("certificate_store")
            || chain.contains("os error 5")
        {
            "证书校验失败（系统证书库不可读）"
        } else {
            "证书校验失败"
        };
        return classify(message);
    }

    if err.is_connect() {
        let message = if is_dns_failure(&chain) {
            "域名解析失败"
        } else if chain.contains("refused") {
            "连接被拒绝"
        } else {
            "连接失败"
        };
        return classify(message);
    }

    if err.is_request() {
        return classify("请求发送失败");
    }

    Error::Http(err)
}

/// 关键字判断：是否域名解析失败。
fn is_dns_failure(chain: &str) -> bool {
    let chain = chain.to_ascii_lowercase();
    [
        "dns",
        "lookup address",
        "name or service not known",
        "nodename nor servname",
        "no address found",
    ]
    .iter()
    .any(|needle| chain.contains(needle))
}

/// 关键字判断：是否 TLS / 证书问题。
fn is_tls_failure(chain: &str) -> bool {
    let chain = chain.to_ascii_lowercase();
    [
        "certificate",
        "unknownissuer",
        "invalid peer certificate",
        "handshake",
        "tls alert",
        "certificate store",
    ]
    .iter()
    .any(|needle| chain.contains(needle))
}

/// 把可能为 `null` 的 JSON 数据解析成列表：`null` → 空列表。
fn null_to_empty<T: DeserializeOwned>(data: Value) -> Result<Vec<T>> {
    if data.is_null() {
        return Ok(Vec::new());
    }
    serde_json::from_value(data).map_err(Error::from)
}

/// 把错误及其 `source` 链拼成一段文本，便于判断与展示。
fn source_chain(err: &reqwest::Error) -> String {
    let mut text = String::new();
    let mut current: Option<&(dyn std::error::Error + 'static)> = Some(err);
    while let Some(item) = current {
        text.push_str(&item.to_string());
        text.push(' ');
        current = item.source();
    }
    text.trim().to_owned()
}

/// 从 URL 里取出主机（含端口），用于错误信息。
fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_owned()
}

fn push_pair(query: &mut String, key: &str, value: &str) {
    let encoded = serde_urlencoded::to_string([(key, value)]).unwrap_or_default();
    if encoded.is_empty() {
        return;
    }
    if !query.is_empty() {
        query.push('&');
    }
    query.push_str(&encoded);
}

/// [`Client`] 的构造器。
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    base_url: String,
    token: Option<String>,
    ticket: Option<String>,
    timeout: Duration,
    user_agent: String,
    http: Option<HttpClient>,
}

impl ClientBuilder {
    /// 创建构造器（全部使用默认值）。
    pub fn new() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_owned(),
            token: None,
            ticket: None,
            timeout: DEFAULT_TIMEOUT,
            user_agent: DEFAULT_USER_AGENT.to_owned(),
            http: None,
        }
    }

    /// 设置 API 根地址，默认为 `https://www.jx3api.com`。
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// 设置站点令牌，用于访问免费以外的接口。
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// 设置推栏 Ticket，用于访问心法、名剑等需要推栏鉴权的接口。
    pub fn ticket(mut self, ticket: impl Into<String>) -> Self {
        self.ticket = Some(ticket.into());
        self
    }

    /// 设置请求超时，默认 30 秒。
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// 设置 `User-Agent`。
    pub fn user_agent(mut self, user_agent: impl Into<String>) -> Self {
        self.user_agent = user_agent.into();
        self
    }

    /// 使用自定义的 `reqwest` 客户端（例如配置代理、自签证书等）。
    pub fn http_client(mut self, http: HttpClient) -> Self {
        self.http = Some(http);
        self
    }

    /// 构建 [`Client`]。
    ///
    /// # Errors
    ///
    /// 底层 HTTP 客户端初始化失败时返回 [`Error::Http`]。
    pub fn build(self) -> Result<Client> {
        let http = match self.http {
            Some(http) => http,
            None => {
                let mut builder = HttpClient::builder().timeout(self.timeout);

                // TLS 后端由 crate 的 feature 决定。两个 feature 同时启用时
                // （例如 `--all-features`）保持 reqwest 的默认选择（native-tls），
                // 这样与 tokio-tungstenite 的优先级一致，HTTP 与 WebSocket 不会分叉。
                #[cfg(all(feature = "rustls-tls", not(feature = "native-tls")))]
                {
                    builder = builder.use_rustls_tls();
                }
                #[cfg(all(feature = "native-tls", not(feature = "rustls-tls")))]
                {
                    builder = builder.use_native_tls();
                }

                if let Ok(value) = reqwest::header::HeaderValue::from_str(&self.user_agent) {
                    builder = builder.default_headers({
                        let mut headers = reqwest::header::HeaderMap::new();
                        headers.insert(reqwest::header::USER_AGENT, value);
                        headers
                    });
                }
                builder.build()?
            }
        };

        let inner = Inner {
            http,
            base_url: self.base_url,
            token: RwLock::new(self.token),
            ticket: RwLock::new(self.ticket),
        };

        Ok(Client {
            inner: Arc::new(inner),
        })
    }
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_defaults() {
        let client = Client::builder().build().unwrap();
        assert_eq!(client.base_url(), DEFAULT_BASE_URL);
        assert!(client.token().is_none());
        assert!(client.ticket().is_none());
    }

    #[test]
    fn token_can_be_replaced_at_runtime() {
        let client = Client::builder().token("abc").build().unwrap();
        assert_eq!(client.token().as_deref(), Some("abc"));
        client.set_token(Some("def".into()));
        assert_eq!(client.token().as_deref(), Some("def"));
        client.set_token(None);
        assert!(client.token().is_none());
    }

    #[test]
    fn url_contains_token_and_ticket() {
        let client = Client::builder()
            .token("jx3api::abc")
            .ticket("tk")
            .build()
            .unwrap();
        let inner = client.inner();
        let url = inner
            .build_url("/active/calendar", &vec![("num", "1")])
            .unwrap();
        assert!(url.starts_with("https://www.jx3api.com/active/calendar?"));
        assert!(url.contains("num=1"));
        assert!(url.contains("token=jx3api"));
        assert!(url.contains("ticket=tk"));
    }

    #[test]
    fn base_url_trailing_slash_is_stripped() {
        let client = Client::builder()
            .base_url("https://example.com/")
            .build()
            .unwrap();
        let url = client
            .inner()
            .build_url("/active/calendar", &Vec::<(String, String)>::new())
            .unwrap();
        assert_eq!(url, "https://example.com/active/calendar");
    }
    // ---- 包络解析：兼容 2026-11-20 前后的两种响应格式 ----

    #[test]
    fn parses_legacy_envelope() {
        let body = r#"{"code":200,"msg":"success","data":{"date":"2026-11-08"},"time":1794106931}"#;
        let parsed =
            parse_body("/active/calendar", 200, body.to_owned()).expect("旧包络应解析成功");
        assert_eq!(parsed.code, 200);
        assert_eq!(parsed.msg, "success");
        assert_eq!(parsed.time, 1_794_106_931);
        assert_eq!(parsed.data["date"], "2026-11-08");
    }

    #[test]
    fn parses_new_status_detail_envelope() {
        // 2026-11-20 起站点改为 { status, detail }，且不再返回 time。
        let body = r#"{"status":200,"detail":{"date":"2026-11-20","war":"大战！英雄南山马场"}}"#;
        let parsed =
            parse_body("/active/calendar", 200, body.to_owned()).expect("新包络应解析成功");
        assert_eq!(parsed.code, 200);
        assert!(parsed.msg.is_empty(), "成功响应没有错误描述");
        assert_eq!(parsed.time, 0, "新包络不返回 time");
        assert_eq!(parsed.data["war"], "大战！英雄南山马场");
    }

    #[test]
    fn new_envelope_error_uses_detail_as_message() {
        let body = r#"{"status":404,"detail":"令牌不存在"}"#;
        match parse_body("/token/stats", 200, body.to_owned()) {
            Err(Error::Api { code, msg, path }) => {
                assert_eq!(code, 404);
                assert_eq!(msg, "令牌不存在");
                assert_eq!(path, "/token/stats");
            }
            other => panic!("应映射为 Error::Api，实际 {other:?}"),
        }
    }

    #[test]
    fn legacy_envelope_error_uses_msg() {
        let body = r#"{"code":400,"msg":"参数 [name] 不能为空","data":{}}"#;
        match parse_body("/role/detail", 200, body.to_owned()) {
            Err(Error::Api { code, msg, .. }) => {
                assert_eq!(code, 400);
                assert_eq!(msg, "参数 [name] 不能为空");
            }
            other => panic!("应映射为 Error::Api，实际 {other:?}"),
        }
    }

    #[test]
    fn non_json_body_maps_by_http_status() {
        // 非 2xx 且不是 JSON → HttpStatus
        match parse_body("/x", 502, "<html>bad gateway</html>".to_owned()) {
            Err(Error::HttpStatus { status, body }) => {
                assert_eq!(status, 502);
                assert!(body.contains("bad gateway"));
            }
            other => panic!("应映射为 Error::HttpStatus，实际 {other:?}"),
        }
        // 2xx 但不是 JSON → Decode
        match parse_body("/x", 200, "not json".to_owned()) {
            Err(Error::Decode(_)) => {}
            other => panic!("应映射为 Error::Decode，实际 {other:?}"),
        }
    }

    #[test]
    fn new_envelope_null_detail_yields_null_data() {
        let body = r#"{"status":200,"detail":null}"#;
        let parsed = parse_body("/x", 200, body.to_owned()).expect("应解析成功");
        assert_eq!(parsed.data, Value::Null);
    }

    #[test]
    fn unknown_envelope_maps_to_unexpected_envelope() {
        // 合法 JSON，但没有 status 也没有 code：不能猜成「业务码 0」。
        match parse_body("/x", 200, r#"{"hello":"world"}"#.to_owned()) {
            Err(err @ Error::UnexpectedEnvelope { .. }) => {
                assert_eq!(err.kind(), crate::error::ErrorKind::Decode);
                assert!(err.to_string().contains("hello"), "{err}");
            }
            other => panic!("应映射为 UnexpectedEnvelope，实际 {other:?}"),
        }
    }

    #[test]
    fn http_status_body_is_redacted_and_truncated() {
        let long = "x".repeat(400);
        let body = format!(r#"<html>token=jx3api::secret123 {long}</html>"#);
        match parse_body("/x", 502, body) {
            Err(Error::HttpStatus { status, body }) => {
                assert_eq!(status, 502);
                assert!(!body.contains("secret123"), "响应体应脱敏：{body}");
                assert!(body.chars().count() <= 201, "响应体应截断：{body}");
            }
            other => panic!("应映射为 HttpStatus，实际 {other:?}"),
        }
    }

    #[test]
    fn host_of_extracts_host_and_port() {
        assert_eq!(host_of("https://www.jx3api.com/a/b?c=1"), "www.jx3api.com");
        assert_eq!(host_of("http://127.0.0.1:8080/x"), "127.0.0.1:8080");
        assert_eq!(host_of("https://api.jx3api.com"), "api.jx3api.com");
        assert_eq!(host_of("not-a-url"), "not-a-url");
    }

    #[test]
    fn error_display_never_leaks_token() {
        // 业务错误 / 未知包络 / HTTP 错误路径里的文本都应已脱敏。
        let err = Error::Api {
            code: 404,
            msg: "Not Found".into(),
            path: "/server/status".into(),
        };
        assert!(!err.to_string().contains("jx3api::"));

        let masked = crate::redact::redact("https://h/p?token=jx3api::abcdef123456&a=1");
        assert!(!masked.contains("abcdef123456"), "{masked}");
    }
    #[test]
    fn null_data_becomes_empty_list() {
        let empty: Vec<serde_json::Value> = null_to_empty(Value::Null).expect("null 应转为空列表");
        assert!(empty.is_empty());

        let items: Vec<serde_json::Value> =
            null_to_empty(serde_json::json!([{"a":1}])).expect("数组应正常解析");
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn network_error_classification_keywords() {
        assert!(is_dns_failure(
            "dns error: failed to lookup address information"
        ));
        assert!(is_dns_failure("Name or service not known"));
        assert!(!is_dns_failure("connection refused"));

        assert!(is_tls_failure("invalid peer certificate: UnknownIssuer"));
        assert!(is_tls_failure(
            "failed to open current user certificate store: 拒绝访问。"
        ));
        assert!(!is_tls_failure("dns error"));
    }
    #[test]
    fn network_detail_is_redacted() {
        // reqwest 的部分错误会把 URL 带进 Display，而我们的 URL 含 token。
        let chain = "error sending request for url (https://www.jx3api.com/role/detail?server=x&token=jx3api%3A%3Asecret123)";
        let detail = redact(&snippet(chain));
        assert!(
            !detail.contains("secret123"),
            "底层原因也必须脱敏：{detail}"
        );
    }
    #[test]
    fn celebs_null_detail_becomes_empty_list() {
        // 下游真实场景：{"status":200,"detail":null} 应得到空列表，而不是 Decode 错误。
        let parsed = parse_body(
            "/active/celebs",
            200,
            r#"{"status":200,"detail":null}"#.to_owned(),
        )
        .expect("包络应解析成功");
        let items: Vec<serde_json::Value> = null_to_empty(parsed.data).expect("null 不应报错");
        assert!(items.is_empty());
    }
}
