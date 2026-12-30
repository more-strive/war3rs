# DotA v6.83d 选人公告的单位显示名

## 范围与依赖

- 承上一轮 E-0318 Q5 英雄区域查询。范围为 E-0318 Q4 `GetUnitName`、正常客户端资料供给与真实地图 `QP1` 回归。
- 身份沿 [区域查询任务记录](dota-hero-region-query-20261230.md) 的 War3.exe、Game.dll、DotA SHA-256。静态包装体和地图成员的原始读数见 [E-0318](../../docs/evidence/e0318.md) 及 [摘要](../../evidence/summaries/e0318-unit-name.txt)。查库命中 E-0318 Q4、E-0309、E-0246 批 t、E-0328 的共享查询体，E-0229 的 schema 以及 E-0323 的地图对象资料。零 REA job。
- 公共项复用 `UnitObjDb::field_with_profile`、`objinfo` 显示名解析、`objtxt::TxtObjectTable`、既有客户端资料并表和单位 native 的 `string_result`。HUD 与脚本共用同一份资料，售表仍在 main 后登记。O-2 / O-5 不新增模块或反向依赖。对象标识表、Propernames 与本显示名各循原有契约。

## 写码前证据契约与验收

- 有效单位以 `[unit+0x30]` 的类型 ID 和索引 0 查 `name`；句柄解析失败返字符串空句柄。查无对象名记录或记录计数为零，返回 `Default string`。显式存在的 Profile 名值走原有引号处理和 JASS 串驻留。尚未绑定资料时保留结构化拒绝；既有显式显示名覆盖保留。
- 正常装配用已经加载的单位库和安装/地图 Profile 表；两表先后绑定和车道安装均须生效。对真实地图验证 `Hmbr` 从 CampaignUnitStrings 读得 `Lord of Olympus`、null/已移除单位空句柄、已装载表中缺名回退，并核对 `QP1` 动作结果、选人公告、K1、选集和镜头。菜单 Play 与直进使用同一装配路径，定向验收两种入口。
- E-0328 增补二 Q2 及 `evidence/summaries/e0328-e0314-remain7-static.txt` 锁定 `ForceEnumAllies@0x6f1e0d10` 和 `ForceEnumEnemies@0x6f1e0d50` 的注册签名 `(force, player, boolexpr)`，与 DotA `MCI` 调用一致。现行实现和夹具把末两个实参倒置，导致公告的敌方集合为空。修正该族参数位置，复用现有句柄门、`filter_in_arm` 和 `ForceEnumStation`。验收有效及无效 player、null 与叶过滤式、联盟掩码及上下文恢复，并用显式敌方接收槽核对真实地图公告的名字后缀、槽位和 40 秒时长。
- 自动发射区域进入事件、DotA 正式走时、有效命令与结算仍需产品入口验证。Profile 完整覆盖序、W3U 字段和 TRIGSTR 本地化是独立待证项。

## 实现与验收

- `objtxt::load_unit_profile` 沿用原客户端安装档与地图档并表顺序。菜单 Play 和直接载图在地图 main 前接入同一份单位库及 Profile，main 后再登记售表。两入口均读回酒馆 `n008` 的地图名 `Intelligence (Sentinel - 1)`。
- 真图 `execute_purchase` 仍以显式请求和单价发射出售事件。显式发射区域进入后，`DN→QX1→QP1` 完成英雄登记、选中与镜头切换。另以活跃敌方槽 7 为本地接收方，核对公告记录中的 `Lord of Olympus.` 后缀和 40 秒时长。公告前缀、实际窗口呈现和正常会话的收件分布尚未验收。
- E-0267 的 `region_detect_step` 和 `wire_region_detect` 已有定向回归。产品创建或位置更新尚无调用点，仍需闭合区域检测宿主绑定、provider 门和位置到检测格的输入，才能验证酒馆购买自动触发 `DN`。不能用显式发射结果代替该验收。
- 正式 DotA 两入口均停在 `WorldInitialized / GAME_STATE_NONE`，时钟为零。E-0342 N 的两入口槽带、玩家投影与完成回执仍待原版样本。采集约束及字段见 [开局任务记录](local-match-start-20261229.md) 与 [采集作业单](../../evidence/experiments/e0342-local-start-capture-procedure.md)。有效玩家命令与结算待正式入口走时后验证。

## 验证结果

- `WAR3_REQUIRE_DOTA_CORPUS=1` 下定向回归 176 项通过，0 失败、0 忽略。JASS 过滤式 93、UI/流程桥 14、单位属性 8、真图英雄登记 8、真图购买 4、证据索引 6、单位库 4、Profile 表 5、HUD 选中信息 13、真图命令卡价格与购买 11、区域事件接线 5、客户端三图入口 5。
- `cargo check -p war3 --lib --bin game_client` 通过，客户端保留 12 条既有警告。两份 E-0318 静态探针复跑输出分别与登记摘要一致，`git diff --check` 通过。全量未跑（多窗口令）。未启动原版，未投 REA job，改动留在主工作树。
