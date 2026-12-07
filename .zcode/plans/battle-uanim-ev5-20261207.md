# UANIM-EV5 动画域沿留清账（对局线纯取证窗，2026-12-07）

## 目标

把 docs/evidence/e0336.md「增补（UANIM-EV4，R141）」沿留与「消费注记三（UANIM-W5，R151）」新登记观察一次铺满定谳，交付落码契约给后续纯消费写码窗。零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零行为代码。

六面：
1. 面① 'lga+' 容器 vtable 静态定位：FUN_6f03ed40/ed10/ecf0/ee00 四体三通道零引用＝容器（[unit+0x164]）vtable 成员形、vt 未定位——本窗定谳 vt 身份（packed 区假入口坑在档＝E-0333 EV5 查询壳先例）。
2. 面② FUN_6f655820 native 语义链：唯一进入＝native 臂 0x6f1db100 尾跳、注册串 'ChooseRandomNPBuilding'——语义链存疑，本窗定谳真身与归属。
3. 面③ FUN_6f67a860 三入口运行期调用方：三入口零 E8/零 imm32/零 dword——静态可及面收尾（vtable 槽归属定谳）。
4. 面④ CreateUnit native→创建核间接面：R141 证否＝注册臂 FUN_6f1deef0 薄壳链 7 层 E8 不见创建核——本窗深追闭合或明确证否终态。
5. 面⑤ 0xd019f 十站投递方逐体：FUN_6f65c480 另 2 E8 方（FUN_6f57dac0 五 Cargo／FUN_6f5b6ac0）已知——十站投递方逐体定谳。
6. 面⑥ FUN_6f3613d0 读档重建实参形（R141 沿留末件）。

## 身份核对

- War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓（实测）
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓（实测，testdata/WarcraftIIIFrozenThrone/）
- 开工 HEAD＝`1130636d`（台账末节 R153）；本窗认领 **R157**（开工初认 R154；班中 R154（TIMER-W2 e094d30d）/R155（Q8B-EV2 4b3aae5c）/R156（HUD-W6 2cc46520）三窗相继先落保号，本窗三轮让号实取 R157）（先落保号/后到让号口径，追加前重读 HEAD 末节核定）。
- 任务书引用 HEAD=R151 ab47abdc 已被班中他窗提交前移（R152 JGAP-Q6-W、R153 FXENV-EV6 均纯文档面），e0336.md 在当前 main 可见＝零冲突，继续。

## 证据 ID / 资源 / REA 依赖

- docs/evidence/e0336.md：事实①–⑩＋增补（UANIM-EV3）＋增补（UANIM-EV4）＋消费注记一二三。
- evidence/summaries/e0336d-unitanim-ev4-static.txt（sha ed57273a…，1518 行）：面①–⑥＋v2/v3/v4/v5 补段。
- docs/evidence/e0333.md：增补五（'lga+' 写核 FUN_6f03ed40 全形）＋EV5（packed 区假入口坑：查询壳 FUN_6f58c430 E8 站落 5 字节步距纯 call 带＝线性解码伪宿主，真派发方 FUN_6f1c9460 域选择子带）。
- docs/evidence/e0247.md：增补三/四（FUN_6f65ab50/FUN_6f65c480/24 处理器映射）＋0xd019f 键族（FUN_6f5cb650 buff ctor 三挂/FUN_6f6b3550 BulletDeathTime/FUN_6f6bbf80·6f6bc120·6f6bc250 变体/FUN_6f6bb960·6f6bb9b0 notify 门/FUN_6f6bb960 RTTI＝CEffectImage 三 vtable）。
- docs/evidence/e0332.md：S8 站形（FUN_6f6b3550 槽 +0xa8＝CBulletBase）。
- docs/evidence/e0251.md：门原语 FUN_6f1d03d0 四址批解析（面④链一环）。
- docs/evidence/e0328-misc-ui-flow-static.txt：ChooseRandomNPBuilding 0x6f1db100 ()I 签名在档。
- 产品 R151 落码面（side_type_selector/swim 五臂/swim_gate_query 在库，零触碰只引用）。

## 窗口文件面

- docs/evidence/e0336.md（UANIM-W5 已收班＝面空闲）：新增「增补（UANIM-EV5）」节。
- evidence/parsers/probe_e0336e_uanim_ev5_static.py＋evidence/summaries/e0336e-uanim-ev5-static.txt（命名避让他窗）。
- EVIDENCE.md E-0336 行增补 token／TRACKS TR-BATTLE R154 段／对局台账 R154 节（共享三文档 BLOBFILE 自 HEAD 字节构造）。
- 本任务记录。

## 未决项（开工时登记，收班更新）

- 六面全部定谳（见 e0336.md 增补（UANIM-EV5）节）；沿留登记：FUN_6f03ecf0/ed10 运行期进入面（若存在＝计算寻址）、三 thunk（0x6f655da0/db0/dc0）与 FUN_6f67a860 三入口/位1 族运行期调用方、FUN_6f34f3a0 单例身份、FUN_6f3613d0 链入站 edi 链源、FUN_6f5cb480/6f6bb450/6f5cb751 体域归属、buf 第 3 float（[ebp-0x14]）消费方、FUN_6f65a140 内 0x502/1/−1 常量落位（EV4 面⑥沿留面）。

## 验证结果

- 探针 `evidence/parsers/probe_e0336e_uanim_ev5_static.py` **14/14 断言**（sha256 `a6f315c9…6821b`）→摘要 `evidence/summaries/e0336e-uanim-ev5-static.txt`（46,725 B，sha256 `712248fa…63b2d`）；`--write` 双跑同哈希＋`--check` 逐字节一致（三跑）。
- `cargo test --workspace --test evidence_index_format`：**5 passed / 0 failed，EXIT=0**（blob 覆写工作树后实跑；基 HEAD=2cc46520；首跑红＝E-0336 行漏插「；」分隔符致 W5 段与本报 token 合并 95 字超限，修正分隔符复跑绿）。
- 纯取证窗：零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零 REA job、零行为代码；**全量未跑（多窗口令 2026-12-05）**。
- 号位：开工（HEAD=1130636d 末节 R153）初认 R154；班中 R154（TIMER-W2 e094d30d）/R155（Q8B-EV2 4b3aae5c）/R156（HUD-W6 2cc46520）三窗相继先落保号，本窗三轮让号实取 **R157**（追加前重读 HEAD=2cc46520 末节=156 核定）。

