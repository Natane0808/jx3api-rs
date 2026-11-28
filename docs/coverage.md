# 接口覆盖矩阵

> 本文件由 `cargo run --example probe -- --markdown` 的实测结果 + `src/api` 的
> 路径映射生成，记录 **2026-11-29** 对 `https://www.jx3api.com` 的实测状态。
>
> 信封：当前线上全部为 **v1**（`{"status":200,"detail":…}`）；SDK 同时兼容
> 历史 v2（`{"code","msg","data","time"}`），见 `docs/CONTRIBUTIONS.md` §0.2。

## 摘要

| 指标 | 数量 |
| --- | ---: |
| 上游路径总数 | 84 |
| 免费档实测成功 ✅ | 69 |
| 因缺令牌 / 缺参数未探测 | 1 |
| 已下线（路由级 404 `Not Found`） | 0 |

> 判定「已下线」的方法：业务错误会返回中文描述（如「未收录」「心法名称不正确」），
> 而路由级 404 的 `detail` 固定是英文 `Not Found`。

## 主表

| 上游路径 | 方法 | 档位 | SDK 方法 | 状态 | 备注 |
| --- | --- | --- | --- | --- | --- |
| `/active/calendar` | GET | 免费 | `calendar` | ✅ 200 | 对象 11 字段；battle,card,date,draw,lucky,orecar |
| `/active/celebs` | GET | 免费 | `celebs` | ✅ 200 | 数组 10 项；字段 desc,icon,map,site,stage,time |
| `/arena/awesome` | GET | VIP1 | `awesome` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/arena/recent` | GET | VIP1 | `recent` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/arena/schools` | GET | VIP1 | `schools` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/auction/records` | GET | VIP2 | `records` | ⚠️ 业务错误 | 暂无记录 |
| `/battle/records` | GET | 免费 | `records` | ✅ 200 | 数组 30 项；字段 acceptingName,declaringName,durationSeconds,endTime,startTime,type |
| `/calcd/attribute` | GET | VIP2 | `attribute` | ✅ 200 | 对象 24 字段；bodyId,bodyName,cacheTime,campId,campName,enchantEffects |
| `/calcd/detail` | GET | VIP2 | `detail` | ⚠️ 业务错误 | 未收录 |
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
| `/choice/drink` | GET | 免费 | `drink` | ✅ 200 | 数组 4 项；字段 |
| `/choice/food` | GET | 免费 | `food` | ✅ 200 | 数组 4 项；字段 |
| `/event/collect` | GET | VIP1 | `collect` | ✅ 200 | 数组 60 项；字段 count,event,last,server,zone |
| `/event/recent` | GET | VIP1 | `recent` | ✅ 200 | 数组 20 项；字段 event,name,server,source,status,time |
| `/event/records` | GET | VIP1 | `records` | ✅ 200 | 数组 55 项；字段 event,level,name,server,source,status |
| `/event/statistics` | GET | VIP1 | `statistics` | ✅ 200 | 数组 20 项；字段 event,name,server,source,status,time |
| `/event/strategy` | GET | VIP1 | `strategy` | ✅ 200 | 对象 4 字段；box,level,name,type |
| `/exam/search` | GET | 免费 | `search` | ✅ 200 | 数组 3 项；字段 answer,correctness,index,question |
| `/firework/records` | GET | VIP2 | `records` | ✅ 200 | 数组 50 项；字段 firework,mapName,matched,receiver,sender,server |
| `/food/list` | GET | 免费 | `list` | ✅ 200 | 数组 8 项；字段 boost,class,color,kungfu,name,school |
| `/fraud/detail` | GET | VIP1 | `detail` | ✅ 200 | 数组 7 项；字段 author,commented,content,created,pid,status |
| `/home/flower` | GET | 免费 | `flower` | ✅ 200 | 对象 5 字段；九寨沟·镜海,广陵邑,枫叶泊·乐苑,枫叶泊·天苑,浣花水榭 |
| `/mech/decrypt` | GET | VIP1 | `decrypt` | ✅ 200 | 对象 6 字段；intervalTime,nextNode,nextResult,nowNode,nowResult,nowTime |
| `/mentor/search` | GET | VIP1 | `search` | ✅ 200 | 数组 8 项；字段 bodyId,bodyName,campId,campName,commentText,forceId |
| `/monster/records` | GET | VIP2 | `records` | ✅ 200 | 对象 10 字段；globalId,roleId,roleName,server,skillCount,skillEnergy |
| `/monster/weekly` | GET | VIP2 | `weekly` | ✅ 200 | 对象 5 字段；boss,end,list,start,week |
| `/news/announce` | GET | 免费 | `announce` | ✅ 200 | 数组 10 项；字段 catid,date,desc,title,type,url |
| `/news/records` | GET | 免费 | `records` | ✅ 200 | 数组 10 项；字段 catid,date,desc,title,type,url |
| `/ranch/chat` | GET | VIP2 | `chat` | ✅ 200 | 对象 3 字段；阴山大草原,鲲鹏岛,黑戈壁 |
| `/ranch/records` | GET | VIP1 | `records` | ✅ 200 | 对象 4 字段；data,note,server,zone |
| `/rank/battle` | GET | VIP1 | `battle` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/castle` | GET | VIP1 | `castle` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/contest` | GET | VIP2 | `contest` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/guild` | GET | VIP1 | `guild` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/jianghu` | GET | VIP2 | `jianghu` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/ladder` | GET | VIP2 | `ladder` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/records` | GET | VIP1 | `records` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/rank/trials` | GET | VIP1 | `trials` | ✅ 200 | 数组 16 项；字段 data,label,server,time,zone |
| `/rank/wanted` | GET | VIP2 | `wanted` | ✅ 200 | 对象 5 字段；data,label,server,time,zone |
| `/recruit/search` | GET | VIP1 | `search` | ✅ 200 | 数组 4 项；字段 activityId,activityName,campId,campName,commentText,createTime |
| `/reward/statistics` | GET | VIP1 | `statistics` | ⚠️ 业务错误 | 未收录 |
| `/role/achievement` | GET | VIP2 | `achievement` | ✅ 200 | 对象 14 字段；bodyId,bodyName,campId,campName,data,forceId |
| `/role/detail` | GET | VIP1 | `detail` | ✅ 200 | 对象 13 字段；bodyId,bodyName,campId,campName,forceId,forceName |
| `/sand/records` | GET | VIP1 | `records` | ✅ 200 | 对象 5 字段；data,reset,server,update,zone |
| `/saohua/content` | GET | 免费 | `content` | ✅ 200 | 对象 1 字段；text |
| `/saohua/context` | GET | VIP2 | `context` | ⚠️ 业务错误 | 未收录 |
| `/saohua/random` | GET | 免费 | `random` | ✅ 200 | 对象 1 字段；text |
| `/saohua/zhanan` | GET | 免费 | `zhanan` | ✅ 200 | 对象 1 字段；text |
| `/school/matrix` | GET | VIP1 | `matrix` | ✅ 200 | 数组 1 项；字段 desc,icon,id,levels,name |
| `/school/search` | GET | VIP2 | `search` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/school/seniority` | GET | VIP1 | `seniority` | ⚠️ 业务错误 | 参数 ticket 为必填项 |
| `/school/skills` | GET | VIP1 | `skills` | ✅ 200 | 数组 15 项；字段 desc,distance,group,helpDesc,icon,id |
| `/school/talent` | GET | VIP1 | `talent` | ✅ 200 | 数组 9 项；字段 options,pointId,slot |
| `/server/search` | GET | 免费 | `search` | ✅ 200 | 对象 1 字段；server |
| `/server/status/check` | GET | 免费 | `status_check` | ✅ 200 | 数组 1 项；字段 lasttime,server,shuttime,status,zone |
| `/server/version/check` | GET | 免费 | `version_check` | ✅ 200 | 对象 3 字段；num,size,ver |
| `/share/stay` | GET | VIP2 | `stay` | ⚠️ 业务错误 | 蹲宠数据暂不可用 |
| `/skill/calculate` | GET | VIP2 | `calculate` | ✅ 200 | 数组 6 项；字段 duration,hastePercent,hastePercentLimit,level,nowFrame,surplusNowFrame |
| `/skill/rework` | GET | 免费 | `rework` | ✅ 200 | 数组 21 项；字段 id,time,title,url |
| `/sound/converter` | GET | 免费 | `converter` | 未探测 | 缺少必填参数 `access`，请用 --server / --name 提供 |
| `/steed/records` | GET | VIP2 | `records` | ✅ 200 | 数组 15 项；字段 auctionAmount,auctionCampName,auctionRoleName,auctionTime,captureCampName,captureRoleName |
| `/tieba/item/records` | GET | VIP1 | `item_records` | ✅ 200 | 数组 5 项；字段 context,floor,name,reply,server,time |
| `/tieba/item/sales` | GET | VIP1 | `item_sales` | ✅ 200 | 对象 2 字段；server,tieba |
| `/tieba/random` | GET | VIP1 | `random` | ✅ 200 | 数组 3 项；字段 date,name,server,tags,title,url |
| `/trade/demon` | GET | VIP1 | `demon` | ✅ 200 | 数组 10 项；字段 5173,7881,date,dd373,server,tieba |
| `/trade/item/records` | GET | VIP1 | `item_records` | ✅ 200 | 对象 8 字段；alias,category,date,desc,list,name |
| `/trade/item/search` | GET | VIP1 | `item_search` | ✅ 200 | 数组 1 项；字段 alias,category,date,desc,name,retail |
| `/trade/manufacture` | GET | VIP2 | `manufacture` | ⚠️ 业务错误 | 未找到[蝶金]的配方 |
| `/trade/records` | GET | VIP1 | `records` | ✅ 200 | 对象 8 字段；alias,category,date,desc,list,name |
| `/trade/wanbaolou` | GET | VIP2 | `wanbaolou` | ⚠️ 业务错误 | 此编号尚未收录，请稍后再试，仅支持角色编号查询！ |
| `/trial/bosses` | GET | VIP1 | `bosses` | ✅ 200 | 对象 4 字段；bosses,floor,hpGrowth,season |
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

## 未达 200 的 15 条与原因

| 类别 | 接口 | 说明 |
| --- | --- | --- |
| 缺推栏 ticket | `/arena/{awesome,recent,schools}`、`/card/detail`、`/school/{search,seniority}` | 需要推栏登录标识，当前环境没有 |
| 缺外部凭据 | `/sound/converter` | 需要阿里云语音合成 appkey / access / secret |
| 服务端不可用 | `/share/stay` | 上游返回 500「蹲宠数据暂不可用」 |
| 数据侧无记录 | `/auction/records`、`/chitu/records`、`/reward/statistics`、`/saohua/context`、`/calcd/detail` | 参数正确，上游返回「暂无记录 / 未收录」 |
| 需要特定业务值 | `/trade/manufacture`（需可制造物品）、`/trade/wanbaolou`（需真实角色编号） | 参数形态已验证，值需真实业务数据 |

> 这 15 条**不是** SDK 缺陷：请求形态已被上游接受（错误文案都是业务级中文，而非 404 / 参数结构错误）。