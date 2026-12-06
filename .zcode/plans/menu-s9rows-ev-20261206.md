# S9ROWS-EV 屏 9 列表行渲染与地图信息装载体取证明细（2026-12-06，菜单台账 R117；纯取证零桥窗：零 REA job、零 crates/ 行为码、零 War3.exe、零新 E-ID）

- **任务来源**：LMCREATE-W（第 115 轮，`7b4d7cf8`）用户令「先取证」——屏 9 对原版截图残差中的七条证据洞（LMCREATE-W 任务记录未决 1–7），一次铺满「列表行渲染＋地图信息装载」子系统面。
- **开工核**：HEAD `513dba97`；`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（13,187,048 B）核符；菜单台账末节重读＝R116（MENU-EV3）⇒ 本轮 **R117**；查库先行逐地址 grep `docs/evidence/` 全文完成（七洞均为「值在库、角色/体未拆」的真洞，见下）。
- **查库结论（先查库后取证；已确认不在库的面才算洞）**：
  - E-0169 事实⑦＋消费刀勘误：`CListBoxWar3` ctor `FUN_6f288a90`、`+0x200..+0x20c=0.013125f×4`（`0x3c570a3d`，非 0.0125f）、`+0x230=0.02f`（行距）——**值在档**；未决④「`FUN_6f29c320` 扩窗体／槽 74 行帧工厂 `FUN_6f28d830` 体」**体不在档** ⇒ Q1/Q2 真洞。
  - E-0317 未决①：`FUN_6f294f60`（`MinimapImage` 装载体）「未深拆」⇒ Q3 真洞；未决②：`FUN_6f76e060` 认证判定「内部状态沿留」⇒ Q5 真洞。
  - E-0316 未决2：`FUN_6f76dfc0` 显示名提取「显示串精细面沿留」⇒ Q4 真洞。
  - E-0331 未决 (b)：`FUN_6f2a23d0`（`MapDescValue` 多行截断体）「未逐句」⇒ Q6 真洞（调用站 `0x6f2b3b8b/bf5` 与屏 5/9 高度 `0.0625/0.10625` 值在档）。
  - E-0317 事实④：`+0x1f0` 只登记色 `0x990000ff`＋SetAllPoints＋初始隐显——**帧类/纹理/不透明位不在档** ⇒ Q7 真洞。

## 问题面（取证窗验收＝每问钉值进探针＋摘要；写码窗只消费有钉有向量面）

- **Q1（行锚公式；闭 E-0169 未决④）**：`FUN_6f28d830`（槽 74 行帧工厂）／`FUN_6f28df10`（槽 72）／`FUN_6f29c320`（扩窗体）三体逐句——`+0x200/+0x204/+0x208/+0x20c` 四浮点在哪些站、以什么实参位喂 `FUN_6f0bd7c0`／`FUN_6f0bd960`（SetWidth）／`FUN_6f0bd8a0`（SetPoint 形七参）／`FUN_6f0bd7e0`；行 y 锚＝容器顶＋何内缩＋行号×（行高＋`0.02f`）的全式；行宽＝容器宽−何内缩。
- **Q2（行顶内缩；首行 vs 后续）**：首行顶内缩与四向 13.125 是否同源（`0x3ca3d70a=0.02f` 在 ctor 已见——判别首行偏移取哪个域）；扩窗体循环里第一行与后续行的实参差。
- **Q3（`FUN_6f294f60` 装载体；闭 E-0317 未决①／E-0331 (e) 证据半边）**：体结构逐句——文件键优先序（`war3mapPreview.tga`／`war3mapMap.blp`／地形合成?）、Storm 开档族调用、失败回退链、`FUN_6f294f60(0,1,0)`＝Clear 语义；解码子体（TGA/BLP）只到调用边界（解码机械已有 E-0305 等在库，不重取）。
- **Q4（`FUN_6f76dfc0` 显示名提取；闭 E-0316 未决2 半边）**：体逐句——输入（`entry`/名字缓冲?）、返回语义、`.w3i` 读取还是名字变换（截断/去扩展名/版本后缀）；`FUN_6f76dba0`（战役版）只定界。
- **Q5（`FUN_6f76e060` auth kind；闭 E-0317 未决②）**：体逐句——返回 0/1/3/4 的判定树（保护/校验/Blizzard 图判据），字节级分支；`FUN_6f702cd0` 只到边界。
- **Q6（`FUN_6f2a23d0` 多行截断；闭 E-0331 未决 b）**：体逐句——`[+0x180]` 高度→行数算式、折行/省略/色码处理（与 E-0334 内环 `FUN_6f17fa90`/`FUN_6f0db5c0` 的复用关系）；蓝链着色＝描述串内 `|c` 色码还是独立机制（找串源）。
- **Q7（行选中高亮帧 `+0x1f0` 构造；补 E-0317 事实④）**：`CMapListBoxItem` ctor 定位（RTTI 链：`.?AVCMapListBoxItem@@`→TD→COL→vt；vt 写站＝ctor）→ `+0x1f0` 写站的创建调用、帧类（vt/RTTI）、纹理绑定（SetTexture 名或纯色帧）、不透明位/AlphaMode 相关旗。

## 探针与验证

- `evidence/parsers/probe_s9rows_ev_static.py`（零桥 PE+Capstone；台架复用 `probe_e0324_doodad_audio_static` 助手）→ 摘要 `evidence/summaries/s9rows-ev-static.txt`；`--write` 双跑同哈希＋`--check` 逐字节一致。
- 必要时 `probe_s9rows_ev_emu.py`（uc_emu32）对 Q1 行锚算术与 Q5 判定树做真字节向量。
- 收班交叉核：`python -I .local/orchestrator/pin_crosscheck.py <提交>`（每问钉值须双命中；HUD-EV3 Q7/Q8 散文无钉实案为戒）。
- 落库＝e0169/e0316/e0317/e0331 四档「增补（S9ROWS-EV）」节＋EVIDENCE 四行增补 token＋TRACKS 三处＋菜单台账 R117 节＋本记录收班。全量未跑（多窗口令 2026-12-05）。

## 未决项与沿留

- **kind 值填充内环**：auth kind（`record+0x38b8`）在 WorldLoad 解析域内的填充体未逐句（`FUN_6f76e060` 中段三域来源；`0x10` 分配 WorldLoad.cpp 名串的 `FUN_6f6c02e0` 打开链）。
- **`FUN_6f76df00`**（记录显示名填充体，`record+0x38b8` 调用站 0x6f76e227）边界在档、体未拆。
- **`FUN_6f6f0e90`**（显示名缓存记录 `+0x18` 的 0x7c 名结构装载内环，0x6f6f Storm wrapper 域）未逐句（e0212/e0229 同域在库可承）。
- **战役装载体 `0x6f76dbb0`**（`FUN_6f76ecd0` 首查＋`FUN_6f1bb290` ctx＋`FUN_6f76dd60`）未逐句；`FUN_6f76dba0`＝别名已定谳。
- **观察者 type 3/4/5 语义名**（`FUN_6f29a8f0`/`FUN_6f29a950`/`FUN_6f0bf290`，注册站 0x6f28e15a/e16d/e180）沿留（E-0316 勘误族 type 6/8 同型）。
- **E-0317④ 勘误候选**：行项类名 CMapListBoxItem → RTTI 真名 **CListBoxItemWar3**（归归属窗核）。
- 链接着色＝地图描述串内 `|c` 色码（数据面，不取证为引擎行为）；产品消费归写码窗。

## 收班

- **主提交 `68fa0bbf`**（2026-12-06 20:29；files changed=10 逐项核对，+538/−8）：探针＋摘要＋四详情档「增补（S9ROWS-EV）」节＋EVIDENCE 四行增补 token＋TRACKS 四处（总览 TR-GLUE 行/台账末节索引菜单行 116→117/TR-GLUE 待取证⑦闭/TR-GLUE 前沿⑩）＋菜单台账 R117 节＋本记录。共享文档全走 HEAD blob（blob 基 `7eb3ede3`＝提交时 HEAD；期间他窗 FXENV-EV3 落库一次，blob 重建锚断言全 1 后提交）。
- **查库修正如实记**：LMCREATE-W 洞单③（MinimapImage 装载体）在 E-0321 已闭——本窗查库命中后转引用，不重复取证；洞单其余六问确认真洞后本窗闭。
- **文档门**：`evidence_index_format` 隔离树（`git archive` 基＋本窗 blob 置入＋testdata Junction）5/5——首跑 1 红＝E-0331 增补 token 段 52 字超 50，缩短后绿（隔离树与共享 target 遭他窗构建锁排队，读数以后台完成日志为准）。
- **钉值交叉核**：`pin_crosscheck.py 68fa0bbf`＝点名地址 145 个、双零命中 4 个（`0x6f28e000` 段首站／`0x6f28e250` 行 SetPoint 调用站／`0x6f6fc6d0`/`0x6f76baa0` 记录域拷构造 callee）→按纪律补钉：探针加 4 检查（125→**129/129 PASS**），摘要换版 sha256 `2d6e89df97cd1f4f7d4549d4cd7b46189352b773b9355eba79cdd2003e3b8499`（5054B，--write 双跑同哈希＋--check 一致），四详情档/台账/TRACKS 的 sha 引用随本补丁笔同批更新（`patch_docs.py` 对 HEAD 已入库文本原地替换，锚断言全 1）。
- **账目补丁提交**（见提交消息回填）：探针＋摘要＋四详情档＋TRACKS＋台账（PATH=BLOBFILE）＋本记录。
- 全量未跑（多窗口令 2026-12-05）；原版一致性口径不适用（纯取证）。
