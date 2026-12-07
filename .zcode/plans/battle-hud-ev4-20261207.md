# HUD-EV4 取证窗任务记录（2026-12-07；对局台账 R129）

## 目标

E-0333 HUD-EV4 离线取证：给 Q7（肖像双条 FUN_6f3bb8c0）补齐独立验证向量（各门独立早退、缓存命中、阈值相等与两侧、宽度上限、颜色分段），给 Q8（FUN_6f3afd10）核对 +0x260 写入、完成侧清零写方与装载完成条件；复用 FUN_6f57b710 标签证据、补查 FUN_6f46f440→[变体+0xa8] 消费边界；为后续写码窗确定 portrait.rs 可复用路径与剩余行为的可验收契约。全程零原版启动、零 attach、零运行期探针、零视觉模型/OCR/截图推断；本窗零 REA job（查库命中＋零桥 capstone/uc_emu32 补齐）。

## 开工核对

- AGENTS.md、docs/PROJECT.md、docs/CONVENTIONS.md、docs/COLLABORATION.md、evidence/README.md 读毕；docs/EVIDENCE.md/TRACKS.md 索引与 docs/evidence/e0333.md 全文回读。
- 目标哈希 certutil 实跑：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`——与 docs/EVIDENCE.md 基线一致；双探针另逐跑断言。
- 查库命中即引：E-0333 本档（Q1–Q8 四节增补＋消费注记一二三）、E-0333 消费注记三「Q7/Q8 零钉值，补钉归 HUD-EV4」、e0333b §1（FUN_6f037350 47 条钉、装载链 39 条）、e0333a §2（FUN_6f46f440 121 条旧钉——本窗以 108 条 Bin.lines 口径重钉并全解码）、E-0333 §Q3②（FUN_6f398ff0/软浮点三原语/生命比例）、E-0314（FUN_6f667a40/6f667b40/6f03ae60 槽面）、E-0250（[0x6fbb81d4] 运行期 0.0f）、E-0264 增补（存活门 FUN_6f66ea60 定性）。零重复取证。

## 证据 ID 与取证件

- 新增取证件（均在仓内创作，--write 双跑同 sha256、--check 一致）：
  - `evidence/parsers/probe_e0333e_hud_ev4_static.py`（sha256 `3e77f5f7077c03f339149d87f4c3d9919d9b908e7cfd4f67e4e8dd0be0a3dbd7`）→ `evidence/summaries/e0333e-hud-ev4-static.txt`（`3fbe2d525022f963acdd2983fa842b65aef73ec60a482d9d03dafb10bd414487`）194/194：21 整函数钉＋66 站位引证＋引用普查（+0x260 指令级写站 49、肖像族域恰两站；CUnit vt 生命槽唯一；变体链 21 宿主与 +0xa8 读站 11 宿主；FUN_6f3a0420 dword 恰 1＝vt+0xc）＋串/浮点常数＋事件跳转表五项。
  - `evidence/parsers/probe_e0333e_hud_ev4_emu.py`（sha256 `627eee6854da44fdd665700be88fb8ee1644e8471c1d450388c80860751dd9ab`）→ `evidence/summaries/e0333e-hud-ev4-emu.txt`（`a1e4b11d449f492100ee083c8a54bc19818c4d9930d0291ae8000c135eb28edc`）110/110：§1 软加 14 例（含两处引擎对 IEEE 差异登记）＋200 随机点、§2 上取整 24 例＋200 随机点对拍 math.ceil、§3 截断 10 例、§4 双条全体 V1–V11（五门独立早退/缓存命中/宽门恰等/色段阈等/修饰加数/NaN 路径/懒建）、§5 事件臂 S1a–S5、§6 编排 O1–O8＋触发壳 O9–O11。
- 复用既有 raw/摘要：零新 REA job；执行台 `uc_emu32`（本机 .local/pylib unicorn 2.1.4/capstone 5.0.7）；静态基座复用 `probe_e0333_hudres_static.Bin`。

## 关键定谳（详见 docs/evidence/e0333.md 增补（HUD-EV4）节）

1. Q7 五门全式＋各门独立早退向量；渲染态保存/设置/恢复三站；懒建 op 面全常量。
2. FUN_6f0529d0＝引擎软加（a+b；(+0)+(−0)→−0.0、(−inf)+(+inf)→+0.0 两处非 IEEE 实现差异登记）。
3. **FUN_6f053510＝上取整到整值浮点（ceil）**——推翻档文 Q7「FUN_6f052f30（/10）」读法（勘误候选 K9）：HP 显示＝trunc(ceil(life+修饰加和))；MP 无 ceil 直截断（K10）。
4. 修饰求和器 FUN_6f46f570（438 条钉）与四字段加数接线（HP 现值/上限＝B+0x38/A+0x38、B+0x40/A+0x40；MP＝+0x3c/+0x44 对）——栈参机制＝vt 调用前预压、ret 4 弹栈后恰为两次软加的栈参。
5. MP 刷新路零色写（勘误候选 K8）；色恒懒建底色 0xffc3dbff。
6. HP 色段阈等向量（frac==0.6 常量→0xffffff00、==0.3→0xffff5f00、0→红、NaN→红、inf→绿）；宽门恰等保留；缓存两对全等 ⇒ 文本/宽/色全跳但缓存仍重写。
7. Q8 三要素全闭：写站 0x6f3afd4d、清零站 0x6f3924a9（肖像族域内恰此两站＋归属互证）、事件臂跳转表（FUN_6f3a0420＝vt+0xc）、装载完成条件＝两事件投递（0x50068 无条件；0x50069 条件＝[ebp+0x14] 有序非零 ∧ [ebp+0x10]>[ebp+0x14]）。
8. 变体边界：'PnUA' 落 FUN_6f46f440 默认记录链遍历臂；[变体+0xa8]＝'PnUA' 记录 +0xa8；消费边界普查 21 宿主中 11 宿主读 +0xa8（肖像域 6＋其他域 5，逐站钉）。

## portrait.rs 消费点映射（交 HUD-W4 写码窗）

- 可复用：`life_frac`（H16，色段输入）、`hp_color/hp_text_color`（H17——本窗补阈等向量）、`stat_pair`（MP 读数域——补「无 ceil 直截断」注记）、`set_unit`（H18——忙位门补生命周期语义）、`appearance_path`/`detail_frame`/`switch_detail` 不在本窗面。
- 新增面（D1/D2 契约，e0333.md 增补节）：双条刷新核（门序/懒建 op/HP ceil 链/MP 直截断/缓存先写后比/宽门/色段）＋忙位生命周期（写/清零站、事件臂、编排与触发壳）＋修饰加数显式输入（FUN_6f46f570 逐字段转录沿留）。

## 未决项（移交清单；详见 e0333.md 增补节）

①FUN_6f46f570 逐字段转录（聚合槽→统计字段映射）；②0x50065/66/67 叶体与 0x50069 重放链真体逐句；③FUN_6f7c0480/6f7c0420 体级；④'PnUA' +0xa8 字段语义域；⑤E-0333 既有未决①②③⑤⑥⑦⑧维持。

## 实现范围

零 `crates/` 触碰（纯取证窗）。落库件＝两探针＋两摘要＋docs/evidence/e0333.md 增补节＋docs/EVIDENCE.md E-0333 行 token＋docs/TRACKS.md TR-BATTLE 行 token＋台账 R129 节＋本任务记录。

## 验证结果

- 双探针实跑：static 194/194（`--write` 后 `--check` OK）、emu 110/110（同法）；两摘要双跑同哈希（值见上）。
- evidence_index_format：隔离树（git archive HEAD=4fcfab06＋本窗 EVIDENCE blob＋e0333.md 工作树件叠置、独立 CARGO_TARGET_DIR、testdata Junction）**5/5 EXIT=0**——首跑红一测「E-0333 增补列单段 61 字超 50」，token 压缩为 42 字（"HUD-EV4：Q7 双条全链与 Q8 忙位三要素＋变体 11 宿主（K8–K10）"）后重建 blob 复跑全绿；隔离树收尾 Junction 先摘零残留、isotree/iso-target 删除，blob 留 `.local/hud-ev4-20261207/blobs/` 作账目复现记录。
- **全量未跑（多窗口令 2026-12-05）**；本窗零 Rust 触碰，无 cargo check 面。

## 过程事实（自纠实录）

- 指令级 +0x260 写站普查两轮：原始字节形扫描混入伪站（23 vs 15）——以「宿主入口线性解码指令恰起始于该字节且为 dword mov」过滤定谳（89 形 23＋C7 形 26）；肖像族域下界按清肖像体 0x6f38f650 划（首稿 0x6f39e000 漏 0x6f3924a9）。
- FUN_6f053510 语义三轮定谳：手推两次位级出错（1.9→2.0、300.25→301 与截断/最近舍入模型均矛盾）→停手推改全域表格化→ceil 模型 300+ 随机点零失配定谳（手抄公式须机械对拍条目再验）。
- emu 探针六轮自纠：零页 SEH、hook 栈参 ab 标量约定、site-hook 属性名、消息串 `%u` 转义、FUN_6f355080 栈配平（1 参非 2）、FUN_6f3b3370 七栈参、0x50065 臂 2 参/0x50066/67 臂 0 参、色桩解引用、期望 tuple/list 比较、ucomiss+laff/test 0x44 门语义（有序等值才跳）。
- 消费注记三曾以「Q7/Q8 零钉值」留白——本窗补钉后该句由增补节取代（原文不改）。
