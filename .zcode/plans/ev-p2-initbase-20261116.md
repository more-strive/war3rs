# ev-p2-initbase：InitBlizzard 后续 native 静态取证（E-0245）

- 日期：2026-11-16。性质：**纯取证窗**——零行为代码、零 crates 改动、零语料改动。
- 证据 ID：**E-0245**（让号两次：E-0243 已被 ev-p0-pagebind 正式登记〔本窗脚本头注记为非规范认领形，后到让号〕；E-0244 已被 ev-p1-mousehit 认领）。
- 目标：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工复核吻合；6 job 全部 subject 同值）。

## 目标与承接

- 承接 E-0211 增补Y 停点：Booty Bay main 停在 SetPlayerAlliance@0x6f1f6030（"blizzard.j 初始化带=InitBlizzard 面下一刀"）。
- 范围：InitBlizzard 中玩家联盟/槽状态/Rect/Force 基础容器族+带内小件；不负责 DNC 时间推进/GameState 激发/伤害/单位工厂/移动/触发器求值（只记依赖接口）。

## 证据与资源依赖

- 查库先行：目标族全部仅 e0211-natives.txt 注册面（fn VA），docs/evidence/ 全文零体级命中→空洞确认。
- 共享 REA：driver 24588 热桥全程复用（零冷桥/零目标切换/零 driver 终止）；rea-job.mjs 6 job 44 调用全 ok。
- 产物：jobs×6+raw×8+summaries×2（closure 462 行 sha256 266ffa16…；bodies sha256 ff58eb30…）+parsers×2（双跑同哈希验讫）；全部列档 e0245.md §0（raw sha256 全表）。
- 语料：common.j（War3Patch 166690B 9cb04da1…=E-0240 吻合）/blizzard.j（War3Patch 451847B d290865b…）/war3map.j（Booty Bay 嵌套 21075B e040822d…）。

## 实现范围（取证结论，供写码窗）

- 四族体级+汇编级契约全落 e0245.md §2-§8：联盟域布局（玩家+0x38 域根→域根+0x38+type·0x10 CAgentPtr→对象+0x78 位掩码；置/清位原语携旧值释放）、槽状态双读（+0x270/+0x268，fail 0/5）、Rect 四字段（+0x24/28/2c/30 minmax 折叠+借出链+句柄注册+失败读 0.0f）、Force 容器（成员=+0x38 代理+0x78 位掩码 set/clear；枚举=清零重建+槽状态门+上下文压栈 session+8·0x10+0x94；null 过滤器免疫）、Filter（code 缓存=E-0211S 同表第二次互证+E-0239 借出链+vt+0x7c 装码）、SetPlayerState（{0xf,0x10}×10 汇编定谳+{1,2}钳 10⁷）、科技 GetOrAdd+0x18 写、四读侧字节直读（gamespeed=fog=version 定值）。
- main 推进判定（§9）：本刀+在库面可推 main **至完成（码 1）**；界外依赖清单九项显式登记。
- 勘误候选两条归 E-0211W（FUN_6f24d8a0 语义收窄）/E-0211S（缓存共用）。

## 未决项（e0245.md §10 ①-⑧）

①per-type CAgentPtr 解析寻址内部形；②FUN_6f215590 体；③SetPlayerState state 索引寻址实参形；④+0x270 写方（会话域）；⑤枚举 [代理+0x3c] 预设语义；⑥FUN_6f1c3460 0x10000 双代理门；⑦vt+0x5c 析构槽逐类；⑧四读侧 invalid_request 入口缺席原因（字节直读已闭合）。

## 验证结果（只验本窗）

- 双跑确定性：closure/bodies 两脚本连续两次同 sha256（验讫）。
- raw 哈希：8 件全钉（e0245.md §0）。
- 提取一致性：GetGameSpeed 后继体解码=GetGameTypeSelected（W 档字节级复现互证）；GetPlayerController fail=5=MAP_CONTROL_NONE 与 common.j 值域闭环；Filter 缓存与 E-0211S 同形；借出链与 E-0239 同链（第四/五次互证）。
- 索引纪律：`cargo test -p war3 --test evidence_index_format` 5/5 绿（见下）。
- 不跑全仓 test/build；不跑地图执行；不触他窗专项。

## 交付物清单（本窗提交面）

- docs/evidence/e0245.md（新）、docs/EVIDENCE.md（+1 行/计数 240）、docs/TRACKS.md（TR-BATTLE 范围+挂号 bullet）、docs/evidence/e0211.md（尾承接注记 3 行）
- evidence/jobs/ev-p2-initbase-*.json ×6、evidence/raw/out-2026111615{2420,2429,2430,2638,2958,3328,3429,3538}-ev-p2-initbase-*.json ×8
- evidence/summaries/ev-p2-initbase-{closure,bodies}.txt ×2、evidence/parsers/ev-p2-initbase_{scripts,summarize}.py ×2
- .zcode/plans/ev-p2-initbase-20261116.md（本档）
