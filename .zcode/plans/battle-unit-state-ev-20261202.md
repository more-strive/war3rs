# U1-EV 窗任务记录：单位状态与属性 native 族 140 名全链取证（E-0318）

- **日期**：2026-12-02
- **窗口角色**：U1-EV 窗（纯零桥取证，零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）
- **开工基线**：`git fetch` 后 `HEAD == 67b59a4b`（main；E-0317 窗口工作树行未入 HEAD）；收班对账 HEAD=`017bd5a3`。开工时 `E-0318` 全库零占用（`EVIDENCE.md` 末号 E-0316，E-0317 在途）；本窗于 16:16:40 在 `docs/evidence/e0318.md` 正式认领 E-0318、取 battle **R53**（后开 G1-EV 窗让号 E-0319/R54，已见台账）。
- **目标二进制哈希核对**：
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（一致；size 13187048，ImageBase 0x6f000000）
- **目标**：清除 `docs/matrix.md` §3.3 行「单位状态与属性 native 族 163｜23｜140」——把 140 个未转录实现体机械归档，覆盖 Q1 全量普查与 Q2–Q6 高频面（位置/朝向/翼高/寻路/移动参数；生命/状态/暂停/爆炸/伤害/食物；外观/动画/视野/用户数据/点值/库存/商店/池；谓词/归属/同盟/型别/增益/睡眠/组；事件取值/恢复/随机放置/命名创建/救援），产出分组 `CUnit` 字段偏移表与首批可落码契约 U1–U8，并给出真字节双跑向量。

## 证据与依赖（查库先行，不重复取证）

- **E-0211**：`native_coverage_audit_e0211::family()` 机械口径与 `evidence/summaries/e0211-natives.txt` 名/入口表（本窗 Q1 复现 163｜23｜140 的唯一来源）。
- **E-0240／E-0247**：生命 stat 块、写终端 `0x6f10e2c0`、死亡域（Q3 伤害入口只作交界引用）。
- **E-0250／E-0253／E-0259**：运动/寻路/A*、`vt+0xb8` 位形读、雾脏位（Q2 位置链引用）。
- **E-0264**：CUnit vt 槽/叠层/影（Q4 呈现链引用）。
- **E-0309／E-0314**：CItem、Widget 生命/坐标/致死门（Q3/Q4 交界引用）。
- **零 REA job**：全部证据来自盘面零桥 Capstone 反汇编＋`evidence/parsers/uc_emu32.py` 真字节执行台。

## 探针与产物

- `evidence/parsers/probe_e0318_unit_static.py`（sha256 `3504ca40…36dfeb`）→ `evidence/summaries/e0318-unit-static.txt`（sha256 `6ced7953…23749cb`，244 行，**99/99 PASS**，双跑同哈希）。
  - 产出：Q1 163/23/140 机械对齐；140 名有序表 sha1 `8b8277e1…a621`、`name=fn` 钉址表 sha1 `ab920990…f98`；140 体 `.text` 边界/收束普查；门覆盖 92/140；tag 体 11；Q2–Q6 分桶 21/14/36/41/28；140 名逐名 `calls/vts/jt` 普查表。
- `evidence/parsers/probe_e0318_uemu.py`（sha256 `2b0bf1e5…ab2030`，依赖 `uc_emu32.py` sha256 `09b83d26…ab988f`）→ `evidence/summaries/e0318-unit-uemu.txt`（sha256 `9a62eb79…24145daa`，143 行，**111/111 PASS**，payload sha256 `28aa23f3…f524`，双跑同哈希）。
  - 对拍名表 38 名，其中 36 名经真字节执行（T01–T27）：`SetUnitX/Y/Position/PositionLoc`、`Set/GetUnitFlyHeight`、`SetUnitVertexColor`、`GetUnitState`、`UnitAddType/RemoveType`、`UnitSetConstructionProgress`、`UnitSetUsesAltIcon/Exploded/CreepGuard`、`IsUnitPaused`、`UnitIgnoreAlarm(Toggled)`、`UnitIsSleeping/WakeUp`、`KillUnit/SetUnitInvulnerable`、`UnitAddIndicator`、`Get/SetUnitFacing`、`GetUnitFoodMade/Used`、`UnitInventorySize/ResetCooldown`、`SetUnitPropWindow`、`UnitAddSleep`、`UnitRemoveBuffsEx`、`GroupAdd/RemoveUnit`、`UnitApplyTimedLife`（Timer 邻接）、`SetUnitColor/Scale`、`GetUnitAcquireRange`、`SetUnitAnimationByIndex/UnitSuspendDecay`（静态骨架）。
- 证据档：`docs/evidence/e0318.md`（Q1–Q6 事实、CUnit 偏移表、契约 U1–U8、未决①–⑩、勘正 K-1..K-4、真字节向量索引）。

## 关键事实摘要

- **Q1**：163＝E1 单位桶；23＝显式臂 21＋恒等转换 2；140＝未转录实现体。全 140 体在 `.text [0x6f001000,0x6f94de9a)` 且以 `ret`/尾跳收束。
- **Q2**：`SetUnitPosition`＝打断 `0x6f662cc0`＋`vt+0x180` 10 参移动令；`SetUnitX/Y`＝`vt+0xb8`→`0x6f03b720`→`vt+0xb8`→`0x6f03b630` 直写（z=0.0f），无打断/无 0x180；`SetUnitPositionLoc` 读地点 `+0x24/+0x28` 委派。
- **Q3**：`GetUnitState` state<4 放行；`KillUnit`→`vt+0x124(0.0f)` 无门；暂停 bit21／爆炸 0x2000／食物 0x300／alt icon 0x200；建造进度无符号 min(,100)。
- **Q4**：顶点色无符号夹 0..255→ARGB 写 `+0x2d4`（`(-1,300,256,0)→0x0000ffff`）；`UnitAddIndicator` 写模型 `+0x3bc`；动画四式共核 `0x6f1f7280`（rarity 1→0x10 其余→0x20）；`ShowUnit` 隐藏 `vt+0x84`/显示枚举→`vt+0xd0`→`vt+0x80`。
- **Q5**：`IsUnitAlly` 经 `vt+0xec` 属主→`0x6f23de10(+0x38)`→`0x6f039860` 掩码；型别表 `0x6f966448`（9 型）＋字节门（11/12/13 拒）；睡眠/警觉共用 `[+0x20]` bit7；组增删 `0x6f209ef0/0x6f2270f0`。
- **Q6**：19 个事件取值全经事件泵 `0x6f1e5d90`（`GetFilterUnit` 例外走 `0x6f26b670`）；`RestoreUnit`/`PlaceRandomUnit`/`CreateUnitByName*`/`SetUnitRescuable` 入口链钉。

## 未决项（非阻塞，细节见证据档）

- ① `ShowUnit`/`GetUnitRallyUnit` SEH 体未逐句转录；② 单位池对象布局；③ 动画词表与 x87 返回口径；④ `GetUnitLevel` 幻象两体；⑤ 型别掩码助手 `0x6f1daf80` 内部；⑥ 伤害域（`UnitDamagePoint/Target`）与事件 `0xfdd1f00e` 载荷下批；⑦ 19 事件取值逐名事件码映射；⑧ `0x6f0527e0` 精确数值语义（E-0313 §S 已证近 IEEE）；⑨ 商店/池/集结下游体；⑩ 集结包点体与 E-0253 点域对齐。

## 验证结果（实跑输出）

- 静态探针：`-- 断言 99/99 PASS；140 名 sha1=8b8277e126580af12b3e048166cf83fe8e12a621；钉址 sha1=ab92099013d490ab0db36a3f4538c770f8eb0f98`；双跑文件 sha256 同为 `6ced7953e57a96ca58ba20bc439e29d043ded7914181eb5de83c6835023749cb`。
- 真字节探针：`-- 断言 111/111 PASS；对拍名表 38 名 sha1=e5be2e1c167abd5dc296fb905aac1cd5ba113d92`；输出体 payload sha256 `28aa23f39892d4a0ae399ca9c99d5f456fcd7a3a734404df12090c2b9771f524`；双跑文件 sha256 同为 `9a62eb79aa3d0b5c32e60bcf2d22bad455c8ada9a9c4e21b5c1a4e9824145daa`。
- 索引格式回归：`cargo test -p war3 --test evidence_index_format` → `test result: ok. 5 passed; 0 failed`。
- 零 `crates/` 改动（`git status` 仅本窗探针/摘要/文档；他窗在途改动未触碰）。

## 下一刀

写码窗消费 **U1–U8**（140 native 入桥：单位门/空句柄语义、位置三通道分叉、状态位面、型别掩码表、事件泵取值）；未决①–⑩ 按子系统分窗补取证（优先 ⑥ 伤害域与 ⑦ 事件码映射）。
