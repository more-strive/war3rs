# 任务记录：BATTLE-KNIFEPACK-EV（battle 台账对账包装笔·纯取证零码·挂可写刀专项）·2026-12-20

## 目标

调度应「写码队列空转」专项派的挂刀包装窗（GLM-5.3-Flash·零码零桥零新 REA job）：专扫 `docs/evidence/e0335.md` 近期已闭合热键链证据节（R603–R609 六节），逐面裁定「可独立实现」与否，把可实现的面正式挂到 `docs/tracks/tr-battle.md`「可写刀」行，供独立写码窗消费；不可实现面如实登记暂不挂及原因，不造面。

## 证据 ID（只引不重取·零新 REA job）

- E-0335（e0335.md）：R603 HOTKEYTRIG-EV／R605 HOTKEYTRIG-EV2／R606 HOTKEYTRIG-EV3／R607 OVR340-EV／R608 TAILJUMP-EV／R609 AFB0-EV 对账销案笔（六节全部现读）。
- 交叉既档（对账注记用）：E-0328 增补五十三/五十四（e0328.md·R578/R581·376360 主代码 extent 与 FUN_6f3752c0 真界三分）、E-0340 增补（R588·0x6f03afb0 own-body 全转录）、R555 S-CAL4（0x62f7b0 销案承载）。
- 消费面核对（现读 crates/war3/src）：game_input/ctrlgroup.rs（376360 数字键/组唤回面已承载＋376020/3752c0 沿留登记）、world_runtime/attack_chain/death.rs（65c480 callee 级死亡链七步已消费）、game_hud/resources/command_bar.rs（3ac790 PUSH_FACE_AC790 已消费·e0333 F3 单源）、game_input/ability_override.rs（EV3 三型核＋OVERRIDE_CENSUS 初版）、world_runtime/spell/data.rs＋class_effects.rs（6f3f6c10 BuffID getter 已消费）、0x6f03afb0 四面已消费（camstate/camera.rs·script_runtime/variable_events.rs·tick_exec/native/game_state.rs·world_runtime/attack_chain.rs）。

## 扫描节清单与每刀裁定（挂 5＋暂不挂）

裁定标准三条逐条核对：①证据节含完整输入/预期（探针钉值·SEQ PIN·站锚表）②明确代码入口与承载面（现读 crates 后给建议路径·不落码）③同域可跑套件通道。

| 节 | 面 | 裁定 | 依据（三条） |
|---|---|---|---|
| R603 | 热键字符→按钮触发码换算链（字母域克隆体→12 卡槽查读→27 订单 id 对拍链→flags 子分派＋薄壳臂/臂表锚） | **挂⑩** | ①98/98 PIN 全 ②game_input/hotkey_trig.rs（新）③battle_input_hotkey_e0335.rs 骨架；数字键两级表面复用⑦ ctrlgroup.rs 单源不重写；FUN_6f3752c0 逐支＝ctrlgroup 边界沿留行兑现 |
| R605 | +0x5ac 设键装载链（wrapper→分派双臂→线性查读→两路写→tooltip 刷新闭环＋getter＋16 写方站普查） | **挂⑪** | ①90/90 PIN 全 ②game_input/hotkey_bind.rs（新）③同套件分节或骨架；3ac790 已消费在库＝复用不重写 |
| R606 | 热键清位体＋3ab180 段 A–J 站序模型 | **挂⑫** | ①48/48 PIN 全（真界 SEQ 670＋a7960 SEQ 219）②同 hotkey_bind.rs（互为专属单元·caller 独占）③套件同⑪；进入通道运行期沿留＝模型只落段级站序 |
| R607 | CAbility +0x340/+0x344 覆写族长体模型（census 穷尽＋同构族归并＋族级语义钉五族） | **挂⑬** | ①104/104 PIN 全（69 长体全 SEQ 3,789 条）②ability_override.rs 扩展（现有单源）③battle_input_e0335c Q8 节扩展或骨架；四大体逐句深面不挂＝段级叙事域窗沿留（盲转录会越证据） |
| R608 | 死亡守卫体 0x6f65c480 门序模型＋0x6f6ba9a0 偏移垫 | **挂⑭** | ①45/45 PIN 全 ②world_runtime/attack_chain/death.rs 扩展（callee 链不重写·增量＝门序站序模型）③battle_attrpub_e0264 扩展或骨架 |
| R609 | AFB0 销案笔 | **暂不挂** | 销案笔零新证据面；0x6f03afb0 own-body 既档四面已消费在库＝引用即闭零可写面 |

暂不挂余清单（16 项·原因逐条在台账 R611 节＋e0335 包装注记节）：R603 互斥门写方半边销案（R589 既档）／0x6f3a1f30 臂归属未裁／callee own-body 族五体（R605⑨ 与 R581① 并案）／27 订单 id 业务名＋特码业务语义（纯语义沿留）；R605 实参值语义与热键字符映射（他机）／0x6f3b1050·0x6f3b1020 零引用通道（他机）；R606 3ab180 进入通道（他机）／0x6f3abb30 thunk slot75 归属类（域窗）；R607 新登记 callee 88 目标（域窗按需）／0x62f7b0（R555 销案）／6f3f6c10（已消费）；R608 closure 三体逐句承原样／0x6f49ae4b 宿主归容＋CEffectProcedural 全表（域窗）。

## 对账注记（原文不回改·消费前置核对项）

1. FUN_6f376360 extent 双读在档：e0328 五十三 主代码 2191B/634 sha 56915e49（ctrlgroup.rs 头注承载·数据岛 [0x6f376bef,0x6f376c60) 外置）vs R603 全 span 2454B/746 sha 70b51a0c＝边界口径差非矛盾（R603 线性含数据岛字节）；数据岛表以 ctrlgroup.rs BYTE_TABLE/JUMP_TABLE 单源为准不重转录。
2. FUN_6f3752c0 逐支＝ctrlgroup.rs 边界 3 沿留行＋R605⑨「与 R581① 同面并案」双登记在档＝⑩挂出即兑现路径（消费⑩时并读 e0328 五十三/五十四防重复转录）。

## 实现范围（零码）

- `docs/tracks/tr-battle.md`：可写刀行尾追加⑩–⑭（内容锚恰一行·其余零触碰；前沿行/R610 节＝姊妹窗 BATTLE-IDXWRAP-EV 零触碰）。
- `docs/evidence/e0335.md`：增补「对账包装笔（KNIFEPACK-EV）」节（纯 LF 尾追加）。
- `docs/EVIDENCE.md`：E-0335 行增补列合并瘦身一笔（三 token 合并→「HOTKEYTRIG×3＋OVR340＋TAILJUMP＋AFB0（R603–609）」·承载＝e0335 四节头在档机械核）＋尾 token「；KNIFEPACK（R611）」＝格 159→155≤160·段全≤50〔4/27/29/32/43/15〕（index-row 保行尾·恰一行差恰一格差）。
- `.zcode/plans/battle-parity-ledger.md`：R611 节（纯 LF 尾追加）。
- 本任务记录。

## 资源/REA 依赖

零新 REA job、零桥、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；零 crates/、零 evidence/parsers·evidence/summaries 触及。

## 未决项

- 暂不挂 16 项（见上）；376360 extent 双读＝消费前置核对项（对账注记①）。
- 五刀挂号待独立写码窗消费（本窗不自任接续·落库即补位制）。

## 验证结果

- 构造：blob 全部自 HEAD（45527e38858a＝本机 origin/main·班中基点自 d37b6e357 前移一笔〔RENDER-V7A0-EV render R266·与本面零共享档交集＝EVIDENCE.md 异行 E-0291〕）现读重建，显式 --base；构造断言全过（可写刀行恰一行锚·R611/包装注记节零占用·cell6 格长段长断言）。
- `cargo test --workspace --test evidence_index_format`：**6 passed 0 failed exit 0**（blob 回灌工作树后跑·跑前跑后 EVIDENCE.md sha256 对拍 IDENTICAL·读数见下）。
- 全量未跑（多窗口令；本刀零 cargo 行为面）。

## 收尾

git status --porcelain 复核无本窗残留（他窗在途件零触碰零卷入）；push 后简报。
