//! 错误类型定义。

/// 本 crate 统一使用的 `Result` 别名。
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// 错误的粗分类，便于调用方按类处理而不必穷举变体。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// 网络层失败：连接被拒、域名解析失败、超时。
    Network,
    /// HTTP 状态码异常（非 2xx，且响应体不是业务包络）。
    Http,
    /// 上游业务错误：`status` / `code` 不为 `200`；`message()` 可直接展示给用户。
    Business,
    /// 解析失败：非法 JSON、未知包络、字段类型与模型不符。
    Decode,
    /// 本地校验失败：缺少令牌、空数据、查询参数序列化失败。
    Local,
}

/// SDK 返回的错误。
///
/// 按 [`ErrorKind`] 分为五类：
///
/// * [`ErrorKind::Network`] —— [`Error::Network`] / [`Error::Http`]；
/// * [`ErrorKind::Http`] —— [`Error::HttpStatus`]；
/// * [`ErrorKind::Business`] —— [`Error::Api`]（`message()` 是上游原话，可直接上屏）；
/// * [`ErrorKind::Decode`] —— [`Error::Decode`] / [`Error::UnexpectedEnvelope`]；
/// * [`ErrorKind::Local`] —— [`Error::MissingToken`] / [`Error::EmptyData`] / [`Error::Encode`]。
///
/// 所有 `Display` 都保证**不含明文令牌**（构造时已用
/// [`redact`](crate::redact) 处理响应体片段）。
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// 网络层失败：连接被拒、域名解析失败、超时、证书校验失败等。
    ///
    /// `message` 是可直接展示的中文分类（例如「域名解析失败」「证书校验失败」），
    /// `host` 是目标主机，`detail` 是**已脱敏**的底层原因（来自 reqwest / TLS 的
    /// `source` 链，便于排障；可能为 `None`）。
    #[error("{message}：{host}{}", detail.as_deref().map(|d| format!("（{d}）")).unwrap_or_default())]
    Network {
        /// 目标主机（例如 `api.jx3api.com`）。
        host: String,
        /// 中文描述，例如「域名解析失败」「证书校验失败」「请求超时」。
        message: String,
        /// 底层原因（已脱敏、已截断）。用于排障，不保证稳定格式。
        detail: Option<String>,
    },

    /// HTTP 请求失败（未能归类到 [`Error::Network`] 的传输层错误）。
    #[error("HTTP 请求失败: {0}")]
    Http(#[from] reqwest::Error),

    /// HTTP 状态码不是 2xx，且响应体不是标准业务包络。
    #[error("HTTP 状态码异常 {status}: {body}")]
    HttpStatus {
        /// HTTP 状态码。
        status: u16,
        /// 原始响应体（已脱敏、已截断）。
        body: String,
    },

    /// 响应体不是合法 JSON，或字段与期望的类型不匹配。
    #[error("响应解析失败: {0}")]
    Decode(#[from] serde_json::Error),

    /// 响应体是合法 JSON，但既没有 `status` 也没有 `code`，无法识别为任何包络。
    #[error("接口 [{path}] 的响应不是已知的包络格式：{snippet}")]
    UnexpectedEnvelope {
        /// 接口路径。
        path: String,
        /// 响应体片段（已脱敏、已截断到 200 字）。
        snippet: String,
    },

    /// 查询参数序列化失败。
    #[error("查询参数序列化失败: {0}")]
    Encode(String),

    /// 服务端返回了业务错误码。
    #[error("接口 [{path}] 返回错误 [{code}]: {msg}")]
    Api {
        /// 业务错误码，非 200。
        code: i32,
        /// 服务端错误描述（上游原话，可直接展示）。
        msg: String,
        /// 出错的接口路径。
        path: String,
    },

    /// 接口返回了 `null` 数据，而调用方期望的是非空类型。
    #[error("接口 [{path}] 未返回数据")]
    EmptyData {
        /// 接口路径。
        path: String,
    },

    /// 调用前本地校验失败：该接口必须提供站点令牌，但 [`Client`](crate::Client)
    /// 上未配置，或显式传入的令牌为空。
    #[error("接口 [{path}] 需要站点令牌，请先通过 Client::builder().token(..) 配置")]
    MissingToken {
        /// 接口路径。
        path: String,
    },
}

impl Error {
    /// 错误的粗分类。
    pub fn kind(&self) -> ErrorKind {
        match self {
            Error::Network { .. } | Error::Http(_) => ErrorKind::Network,
            Error::HttpStatus { .. } => ErrorKind::Http,
            Error::Api { .. } => ErrorKind::Business,
            Error::Decode(_) | Error::UnexpectedEnvelope { .. } => ErrorKind::Decode,
            Error::Encode(_) | Error::EmptyData { .. } | Error::MissingToken { .. } => {
                ErrorKind::Local
            }
        }
    }

    /// 取得业务错误码；网络层错误没有业务码时返回 `None`。
    pub fn code(&self) -> Option<i32> {
        match self {
            Error::Api { code, .. } => Some(*code),
            Error::HttpStatus { status, .. } => Some(i32::from(*status)),
            _ => None,
        }
    }

    /// 取得可直接展示给用户的中文描述。
    ///
    /// * 业务错误 → 上游原话（例如 `Not Found` / `令牌不存在`）；
    /// * 网络错误 → 「域名解析失败 / 连接被拒绝 / 请求超时」等；
    /// * 其余 → 错误自身的 `Display`。
    pub fn message(&self) -> String {
        match self {
            Error::Api { msg, .. } => msg.clone(),
            Error::Network {
                message,
                host,
                detail,
            } => match detail {
                Some(detail) => format!("{message}：{host}（{detail}）"),
                None => format!("{message}：{host}"),
            },
            Error::HttpStatus { body, .. } => body.clone(),
            other => other.to_string(),
        }
    }

    /// 是否为「上游明确拒绝」类错误（可用于决定是否给用户看原话）。
    pub fn is_business(&self) -> bool {
        matches!(self, Error::Api { .. })
    }

    /// 是否为域名解析失败。
    pub fn is_dns_failure(&self) -> bool {
        matches!(self, Error::Network { message, .. } if message.contains("域名解析失败"))
    }

    /// 是否为 TLS / 证书问题（证书库读不到、根证书不匹配、握手失败）。
    pub fn is_tls_failure(&self) -> bool {
        matches!(self, Error::Network { message, .. } if message.contains("证书") || message.contains("TLS"))
    }

    /// 底层原因（已脱敏）；非 [`Error::Network`] 时返回 `None`。
    pub fn detail(&self) -> Option<&str> {
        match self {
            Error::Network { detail, .. } => detail.as_deref(),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_error_exposes_code_and_message() {
        let err = Error::Api {
            code: 400,
            msg: "参数不正确".into(),
            path: "/active/calendar".into(),
        };
        assert_eq!(err.code(), Some(400));
        assert_eq!(err.message(), "参数不正确");
        assert!(err.is_business());
        assert_eq!(err.kind(), ErrorKind::Business);
        assert!(err.to_string().contains("/active/calendar"));
    }

    #[test]
    fn network_error_message_is_displayable_chinese() {
        let err = Error::Network {
            host: "api.jx3api.com".into(),
            message: "域名解析失败".into(),
            detail: None,
        };
        assert_eq!(err.message(), "域名解析失败：api.jx3api.com");
        assert!(err.is_dns_failure());
        assert_eq!(err.kind(), ErrorKind::Network);
        assert_eq!(err.code(), None);
        // Display 与 message() 一致，可直接上屏
        assert_eq!(err.to_string(), "域名解析失败：api.jx3api.com");
        assert!(err.detail().is_none());
    }

    #[test]
    fn network_detail_is_exposed_and_redacted_by_construction() {
        let err = Error::Network {
            host: "www.jx3api.com".into(),
            message: "证书校验失败".into(),
            detail: Some("invalid peer certificate: UnknownIssuer".into()),
        };
        assert!(err.is_tls_failure());
        assert!(!err.is_dns_failure());
        assert_eq!(
            err.detail(),
            Some("invalid peer certificate: UnknownIssuer")
        );
        assert!(err.to_string().contains("UnknownIssuer"));
    }

    #[test]
    fn kinds_are_graded() {
        assert_eq!(Error::Encode("boom".into()).kind(), ErrorKind::Local);
        assert_eq!(
            Error::HttpStatus {
                status: 502,
                body: "<html/>".into()
            }
            .kind(),
            ErrorKind::Http
        );
        assert_eq!(
            Error::UnexpectedEnvelope {
                path: "/x".into(),
                snippet: "{}".into()
            }
            .kind(),
            ErrorKind::Decode
        );
    }

    #[test]
    fn http_error_has_no_business_code() {
        assert_eq!(Error::Encode("boom".into()).code(), None);
    }
}
