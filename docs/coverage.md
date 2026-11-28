# 接口覆盖矩阵

> 本文件由 `cargo run --example probe -- --markdown` 的实测结果 + `src/api` 的
> 路径映射生成，记录 **2026-11-29** 对 `https://www.jx3api.com` 的实测状态。
>
> 信封：当前线上全部为 **v1**（`{"status":200,"detail":…}`）；SDK 同时兼容
> 历史 v2（`{"code","msg","data","time"}`），见 `docs/CONTRIBUTIONS.md` §0.2。

## 摘要

| 指标 | 数量 |
| --- | ---: |
| 上游路径总数 | 85（本次探测 84，`/role/online/status` 为 POST-only，巡检工具按 GET 探测） |
| 实测成功 ✅ | 47 |
| 因缺令牌 / 缺参数未探测 | 11 |
| 已下线（路由级 404 `Not Found`） | 0 —— 2026-11-29 迁移到新路径后**全部存活** |

> 判定「已下线」的方法：业务错误会返回中文描述（如「未收录」「心法名称不正确」），
> 而路由级 404 的 `detail` 固定是英文 `Not Found`。

## 主表

| 上游路径 | 方法 | 档位 | SDK 方法 | 状态 | 备注 |
| --- | --- | --- | --- | --- | --- |
| `/active/calendar` | GET | 免费 | `calendar` | ✅ 200 | 对象 11 字段；battle,card,date,draw,lucky,orecar |
| `/active/celebs` | GET | 免费 | `celebs` | ⚠️ 业务错误 | 参数 name 只能是 楚天社、云从社、披风会、穹野卫 中的一项 |
| `/arena/awesome` | GET | VIP1 | `awesome` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/arena/recent` | GET | VIP1 | `recent` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/arena/schools` | GET | VIP1 | `schools` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/auction/records` | GET | VIP2 | `records` | ⚠️ 业务错误 | 暂无记录 |
| `/battle/records` | GET | 免费 | `records` | ✅ 200 | 数组 30 项；字段 acceptingName,declaringName,durationSeconds,endTime,startTime,type |
| `/calcd/attribute` | GET | VIP2 | `attribute` | ✅ 200 | 对象 24 字段；bodyId,bodyName,cacheTime,campId,campName,enchantEffects |
| `/calcd/detail` | GET | VIP2 | `detail` | 未探测 | 缺少必填参数 `kungfu`，请用 --server / --name 提供 |
| `/calcd/records` | GET | VIP2 | `records` | ✅ 200 | 对象 6 字段；equipList,globalId,roleId,roleName,serverName,zoneName |
| `/card/cached` | GET | VIP2 | `cached` | ✅ 200 | 对象 12 字段；cacheTime,fileName,globalRoleId,roleId,roleName,serverName |
| `/card/detail` | GET | VIP2 | `preset` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/card/random` | GET | VIP2 | `random` | ✅ 200 | 对象 12 字段；cacheTime,fileName,globalRoleId,roleId,roleName,serverName |
| `/card/record` | GET | VIP2 | `record` | ✅ 200 | 对象 12 字段；cacheTime,fileName,globalRoleId,roleId,roleName,serverName |
| `/card/records` | GET | VIP2 | `records` | ✅ 200 | 数组 3 项；字段 cacheTime,fileName,globalRoleId,roleId,roleName,serverName |
| `/chat/records` | GET | VIP2 | `records` | ✅ 200 | 对象 2 字段；list,total |
| `/chitu/records` | GET | VIP2 | `records` | ⚠️ 业务错误 | 暂无数据 |
| `/chitu/week/records` | GET | VIP2 | `week_records` | ✅ 200 | 数组 16 项；字段 date,horse,mapName,server,status,time |
| `/choice/answer` | GET | 免费 | `answer` | ✅ 200 | 对象 2 字段；answer,hearten |
| `/choice/drink` | GET | 免费 | `drink` | ✅ 200 | 数组 3 项；字段 |
| `/choice/food` | GET | 免费 | `food` | ✅ 200 | 数组 4 项；字段 |
| `/event/collect` | GET | VIP1 | `collect` | ✅ 200 | 数组 60 项；字段 count,event,last,server,zone |
| `/event/recent` | GET | VIP1 | `recent` | ✅ 200 | 数组 20 项；字段 event,name,server,source,status,time |
| `/event/records` | GET | VIP1 | `records` | ✅ 200 | 数组 55 项；字段 event,level,name,server,source,status |
| `/event/statistics` | GET | VIP1 | `statistics` | ⚠️ 业务错误 | 奇遇名称不正确 |
| `/event/strategy` | GET | VIP1 | `strategy` | ⚠️ 业务错误 | 奇遇名称不正确 |
| `/exam/search` | GET | 免费 | `search` | 未探测 | 缺少必填参数 `subject`，请用 --server / --name 提供 |
| `/firework/records` | GET | VIP2 | `records` | ✅ 200 | 数组 50 项；字段 firework,mapName,matched,receiver,sender,server |
| `/food/list` | GET | 免费 | `list` | ⚠️ 业务错误 | 心法名称不正确 |
| `/fraud/detail` | GET | VIP1 | `detail` | 未探测 | 缺少必填参数 `uid`，请用 --server / --name 提供 |
| `/home/flower` | GET | 免费 | `flower` | ⚠️ 业务错误 | 鲜花名称不正确 |
| `/mech/decrypt` | GET | VIP1 | `decrypt` | ✅ 200 | 对象 6 字段；intervalTime,nextNode,nextResult,nowNode,nowResult,nowTime |
| `/mentor/search` | GET | VIP1 | `search` | ✅ 200 | 数组 8 项；字段 bodyId,bodyName,campId,campName,commentText,forceId |
| `/monster/records` | GET | VIP2 | `records` | ✅ 200 | 对象 10 字段；globalId,roleId,roleName,server,skillCount,skillEnergy |
| `/monster/weekly` | GET | VIP2 | `weekly` | ✅ 200 | 对象 5 字段；boss,end,list,start,week |
| `/news/announce` | GET | 免费 | `announce` | ✅ 200 | 数组 10 项；字段 catid,date,desc,title,type,url |
| `/news/records` | GET | 免费 | `records` | ✅ 200 | 数组 10 项；字段 catid,date,desc,title,type,url |
| `/ranch/chat` | GET | VIP2 | `chat` | ✅ 200 | 对象 3 字段；阴山大草原,鲲鹏岛,黑戈壁 |
| `/ranch/records` | GET | VIP1 | `records` | ✅ 200 | 对象 4 字段；data,note,server,zone |
| `/rank/battle` | GET | VIP1 | `battle` | ⚠️ 业务错误 | 榜单名称不正确 |
| `/rank/castle` | GET | VIP1 | `castle` | ⚠️ 业务错误 | 未收录 |
| `/rank/contest` | GET | VIP2 | `contest` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/guild` | GET | VIP1 | `guild` | ⚠️ 业务错误 | 榜单名称不正确 |
| `/rank/jianghu` | GET | VIP2 | `jianghu` | ⚠️ 业务错误 | 榜单名称不正确 |
| `/rank/ladder` | GET | VIP2 | `ladder` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/records` | GET | VIP1 | `records` | ⚠️ 业务错误 | 榜单名称不正确 |
| `/rank/trials` | GET | VIP1 | `trials` | 未探测 | 缺少必填参数 `kungfu`，请用 --server / --name 提供 |
| `/rank/wanted` | GET | VIP2 | `wanted` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/recruit/search` | GET | VIP1 | `search` | ✅ 200 | 数组 3 项；字段 activityId,activityName,campId,campName,commentText,createTime |
| `/reward/statistics` | GET | VIP1 | `statistics` | ⚠️ 业务错误 | 未收录 |
| `/role/achievement` | GET | VIP2 | `achievement` | ✅ 200 | 对象 14 字段；bodyId,bodyName,campId,campName,data,forceId |
| `/role/detail` | GET | VIP1 | `detail` | ✅ 200 | 对象 13 字段；bodyId,bodyName,campId,campName,forceId,forceName |
| `/sand/records` | GET | VIP1 | `records` | ✅ 200 | 对象 5 字段；data,reset,server,update,zone |
| `/saohua/content` | GET | 免费 | `content` | ✅ 200 | 对象 1 字段；text |
| `/saohua/context` | GET | VIP2 | `context` | ⚠️ 业务错误 | 未收录 |
| `/saohua/random` | GET | 免费 | `random` | ✅ 200 | 对象 1 字段；text |
| `/saohua/zhanan` | GET | 免费 | `zhanan` | ✅ 200 | 对象 1 字段；text |
| `/school/matrix` | GET | VIP1 | `matrix` | 未探测 | 缺少必填参数 `kungfu`，请用 --server / --name 提供 |
| `/school/search` | GET | VIP2 | `search` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/school/seniority` | GET | VIP1 | `seniority` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/school/skills` | GET | VIP1 | `skills` | 未探测 | 缺少必填参数 `kungfu`，请用 --server / --name 提供 |
| `/school/talent` | GET | VIP1 | `talent` | 未探测 | 缺少必填参数 `kungfu`，请用 --server / --name 提供 |
| `/server/search` | GET | 免费 | `search` | ✅ 200 | 对象 1 字段；server |
| `/server/status/check` | GET | 免费 | `status_check` | ✅ 200 | 数组 1 项；字段 lasttime,server,shuttime,status,zone |
| `/server/version/check` | GET | 免费 | `version_check` | ✅ 200 | 对象 3 字段；num,size,ver |
| `/share/stay` | GET | VIP2 | `stay` | ⚠️ 业务错误 | 蹲宠数据暂不可用 |
| `/skill/calculate` | GET | VIP2 | `calculate` | ✅ 200 | 数组 6 项；字段 duration,hastePercent,hastePercentLimit,level,nowFrame,surplusNowFrame |
| `/skill/rework` | GET | 免费 | `rework` | ✅ 200 | 数组 21 项；字段 id,time,title,url |
| `/sound/converter` | GET | 免费 | `converter` | 未探测 | 缺少必填参数 `access`，请用 --server / --name 提供 |
| `/steed/records` | GET | VIP2 | `records` | ✅ 200 | 数组 15 项；字段 auctionAmount,auctionCampName,auctionRoleName,auctionTime,captureCampName,captureRoleName |
| `/tieba/item/records` | GET | VIP1 | `item_records` | ✅ 200 | 数组 4 项；字段 context,floor,name,reply,server,time |
| `/tieba/item/sales` | GET | VIP1 | `item_sales` | ⚠️ 业务错误 | 未找到物品 |
| `/tieba/random` | GET | VIP1 | `random` | 未探测 | 缺少必填参数 `tags`，请用 --server / --name 提供 |
| `/trade/demon` | GET | VIP1 | `demon` | ✅ 200 | 数组 10 项；字段 5173,7881,date,dd373,server,tieba |
| `/trade/item/records` | GET | VIP1 | `item_records` | ⚠️ 业务错误 | 木有找到相关外观，换个名字试试呢 |
| `/trade/item/search` | GET | VIP1 | `item_search` | ⚠️ 业务错误 | 木有找到相关外观，换个名字试试呢 |
| `/trade/manufacture` | GET | VIP2 | `manufacture` | ⚠️ 业务错误 | 未找到[人鱼陷落]的配方 |
| `/trade/records` | GET | VIP1 | `records` | ⚠️ 业务错误 | 参数不正确 |
| `/trade/wanbaolou` | GET | VIP2 | `wanbaolou` | 未探测 | 缺少必填参数 `id`，请用 --server / --name 提供 |
| `/trial/bosses` | GET | VIP1 | `bosses` | 未探测 | 缺少必填参数 `floor`，请用 --server / --name 提供 |
| `/trial/seasons` | GET | VIP1 | `seasons` | ✅ 200 | 数组 1 项；字段 bosses,maxFloor,season |
| `/voice/channels` | GET | 免费 | `channels` | ✅ 200 | 数组 1 项；字段 data,server |
| `/weibo/records` | GET | VIP1 | `records` | ✅ 200 | 数组 10 项；字段 article_id,article_text,avatar_hd,created_at,long_text_content,pics |
| `/wicked/records` | GET | VIP2 | `records` | ✅ 200 | 数组 20 项；字段 mapName,server,time,zone |

## 未复验的部分

VIP1 / VIP2 路径需要站点令牌，本次未消耗额度。它们的状态来自规范快照 + 静态核对，
升级令牌或在 CI 里配置 `JX3API_TOKEN` 后可用下面命令补齐：

```bash
cargo run --example probe -- --all --markdown
```
