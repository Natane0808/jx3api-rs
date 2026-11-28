# 接口覆盖矩阵

> 本文件由 `cargo run --example probe -- --markdown` 的实测结果 + `src/api` 的
> 路径映射生成，记录 **2026-11-29** 对 `https://www.jx3api.com` 的实测状态。
>
> 信封：当前线上全部为 **v1**（`{"status":200,"detail":…}`）；SDK 同时兼容
> 历史 v2（`{"code","msg","data","time"}`），见 `docs/CONTRIBUTIONS.md` §0.2。

## 摘要

| 指标 | 数量 |
| --- | ---: |
| 上游路径总数 | 82 |
| 免费档实测成功 ✅ | 10 |
| 因缺令牌 / 缺参数未探测 | 64 |
| 已下线（路由级 404 `Not Found`） | 6 |

> 判定「已下线」的方法：业务错误会返回中文描述（如「未收录」「心法名称不正确」），
> 而路由级 404 的 `detail` 固定是英文 `Not Found`。

## 主表

| 上游路径 | 方法 | 档位 | SDK 方法 | 状态 | 备注 |
| --- | --- | --- | --- | --- | --- |
| `/active/calendar` | GET | 免费 | `calendar` | ✅ 200 | 对象 11 字段；battle,card,date,draw,lucky,orecar |
| `/active/celebs` | GET | 免费 | `celebs` | ⚠️ 业务错误 | 参数 name 只能是 楚天社、云从社、披风会、穹野卫 中的一项 |
| `/arena/awesome` | GET | VIP1 | `awesome` | 未探测 | 需要令牌（加 --all） |
| `/arena/recent` | GET | VIP1 | `recent` | 未探测 | 需要令牌（加 --all） |
| `/arena/schools` | GET | VIP1 | `schools` | 未探测 | 需要令牌（加 --all） |
| `/auction/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/battle/records` | GET | 免费 | `records` | ✅ 200 | 数组 30 项；字段 acceptingName,declaringName,durationSeconds,endTime,startTime,type |
| `/calcd/attribute` | GET | VIP2 | `attribute` | 未探测 | 需要令牌（加 --all） |
| `/calcd/detail` | GET | VIP2 | `detail` | 未探测 | 需要令牌（加 --all） |
| `/calcd/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/card/cached` | GET | VIP2 | `cached` | 未探测 | 需要令牌（加 --all） |
| `/card/preset` | GET | VIP2 | `preset` | 未探测 | 需要令牌（加 --all） |
| `/card/random` | GET | VIP2 | `random` | 未探测 | 需要令牌（加 --all） |
| `/card/record` | GET | VIP2 | `record` | 未探测 | 需要令牌（加 --all） |
| `/card/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/castle/status` | GET | VIP2 | `status` | 未探测 | 需要令牌（加 --all） |
| `/chat/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/chitu/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/chitu/week/records` | GET | VIP2 | `week_records` | 未探测 | 需要令牌（加 --all） |
| `/duowan/statistics` | GET | 免费 | `statistics` | ⚠️ 业务错误 | Not Found |
| `/event/collect` | GET | VIP1 | `collect` | 未探测 | 需要令牌（加 --all） |
| `/event/missing` | GET | VIP1 | `missing` | 未探测 | 需要令牌（加 --all） |
| `/event/recent` | GET | VIP1 | `recent` | 未探测 | 需要令牌（加 --all） |
| `/event/records` | GET | VIP1 | `records` | 未探测 | 需要令牌（加 --all） |
| `/event/statistics` | GET | VIP1 | `statistics` | 未探测 | 需要令牌（加 --all） |
| `/event/strategy` | GET | VIP1 | `strategy` | 未探测 | 需要令牌（加 --all） |
| `/exam/search` | GET | 免费 | `search` | 未探测 | 缺少必填参数 `subject`，请用 --server / --name 提供 |
| `/firework/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/food/list` | GET | 免费 | `list` | ⚠️ 业务错误 | 心法名称不正确 |
| `/fraud/detail` | GET | VIP1 | `detail` | 未探测 | 需要令牌（加 --all） |
| `/home/flower` | GET | 免费 | `flower` | ✅ 200 | 对象 5 字段；九寨沟·镜海,广陵邑,枫叶泊·乐苑,枫叶泊·天苑,浣花水榭 |
| `/home/furniture` | GET | 免费 | `furniture` | ⚠️ 业务错误 | Not Found |
| `/home/travel` | GET | 免费 | `travel` | ⚠️ 业务错误 | Not Found |
| `/mech/decrypt` | GET | VIP1 | `decrypt` | 未探测 | 需要令牌（加 --all） |
| `/mentor/search` | GET | VIP1 | `search` | 未探测 | 需要令牌（加 --all） |
| `/monster/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/monster/weekly` | GET | VIP2 | `weekly` | 未探测 | 需要令牌（加 --all） |
| `/news/announce` | GET | 免费 | `announce` | ✅ 200 | 数组 10 项；字段 catid,date,desc,title,type,url |
| `/news/records` | GET | 免费 | `records` | ✅ 200 | 数组 10 项；字段 catid,date,desc,title,type,url |
| `/ranch/chat` | GET | VIP2 | `chat` | 未探测 | 需要令牌（加 --all） |
| `/ranch/records` | GET | VIP1 | `records` | 未探测 | 需要令牌（加 --all） |
| `/rank/arena` | GET | VIP2 | `arena` | 未探测 | 需要令牌（加 --all） |
| `/rank/championship` | GET | VIP2 | `championship` | 未探测 | 需要令牌（加 --all） |
| `/rank/constable` | GET | VIP2 | `constable` | 未探测 | 需要令牌（加 --all） |
| `/rank/outlaw` | GET | VIP2 | `outlaw` | 未探测 | 需要令牌（加 --all） |
| `/rank/statistics` | GET | VIP1 | `statistics` | 未探测 | 需要令牌（加 --all） |
| `/rank/trials` | GET | VIP1 | `trials` | 未探测 | 需要令牌（加 --all） |
| `/rank/wanted` | GET | VIP2 | `wanted` | 未探测 | 需要令牌（加 --all） |
| `/recruit/search` | GET | VIP1 | `search` | 未探测 | 需要令牌（加 --all） |
| `/reward/statistics` | GET | VIP1 | `statistics` | 未探测 | 需要令牌（加 --all） |
| `/role/achievement` | GET | VIP2 | `achievement` | 未探测 | 需要令牌（加 --all） |
| `/role/detail` | GET | VIP1 | `detail` | 未探测 | 需要令牌（加 --all） |
| `/sand/records` | GET | VIP1 | `records` | 未探测 | 需要令牌（加 --all） |
| `/saohua/answer` | GET | 免费 | `answer` | ⚠️ 业务错误 | Not Found |
| `/saohua/content` | GET | 免费 | `content` | ✅ 200 | 对象 1 字段；text |
| `/saohua/context` | GET | VIP2 | `context` | 未探测 | 需要令牌（加 --all） |
| `/saohua/drink` | GET | 免费 | `drink` | ⚠️ 业务错误 | Not Found |
| `/saohua/eat` | GET | 免费 | `eat` | ⚠️ 业务错误 | Not Found |
| `/saohua/random` | GET | 免费 | `random` | ✅ 200 | 对象 1 字段；text |
| `/saohua/zhanan` | GET | 免费 | `zhanan` | ✅ 200 | 对象 1 字段；text |
| `/school/matrix` | GET | VIP1 | `matrix` | 未探测 | 需要令牌（加 --all） |
| `/school/search` | GET | VIP2 | `search` | 未探测 | 需要令牌（加 --all） |
| `/school/seniority` | GET | VIP1 | `seniority` | 未探测 | 需要令牌（加 --all） |
| `/school/skills` | GET | VIP1 | `skills` | 未探测 | 需要令牌（加 --all） |
| `/school/talent` | GET | VIP1 | `talent` | 未探测 | 需要令牌（加 --all） |
| `/server/status/check` | GET | 免费 | `status_check` | ✅ 200 | 数组 1 项；字段 lasttime,server,shuttime,status,zone |
| `/skill/calculate` | GET | VIP2 | `calculate` | 未探测 | 需要令牌（加 --all） |
| `/skill/rework` | GET | 免费 | `rework` | ✅ 200 | 数组 21 项；字段 id,time,title,url |
| `/sound/converter` | GET | 免费 | `converter` | 未探测 | 缺少必填参数 `appkey`，请用 --server / --name 提供 |
| `/steed/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |
| `/tieba/item/records` | GET | VIP1 | `item_records` | 未探测 | 需要令牌（加 --all） |
| `/tieba/random` | GET | VIP1 | `random` | 未探测 | 需要令牌（加 --all） |
| `/trade/demon` | GET | VIP1 | `demon` | 未探测 | 需要令牌（加 --all） |
| `/trade/item/records` | GET | VIP1 | `item_records` | 未探测 | 需要令牌（加 --all） |
| `/trade/item/search` | GET | VIP1 | `item_search` | 未探测 | 需要令牌（加 --all） |
| `/trade/manufacture` | GET | VIP2 | `manufacture` | 未探测 | 需要令牌（加 --all） |
| `/trade/records` | GET | VIP1 | `records` | 未探测 | 需要令牌（加 --all） |
| `/trade/wanbaolou` | GET | VIP2 | `wanbaolou` | 未探测 | 需要令牌（加 --all） |
| `/trial/bosses` | GET | VIP1 | `bosses` | 未探测 | 需要令牌（加 --all） |
| `/trial/seasons` | GET | VIP1 | `seasons` | 未探测 | 需要令牌（加 --all） |
| `/tuilan/achievement` | GET | VIP2 | `achievement` | 未探测 | 需要令牌（加 --all） |
| `/wicked/records` | GET | VIP2 | `records` | 未探测 | 需要令牌（加 --all） |

## 已下线 / 路由不存在

下列路径返回 `{"status":404,"detail":"Not Found"}`（HTTP 200，但业务码 404）：

- `/duowan/statistics`
- `/home/furniture`
- `/home/travel`
- `/saohua/answer`
- `/saohua/drink`
- `/saohua/eat`

SDK 暂时保留对应方法（服务端可能恢复），下游请勿依赖；确认永久下线后可移除。

## 未复验的部分

VIP1 / VIP2 路径需要站点令牌，本次未消耗额度。它们的状态来自规范快照 + 静态核对，
升级令牌或在 CI 里配置 `JX3API_TOKEN` 后可用下面命令补齐：

```bash
cargo run --example probe -- --all --markdown
```
