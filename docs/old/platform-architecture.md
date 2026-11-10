# 竞技平台架构（大厅 / 匹配 / 天梯）——双系统拆分设计

日期：2026-11-05 ｜ 状态：设计定稿 v1.1（同日对标 09/11/浩方等修订）｜ 对应：ROADMAP 4.5「一台多局/大厅
（远期）」、ARCHITECTURE §5.6「部署形态」远期项与里程碑 M6 前定项

## 0. 定位与边界

平台层（账号 / 匹配 / 天梯 / 管理）与对局层（锁步对局）拆成**两套独立系统**：

- **Python3 + FastAPI + MySQL + Redis** 做平台层（代号 `lobby`）——业务迭代快、
  生态全（ORM / admin / 任务队列），承载「打完一局之后」的一切；
- **Rust（现有 w3server 集群）** 做对局层——确定性纪律原样保持，`w3sim` **零改动**，
  对外只多一个内网 HTTP 面（4 个接口）。

行业同构：DotA2 的 coordinator + 游戏服务器、原版 Battle.net 平台层 + 游戏
会话，都是这个形状。两系统间是**进程/网络边界**（不是 crate 边界），因此现有
构建图隔离（客户端不链 w3sim/w3server）与「w3sim 无 IO」纪律自动保持。

## 1. 对标产品考（v1.1 增补，定型前参照）

| 平台 | 组局/建主 | 天梯 | 反外挂 | 采纳 |
|---|---|---|---|---|
| 浩方 | 虚拟局域网 + 玩家自建主 | 房间积分 | 客户端查杀，猫鼠游戏 | 反面教材：玩家建主 = 主机优势 + 全员全量状态 → 开图泛滥，**坚定服务器建主** |
| 11 对战平台 | **官方服务器自动建主**（摒弃玩家主机）、万人房间、双线互联（电信/网通） | 天梯匹配 | 服务器建主 + 技术层反外挂，态度坚决 | 服务器建主路线 2011 年即被验证；**region/线路进匹配键前置；RPG 托管房间一等公民** |
| 09 电竞 | 平台客户端深度托管（重连/数据面板由客户端承载） | **段位+星**、赛季继承（上赛季段位−2 起步）、战绩统计面板、反作弊公示 | 客户端反作弊 + 封禁公示 | 玩家可感知的段位制 > 裸 Elo；战绩面板是留存核心；**rating 内部分 + 段位展示映射；战报 stats 段；封禁公示页** |
| 网易官方对战平台 | 官方服务器建主 | 天梯 | 官方反作弊 | 同构参照：官方路线与 war3rs 同向 |
| RGC / w3arena | 国际社区：托管 bot / 服务器中继 | Elo + 赛季 | 社区治理 | 小而完整的天梯闭环参照（Elo+赛季+重连） |

**war3rs 相对全部对标者的结构性优势**：11/09 的服务器只做「建主/中继」，
游戏状态仍在各端，开图只能客户端查杀打猫鼠游戏；war3rs 的 gs 是**全权威
事实源 + 可视性过滤**（ARCHITECTURE §5.6：数据过滤在进程边界，其余玩家
开图失效），外加逐 tick 确定性哈希——反作弊从猫鼠游戏变成确定性重放验证。

参考：[09 电竞官网](https://www.09game.com)｜[11 对战平台·百度百科](https://baike.baidu.com/item/11对战平台/6602849)｜[知乎·11 平台为何火](https://www.zhihu.com/question/20510081/answer/23130978)｜[中华网·11 服务器建主](https://soft.china.com/soft/1488056.html)｜[搜狐·对战平台时代变迁](https://www.sohu.com/a/243512765_100209402)

## 2. 系统总览

```
                          ┌──────────── 控制面（HTTPS/WSS，低频）────────────┐
                          │                                                 │
  ┌──────────┐  登录/排队/战绩 ┌──────────────┐    ┌────────┐    ┌────────┐ │
  │  客户端   │ ════════════▶ │  FastAPI 网关  │──▶ │ MySQL  │    │ Redis  │ │
  │ (Rust)   │ ◀──────────── │    lobby      │    │ 事实源  │    │队列/缓存│ │
  └────┬─────┘  match_found  └──────┬───────┘    └────────┘    └────────┘ │
       │                           │ 内网 HTTP（分配/战报/心跳，HMAC/mTLS） │
       │ 一对一房间token直连         ▼                                           │
       │                  ┌─────────────────────┐                              │
       │   数据面          │  对局服务集群 (Rust)  │  录像落盘 ──▶ 共享存储/对象存储│
       └════════════════▶ │  gs-01  gs-02  …    │ ───────────────────────────┘
        (UDP/TCP 锁步命令流) └─────────┬─────────┘
                                结算: final tick hash
                                   ▼
                       申诉/抽检 ──▶ 验证器（w3cli replay/desync 基建）
```

**铁律：数据面不穿网关。** 逐 tick 命令流客户端直连 gs；网关只做元游戏
（meta）。FastAPI asyncio 单线程承载不了锁步广播的延迟抖动，且网关重启不应
断进行中对局（故障隔离，见 §9）。

## 3. 组件职责表

| 组件 | 技术 | 职责 | 不做什么 |
|---|---|---|---|
| lobby 网关 | Python/FastAPI | 账号认证（argon2+JWT）、匹配队列、房间（含 RPG 地图库）、天梯结算与段位映射、战绩面板、赛季、大厅聊天、管理后台、match-found 推送 | 不碰任何逐 tick 流量 |
| MySQL 8 | — | 账号、天梯分、对局历史、赛季、封禁——**唯一事实源** | 不存进行中匹配（在 Redis） |
| Redis 7 | — | 匹配 ZSET、在线状态、JWT 吊销、推送通道 | 天梯分禁入（丢了能重建才进） |
| 对局服务 | Rust/w3server | 命令中继、可视性过滤、录像落盘、tick 哈希、bot 托管（bots.rs） | 不摸 DB；只经 4 个内网接口说话 |
| 验证器 | w3cli 子命令 | 重放录像比对 FNV 哈希 / 双录对拍 | 网关异步调起，不在线路径 |
| 客户端 | w3game+w3render | 渲染、直连 gs | 隔离纪律不变 |

## 4. 数据模型

### MySQL

```sql
users          (id, username, password_hash /*argon2*/, created_at, status)
seasons        (id, starts_at, ends_at, map_pool_json, k_factor,
                tier_json /*rating→段位+星展示映射，09 同构*/)
ladder         (user_id, season_id, rating, rd, wins, losses,
                rating_updated_at,  PRIMARY KEY(user_id, season_id))
game_servers   (id, region /*含线路：电信/网通…，11 双线互联同构*/, rpc_addr,
                cmd_addr, status, last_heartbeat, max_sessions)
matches        (id, season_id, mode /*ladder/custom/rpg*/, map, seed,
                status /*allocating→live→reported→verified→disputed*/, gs_id,
                replay_path, final_tick, tick_hash, created_at, ended_at)
match_players  (match_id, user_id, slot, race, outcome /*win/lose/leave*/,
                leave_tick, rating_before, rating_delta, PRIMARY KEY(match_id, slot))
match_stats    (match_id, slot, hero, kills, deaths, assists, cs, denies,
                gpm, xpm, hero_damage, damage_taken,  PRIMARY KEY(match_id, slot))
                -- 战绩面板数据源：gs 终局从世界终态直抽（权威侧原生，免录像解析）
bans           (user_id, reason, until, issued_by)   -- 公示页只读视图（09 同构）
```

Elo 起步 K=32、初始 1000；玩家可见的是**段位+星**（rating 的展示映射，
赛季软重置参考 09「上赛季段位−2」）；赛季参数放 `seasons` 行，不写死代码。

### Redis 键

```
mm:queue:{mode}   ZSET  member=session_token, score=rating    # 匹配队列
mm:meta:{token}   HASH  user_id, joined_at, expires（TTL）     # 入队元数据
online:{user_id}  STR   gs_id / "lobby"                       # 在线状态
jwt:deny:{jti}    STR   TTL=剩余寿命                           # 登出吊销
push:{user_id}    Pub/Sub                                    # match_found 推送
```

## 5. 内部 API 契约（4 + 2 个）

内网全部带 HMAC 签名头（或 mTLS）。JSON 示意：

**① 分配对局**（lobby → gs，`POST gs:9100/sessions`）

```json
{
  "session_id": "m_8f3a…",
  "game":  { "map": "(2)ConcealedHill.w3x", "seed": 123456789012, "ruleset": "ladder-1v1" },
  "players": [
    { "slot": 0, "user_id": 42, "name": "Nevermore", "race": "O", "jti": "…" },
    { "slot": 1, "user_id": 87, "name": "Thrall",    "race": "H", "jti": "…" }
  ],
  "callback": "http://lobby:8000/internal",
  "join_timeout_sec": 120
}
```

**② 战报上报**（gs → lobby，`POST lobby:8000/internal/matches/{id}/result`）
幂等：`matches.id` 唯一键，重复上报 200-already。

```json
{
  "final_tick": 182340,
  "tick_hash": "0x9c3f1a…",
  "players": [
    { "slot": 0, "outcome": "win",   "leave_tick": null  },
    { "slot": 1, "outcome": "leave", "leave_tick": 150020 }
  ],
  "stats": [
    { "slot": 0, "hero": "U001", "kills": 8, "deaths": 2, "assists": 11,
      "cs": 152, "gpm": 512, "hero_damage": 18400 }
  ],
  "replay_path": "2026/11/05/m_8f3a.w3r",
  "duration_ms": 918000
}
```

**③ gs 心跳**（gs → lobby，10s 周期：active_sessions/load/mem；30s 未见判死）
——**gs 侧循环已落（2026-11-08，第三百一十二刀）**：`w3net::intapi::host::
spawn_heartbeat_loop`（thread+current_thread runtime+interval；首拍立即发
不占一个判死周期）+ `HostConfig.active_sessions` 计数守卫（起局 +1 /
**终局回调拍** −1——对局结束后 server 线程仍存活，挂线程结束会虚高）+
`w3cli intapi --gs-id` 接线（gs_id+lobby 双全才启）。load/mem v1 零值
（Windows 标准库无 loadavg/RSS；sysinfo 决策归部署刀）；循环无优雅停机面
（编排要停机时给 stop 通道归部署刀）。**lobby 判死闸已落（第三百一十五
刀）**：`start_match` 分配前查心跳台账新鲜度（`LOBBY_GS_ID` 配置对上才启
——未配置/台账无记录 = 旧部署兼容跳过；过期 503 明拒，只读闸不回滚房间
态）；`/healthz` 带 `gs_id`+`gs_heartbeat_age` 活性面。缺席判负/回队列
（产品语义未定档）、心跳台账 30s 后台清扫（现读时判，无台账膨胀问题）
归 P3+
——**gs 侧循环已落（2026-11-08，第三百一十二刀）**：`w3net::intapi::host::
spawn_heartbeat_loop`（thread+current_thread runtime+interval；首拍立即发
不占一个判死周期）+ `HostConfig.active_sessions` 计数守卫（起局 +1 /
**终局回调拍** −1——对局结束后 server 线程仍存活，挂线程结束会虚高）+
`w3cli intapi --gs-id` 接线（gs_id+lobby 双全才启）。load/mem v1 零值
（Windows 标准库无 loadavg/RSS；sysinfo 决策归部署刀）；30s 判死归 lobby
P3；循环无优雅停机面（编排要停机时给 stop 通道归部署刀）
**④ 健康检查**（lobby → gs，`GET /health`）
**⑤ 玩家加入**（客户端 → gs：房间 token = lobby 签名 JWT，
`claims={match_id,user_id,slot}`，TTL 5min；gs 用 lobby 公钥**本地验签零回调**）
**⑥ 验证任务**（lobby 内部：subprocess 调 `w3cli` 重放比对，见 §7）

## 6. 核心时序：排队 → 开局 → 结算

```
1. 排队   C ──POST /queue/join──▶ lobby ──ZADD mm:queue──▶ Redis
2. 撮合   lobby 每秒循环：先按 region/线路分桶（11 双线互联同构），
         桶内窗口 w = 50 + 20×已等秒数
         ZRANGEBYSCORE 圈人 → 满 2 人 → MySQL 建行 status=allocating
3. 分配   lobby 选负载最低 gs ──POST /sessions──▶ 200 → matches.status=live
         lobby 签发两张房间 token（JWT）
4. 通知   lobby ──Pub/Sub push──▶ 双方 {cmd_addr, session_id, token}
5. 进房   C ══带 token 直连 gs══▶ 验签 → 绑定 slot → 锁步开局
         （join_timeout 未到齐 → gs 报缺席 → lobby 判负/回队列）
6. 对局   C ⇄ gs 命令流；gs 录像 + tick 哈希；掉线者 bots.rs 托管
7. 结算   gs ──POST /result──▶ 验签 → 事务（matches/match_players + Elo 变动）
         → status=reported → WSS 通知双方
8. 抽检   lobby 定时/申诉触发 ⑥ → status=verified/disputed
```

## 7. 与现有资产的衔接（本设计的仓库特有价值）

| 现有资产 | 平台层怎么用 |
|---|---|
| **确定性核心**（§5.5 逐 tick FNV-1a 哈希） | 战报带 final tick hash；抽检/申诉 = 重放命令流比对哈希——「这局没被篡改」是**确定性函数**，原版 P2P 做不到，天梯公信力的信任根 |
| **w3replay + w3cli replay/desync**（4.3/4.4） | 验证器不新建：抽检走单录像哈希比对；gs 双录（余量）走 `desync` 对拍 |
| **w3proto JoinTok**（116 刀 16B 令牌认座） | 房间 token 的载体/先例：方向是 lobby 成为**唯一令牌签发方**，w3net names 台账「(名, 令牌) 认座」口径不变；JWT↔16B 形态统一记余量 |
| **断线重连**（4.1：按名保留原座 + 重挂） | 平台层只加「重连窗口/弃赛判定」策略，机制零改动；托管衔接 bots.rs |
| **观战延迟流**（4.2 `--spectate-delay`） | 战绩页观战入口 = lobby 下发观战地址给第三客户端，延迟窗防信息倒灌已有 |
| **w3g 驱动器**（4.3 双局自回归基线） | 平台不直接用；录像归档格式沿用 W3RP，跨版本行为漂移仍由 4.3 守 |
| **世界终态数据**（server-authoritative 原生红利） | 战绩面板的 KDA/补刀/GPM/伤害由 gs 终局从世界终态直抽进战报 `stats` 段——09 靠赛后录像解析补的课，权威侧原生免修 |

## 8. 两侧改动清单

### Rust 侧（w3sim 零改动）

| 位置 | 改动 |
|---|---|
| `w3server`（新模块，如 `intapi.rs`，`server` feature 门控） | axum 内网面：`/sessions` `/health` `/join` |
| `w3server` | 战报上报客户端（reqwest + 指数退避重试 + 幂等键）；心跳 |
| `w3server` | 房间 token JWT 验签（lobby 公钥，部署时下发） |
| `w3net` 客户端 | 直连地址/房间 token 改从 match_found 消息取（现为配置写死） |
| `w3cli` | 验证子命令收口（replay 哈希比对已有，加 `--expect-hash` 之类出口） |

### Python 侧（仓库根 `lobby/` 目录，与 `crates/` 平级——不进 Cargo workspace）

```
lobby/
  app/
    main.py          # FastAPI 装配
    api/             # routers: auth / queue / ladder / admin / internal
    services/        # matchmaker / allocator / rating / reporter / verifier
    models/          # SQLAlchemy ORM（§4 八张表）
    schemas/         # Pydantic
    core/            # 配置、JWT 签发/验签、HMAC、依赖注入
    tasks/           # 匹配循环、心跳超时、赛季切换、抽检验证
  alembic/           # 迁移
  tests/
```

## 9. 信任与安全 / 失败域

```
外网暴露面 = lobby:443 + 各 gs 命令端口（UDP/TCP）
内网（gs⇄lobby、gs⇄存储）= 私有网络 + HMAC/mTLS
信任根链：天梯只信「已注册 gs」的战报（gs 不自注册，部署清单 provisioning）
         战报可信度由 tick_hash + 抽检重放兜底；客户端永远不是信任方
```

| 什么挂了 | 影响 | 进行中对局 | 恢复 |
|---|---|---|---|
| lobby | 不能登录/开新局 | ✅ 不受影响 | 重启即好 |
| Redis | 不能匹配 | ✅ 不受影响 | 队列丢失，重排 |
| MySQL | 不能登录/结算 | ✅ 不受影响 | gs 战报重试至 DB 回来 |
| 单 gs | 该机局中断 | 其他 gs ✅ | 录像重放判局/重开；心跳判死后不再分配 |
| 玩家掉线 | 该玩家断线 | ✅ 继续（bot 托管） | 重连窗口内回原座（4.1） |

## 10. 部署形态

**开发（docker-compose 一机全跑）**：mysql:8 / redis:7 / lobby / gs-1 / gs-2
（gs 镜像 = w3cli `server` feature），录像卷 `./replays` 共享挂载。

**生产**：lobby ×2（LB 后）+ MySQL 主从 + Redis 单实例 + gs 按区域 N 台 +
录像 MinIO/S3。此拓扑撑到数千同时在线不动骨架。

## 11. 演进阶段（每阶段独立可用，P1 前单机模式零影响）

| 阶段 | 内容 | 验收 |
|---|---|---|
| P1 | Rust 侧：内网 API + 房间 token + 战报上报 | 手动 curl 建房打通一局 |
| P2 | Python 侧：登录 + 大厅双模式——房间（含 RPG 地图库，11 托管同构）手点加入 | 两客户端约战成功；RPG 图能开 |（**L1 已落** 2026-11-07 第 259 刀：`lobby/` 骨架——注册/登录/JWT（scrypt 起步档，argon2 接线记余量）+ 房间 v1 全生命周期（open→full/closed、房主离场解散）；内存 Store、pytest 13 绿零外部依赖——MySQL/Redis 持久化、launch 分派（接 P1 intapi）、匹配队列归 L2+）；**L2 已落**（2026-11-07 第 272 刀：launch 分派——满员 → 房主 start → gs `POST /sessions` → 每成员进房令牌 `{cmd_addr, token}`（令牌即座位互不可见）；launching 瞬态状态机/失败回滚；pytest 20 绿）；**L3 已落**（2026-11-07 第 274 刀：gs→lobby 收件面 `/internal/matches/{id}/result\|absent` + `/internal/heartbeat`——HMAC-SHA256 验签（对 raw body）、幂等 200-already 对齐 Rust Reporter；真进程对拍 e2e（uvicorn × w3cli intapi builtin 3v3：两客户端约战 → gs `/join` 跨实现 JWT 认座〔PyJWT 签 ↔ jsonwebtoken 验〕→ TCP 直连整局 + 缺席回环；顺修 gs 回执 0.0.0.0 不可直连缺陷）；pytest 31 绿。gs 心跳循环（10s 周期宿主任务）、缺席判负/回队列、RPG 地图库归 P3+） |
| P3 | Redis 匹配（region 先行）+ Elo/段位映射 + 战绩面板（stats 直落库） | 排队→自动开局→段位变动→面板可查 |
| P4 | 赛季（软重置/段位继承）+ 抽检重放验证 + 管理后台（封禁/申诉/**公示页**） | disputed 流程可演练 |
| P5 | 重连窗口策略 + 托管打磨 + 地图池轮换 | 拔线 30s 回原座不弃赛 |

## 12. 假设档与余量

- **假设档**：1v1 天梯先行（组队 Elo 车队膨胀问题 P4 再议）；观战免费；
  撮合只按分数+等待（胜率/胜场数不进窗口）；「缺席=判负」简单口径起步。
- **余量**：JWT↔JoinTok 16B 令牌形态统一；gs 双录 + `desync` 对拍抽检；
  房间模式高级治理（密码房/观战位/地图上传审核）；段位映射表热更与定级赛；
  region/线路分桶与跨区延迟权衡；RPG ruleset 与地图库治理；万人房间的
  pub/sub 分片；社交（好友/频道/私信）；组队/车队匹配（Glicko-2 升级点）；
  录像对象存储生命周期管理；观战付费墙语义（M6 运营策略，沿用 4.2 余量账）。
