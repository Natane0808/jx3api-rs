//! 角色相关数据模型。
//!
//! 对应接口：`/role/detail`、`/role/achievement`。

use serde::{Deserialize, Serialize};

/// 角色名片。
///
/// 对应接口：`GET /role/detail`。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RoleDetailed {
    /// 大区名称，例如 `电信区`。
    #[serde(rename = "zoneName")]
    pub zone_name: String,
    /// 服务器名称，例如 `长安城`。
    #[serde(rename = "serverName")]
    pub server_name: String,
    /// 角色名称。
    #[serde(rename = "roleName")]
    pub role_name: String,
    /// 角色编号。
    #[serde(rename = "roleId")]
    pub role_id: String,
    /// 全局角色编号。
    #[serde(rename = "globalId")]
    pub global_id: String,
    /// 门派名称。
    #[serde(rename = "forceName")]
    pub force_name: String,
    /// 门派编号。
    #[serde(rename = "forceId")]
    pub force_id: i64,
    /// 体型名称。
    #[serde(rename = "bodyName")]
    pub body_name: String,
    /// 体型编号。
    #[serde(rename = "bodyId")]
    pub body_id: i64,
    /// 帮会名称。
    #[serde(rename = "tongName")]
    pub tong_name: String,
    /// 帮会编号。
    #[serde(rename = "tongId")]
    pub tong_id: i64,
    /// 阵营名称。
    #[serde(rename = "campName")]
    pub camp_name: String,
    /// 阵营编号。
    #[serde(rename = "campId")]
    pub camp_id: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::response::ApiResponse;

    fn parse<T: serde::de::DeserializeOwned>(raw: &str) -> ApiResponse<T> {
        serde_json::from_str(raw).expect("夹具应当能解析")
    }

    #[test]
    fn parses_detail_fixture() {
        let envelope: ApiResponse<RoleDetailed> =
            parse(include_str!("../../tests/fixtures/role_detail.json"));
        assert!(envelope.is_success());
        let detail = envelope.data.expect("data 不应为空");
        assert_eq!(detail.server_name, "长安城");
        assert_eq!(detail.role_name, "漓心");
        assert_eq!(detail.force_name, "七秀");
        assert_eq!(detail.camp_name, "恶人谷");
        assert_eq!(detail.tong_id, 16900);
    }
}
