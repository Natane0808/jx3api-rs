# 更新日志

本项目的所有重要变更都记录在这里。

格式参考 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

## [0.6.0] - 2026-11-29

修复下游（`daoxiang-backend`）在 0.5.0 落地时反馈的两个问题。

### Fixed

- **默认 TLS 根证书改为内置 webpki-roots**：`rustls-tls` 之前用
  `reqwest/rustls-tls-native-roots`，在部分 Windows 环境读不到系统证书库
  （`failed to open current user certificate store: 拒绝访问 (os error 5)`，
  加载 0 张证书），表现为所有 HTTPS 请求 `UnknownIssuer`。
  现在默认读取**内置 Mozilla 根证书**，不依赖系统证书库，行为可预测。
  需要在企业内网 CA / 代理中间人环境下使用系统证书库的，可显式启用新 feature
  `rustls-tls-native-roots`。
- **`Error::Network` 保留底层原因**：新增 `detail: Option<String>`（来自 reqwest /
  TLS 的 `source` 链，**已脱敏、截断 200 字**），并细分 `message`：
  「域名解析失败」/「证书校验失败」/「证书校验失败（系统证书库不可读）」/
  「连接被拒绝」/「连接失败」/「请求超时」。新增 `Error::detail()` 与
  `Error::is_tls_failure()`；`Display` / `message()` 都会带上原因。
  下游不必再开 `RUST_LOG=rustls=trace` 才能定位证书问题。
- **`/active/celebs` 的 `detail: null` 视为空列表**：上游在「当前没有排期」时返回
  `{"status":200,"detail":null}`，此前会变成 `Error::Decode`（下游只能回 502）。
  新增内部 `Inner::get_list`（`null` → 空 `Vec`），`celebs` 已改用它；
  返回类型仍是 `Vec<ActiveCelebs>`，调用方无需改动。

### Changed（破坏性）

- `Error::Network` 增加字段 `detail`：使用结构体字面量构造或穷尽匹配该变体需要补字段
  （`Error` 本身仍是 `#[non_exhaustive]`）。
- 默认 feature `rustls-tls` 的根证书来源由「系统」改为「内置 webpki」。
  下游若曾为共用 `reqwest` 手动开 `rustls-tls-webpki-roots` 作为绕法，现在可以删掉。

## [0.5.0] - 2026-11-29

对齐 **2026-11 版官方规范**（`openapi/openapi.json` 已更新：82 → 85 条路径）。上游这个周期
既改了包络，也大规模重排了路径、参数与令牌位置。

### Changed（破坏性）

- **路径迁移**（旧路径均已下线，请求会得到 `404 Not Found`）：
  | 旧路径 | 新路径 | 备注 |
  | --- | --- | --- |
  | `/saohua/answer` | `/choice/answer` | 新域名 `client.choice()` |
  | `/saohua/drink` | `/choice/drink` | 返回 `Vec<String>` |
  | `/saohua/eat` | `/choice/food` | 注意是 `food` 不是 `eat` |
  | `/duowan/statistics` | `/voice/channels` | 新域名 `client.voice()`，返回原始 JSON |
  | `/card/preset` | `/card/detail` | 需要推栏 ticket |
  | `/tuilan/achievement` | `/role/achievement` | 语义改为「资历分布」 |
  | `/rank/statistics` | `/rank/records` | 个人排行 |
  | `/rank/arena` | `/rank/ladder` | 跨服名剑 |
  | `/rank/championship` | `/rank/contest` | 武林争霸 |
  | `/rank/constable`、`/rank/outlaw` | `/rank/jianghu` | 用 `name` 区分榜单 |
- **参数改名**：`/school/{matrix,skills,talent}` 与 `/rank/trials` 的 `name` → `kungfu`；
  同时去掉了 `/school/{matrix,skills,talent}` 的 `update` 参数与推栏 ticket 依赖。
- `/trial/bosses` 去掉 `season`，只保留 `floor`。
- `RankApi` 重新设计：`records` / `guild` / `castle` / `battle` / `jianghu` / `ladder` /
  `contest` / `trials` / `wanted` 共用 `RankQuery`，统一返回原始 JSON（`RankData`）。

### Removed

- `/castle/status`、`/event/missing`、`/home/furniture`、`/home/travel` 及「按成就名称查角色」
  已由上游下线，对应方法、模型与 `Endpoint` 变体一并移除
  （`client.castle()`、`EventApi::missing`、`HomeApi::{furniture,travel}`、
  `models::{HomeFurniture,HomeTravel,EventMissing,CastleStatus,SaohuaAnswer,DuowanStatistics}`）。

### Added

- 新域名与前缀：`/choice/*`（`client.choice()`）、`/voice/channels`（`client.voice()`）、
  `/weibo/records`（`client.weibo()`）、`/share/stay`（`client.share()`）。
- 新接口：`/server/search`、`/server/version/check`、`/role/online/status`（POST-only）、
  `/rank/{guild,castle,battle}`、`/tieba/item/sales`、`/card/detail`。
- `RoleApi::online_status(&serde_json::Value)`：库内第二个 POST 通道（请求体含 `ticket`）。
- **令牌按规范注入请求头**：`token: <令牌>` 与查询串同时发送，两种方式服务端都接受。

### 工程

- `scripts/{gen_endpoints,verify_coverage,gen_readme_table}.py` 支持 POST-only 路径
  （`/role/online/status`），此前会被跳过导致统计少一条。
- `docs/coverage.md` 全量刷新：**0 条 404**（迁移后所有路径存活），47 个实测成功、
  11 个因缺必填参数未探测。

## [0.4.0] - 2026-11-29

以「对着当前真实接口整体梳理一遍」为目标的版本。上游在这个周期里换了包络、停了子域、
下线了若干路由，本次把解析、错误、文档与巡检工具一并补齐。

### Added

- **统一包络抽象** `response::Envelope`：v1（`{status, detail}`）与 v2（`{code, msg, data, time}`）
  共用同一套归一化逻辑，HTTP 层与 [`ApiResponse`] 的反序列化都走它。
  判定规则：有 `status` 且无 `code` → v1；有 `code` → v2；都没有 → 未知包络。
- **`ApiResponse` 现在两种包络都能反序列化**（此前只认 v2，导致直接用 `serde_json`
  解析 v1 夹具会失败）。
- **错误分级**：新增 `ErrorKind`（`Network` / `Http` / `Business` / `Decode` / `Local`）
  与 `Error::kind()`，并新增 `Error::Network { host, message }`、
  `Error::UnexpectedEnvelope { path, snippet }`。
  - `Error::Network` 的 `Display` / `message()` 是可直接展示的中文，
    例如「域名解析失败：api.jx3api.com」；新增 `is_dns_failure()`。
- **脱敏工具** `jx3_api::redact::redact`：掩码 `token=` / `ticket=` / JSON 字段 / 裸
  `jx3api::xxxx`。响应体片段进入错误前都会先脱敏。
- `examples/probe.rs`：一条命令巡检官网全部接口，打印信封类型、档位、状态与字段概况；
  支持 `--all`（含 VIP）、`--markdown`（生成覆盖矩阵）、`--server` / `--name`。
- `scripts/gen_coverage.py` + **`docs/coverage.md`**：82 条上游路径的覆盖矩阵（实测）。
- `tests/envelope_equivalence.rs` 与 `<endpoint>.v1.json` / `.v2.json` 双信封夹具，
  断言同一语义数据在两种信封下解析出的模型**相等**。

### Changed

- 未知包络（合法 JSON 但既无 `status` 也无 `code`）不再被猜成「业务码 0」，
  改为 `Error::UnexpectedEnvelope` 并附带脱敏后的原文片段（截断 200 字）。
- `Error::HttpStatus` 的 `body` 现在已脱敏并截断。
- 传输层错误（连接 / DNS / 超时）从 `Error::Http(reqwest::Error)` 细化为 `Error::Network`，
  保留原始 error 仅用于无法归类的场景。

### Fixed

- `CelebClub` 补充上游新增的 `穹野卫`（`CelebClub::Qyw`）——此前该参数值会被拒绝。
- `BattleRecord` 补充上游新增的 `type` 字段（如「野外」）。

### Notes / 已知问题

- `api.jx3api.com` 已无 DNS 记录（NXDOMAIN），服务只在 `www.jx3api.com`；
  默认 `base_url` 一直是 www，若项目里写死过 `api.` 子域请去掉。
- 以下路由返回路由级 `404 Not Found`（业务错误会返回中文描述）：`/duowan/statistics`、
  `/home/furniture`、`/home/travel`、`/saohua/answer`、`/saohua/drink`、`/saohua/eat`。
- `/home/furniture`、`/home/travel` 这类「已下线」路径**尚未删除**，以便上游恢复后可用。

## [0.3.0] - 2026-11-20

### Fixed

- **适配服务端响应包络改版**：站点在 2026-11-20 前后把 `{code, msg, data, time}` 换成了
  `{status, detail}`（失败时 `detail` 是错误描述字符串）。0.2.x 在该改版后所有请求都会
  返回 `Error::Api { code: 0 }`，本版本同时兼容**新旧两种包络**，旧夹具与旧部署无需改动。
- `ApiResponse::time` 在新包络下为 `0`（服务端不再返回该字段）。
- `/arena/recent` 的 `performance` 若显式返回 `null` 不再导致整条响应解析失败。

### Added

- **TLS 后端可选**：新增 `rustls-tls`（默认）与 `native-tls` 两个 feature，HTTP 与
  WebSocket 使用同一后端；两者同时启用时以 `native-tls` 为准（与 `tokio-tungstenite`
  优先级一致）。默认改为 rustls 后，不再依赖 schannel / OpenSSL，也不受系统证书链
  与沙箱凭证限制。
- 新增夹具 `tests/fixtures/token_stats_current.json`（当前包络形态）。

### Changed

- `TokenStats::each` 由 `i64` 改为 `Option<i64>`：服务端 2026-11-20 起不再下发该字段，
  此时为 `None`。**这是 API 破坏性变更**，故提升 minor 版本号。
- `reqwest` 关闭默认特性，改由本 crate 的 TLS feature 决定后端；因此 `http_client()`
  注入自定义客户端时，TLS 后端以该客户端自身的配置为准。

### Notes / 已知问题

- 截至 2026-11-20 实测，以下路由返回**路由级** `404 Not Found`（与业务错误区分：
  业务错误返回中文描述），疑似服务端下线，SDK 暂时保留：
  `/home/furniture`、`/home/travel`、`/duowan/statistics`、`/tuilan/achievement`。
- 仓库内 `openapi/openapi.json` 仍是旧版快照，接口表按该快照生成。

## [0.2.1] - 2026-11-11

### Added

- 新增 `client.quota()`：封装 `POST /token/stats`，查询令牌档位（`level_name()`）、
  已用 / 剩余次数、每次消耗（`each`）、到期时间（`expire_at_unix()` / `is_perpetual()`）、
  总配额（`total_quota()`）与充值记录 `history`。
- `TokenApi::stats_of(token)`：在写入客户端之前单独校验任意令牌（令牌不存在时返回
  `Error::Api { code: 404 }`）。
- 新增错误变体 `Error::MissingToken`：需要令牌的接口在未配置令牌时**本地拦截**，
  不发起网络请求。
- 新增夹具 `tests/fixtures/token_stats.json` 与 `tests/live.rs::live_token_stats`
  线上用例。

### Notes

- `/token/stats` 是库内唯一的 `POST` + JSON 请求体通道（`Inner::post_json`）；
  它不在官方 OpenAPI 快照的 82 条路径内，因此**没有** `Endpoint` 变体。
- 该查询**不消耗接口次数**（实测连续两次查询 `used` 不变）。
- `Error` 是 `#[non_exhaustive]`，新增变体不破坏现有 `match` 的编译，但如果你写了
  穷尽匹配，需要补一个分支。

## [0.2.0] - 2026-11-08

基于官方 OpenAPI 的完整重写（与 0.1.0 不兼容）。

### Added

- 覆盖官方 OpenAPI 的 **82 个 HTTP 接口**，按 37 个业务域组织
  （免费 20 / VIP1 31 / VIP2 31），全部为当前 REST 路径的 GET 请求。
- 可选 **WebSocket 客户端**（`feature = "websocket"`）：`wss://socket.nicemoe.cn`，
  39 个 action，自动重连（指数退避）、30 秒心跳、`on` / `on_any` 事件派发。
- 强类型查询参数（`XxxQuery`）与响应模型；`Endpoint` / `Level` 接口元数据。
- 宽松反序列化工具（`flexible_i64` / `flexible_f64` / `flexible_string` /
  `flexible_bool` / `null_as_default`），容忍数字与字符串混用、`null` 与字段缺失。
- 83 份真实响应夹具与离线测试；7 个无成功夹具的域提供环境变量驱动的
  `#[ignore]` 线上测试（`tests/live.rs`），凭据只从 `.env` / 环境变量读取。
- 维护脚本：`gen_endpoints.py`、`gen_readme_table.py`、`probe_api.py`、
  `verify_coverage.py`。
- GitHub Actions CI：`cargo fmt --check`、`clippy -D warnings`、测试、文档、
  `cargo package`、覆盖率与 README 表校验、TOML lint、MSRV 1.85。
- `Cargo.lock` 纳入版本管理，构建可复现。

### Changed

- 统一入口为 `Client` / `ClientBuilder`，业务域通过 `client.<域>()` 获取句柄
  （例如 `client.active().calendar(None)`）。
- 错误模型统一为 `Error`（网络 / HTTP 状态码 / 解析 / 业务码）与 `ApiResponse<T>` 包络。
- 响应模型字段全面容错：缺失字段回落默认值，未知字段忽略。
- `README.md` 重写，新增 `examples/`（basic / role / websocket）与集成测试。

### Fixed

- 修复 `Client` URL 拼接缺少 `/` 的问题。
- 修复 `ApiResponse<T>` 反序列化对 `T: Default` 的额外约束。
- 修复 `/battle/records`（camelCase 字段）、`/duowan/statistics`（`logoUrl` /
  `campName`）、`/calcd/attribute`（面板 `percent`）等静默丢数据的问题。
- `/recruit/search` 补充 `campName` 字段。
- `/arena/recent` 的 `mode` 参数改为整数，与官方 SDK 一致。
- `/arena/recent` 的 `performance` 支持显式 `null`（降级为空战绩）。

### Removed

- 0.1.0 的旧版 API：`src/api.rs`、`src/api/free.rs`、`src/model.rs`、
  `src/model/free.rs`、`src/enums.rs`、`src/err.rs`。
- 旧版 `POST /data/...` 接口路径（服务端已下线）。
- 已废弃的 `[package] authors` 字段。

### Known limitations

- `/arena/*`、`/school/*` 需要推栏 ticket；`/sound/converter` 需要 TTS 凭据。
- `/fraud/detail` 服务端当前返回 `500`（服务未实现）。
- `arena` / `school` / `fraud` / `reward` / `sound` 暂无成功夹具；模型已与官方
  Python SDK（唯一对齐当前 API 的官方 SDK）逐字段核对一致，待凭据到位后补充
  真实响应验证。

## [0.1.0] - 2025-10-08

- 初始版本：基于旧版 `/data` 前缀 + `POST` 请求的接口封装。

[0.6.0]: https://github.com/Natane0808/jx3api-rs/releases/tag/v0.6.0
[0.5.0]: https://github.com/Natane0808/jx3api-rs/releases/tag/v0.5.0
[0.4.0]: https://github.com/Natane0808/jx3api-rs/releases/tag/v0.4.0
[0.3.0]: https://github.com/Natane0808/jx3api-rs/releases/tag/v0.3.0
[0.2.1]: https://github.com/Natane0808/jx3api-rs/releases/tag/v0.2.1
[0.2.0]: https://github.com/Natane0808/jx3api-rs/releases/tag/v0.2.0
[0.1.0]: https://crates.io/crates/jx3-api/0.1.0