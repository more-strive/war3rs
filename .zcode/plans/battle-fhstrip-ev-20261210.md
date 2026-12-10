# battle-fhstrip-ev-20261210（FHSTRIP-EV 对局线纯取证窗，battle R217）

## 目标与号位

E-0313 沿留清账（FHRES-W R216 移交面）三件纯取证：①FUN_6f87b100 驱动宿主静态定谳（表/虚候选——它是壳还是被谁驱动，caller 链与虚表槽位候选）；②条带体绘制 callee 静态面转录（FUN_6f87a9d0 回调分派 callee 链；产品消费边界归世界渲染窗，只登记不越权定谳）；③E-0240 36B↔44B 勘误归属核对与登记（不改字节）。台账=battle **R217**（开工实读 HEAD=`a13cd89b`，末节 R216 已落 `20d1a27d`，全库零 R217 认领，顺延认领零冲突）。

## 开工核验

- 目标哈希：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2` ✓／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` ✓（本机 testdata/WarcraftIIIFrozenThrone 副本实算）。
- 必读：AGENTS.md／docs/PROJECT.md／docs/EVIDENCE.md（登记格式两级制）／docs/TRACKS.md（TR-BATTLE 链头）／docs/CONVENTIONS.md（§1/§2/§4）／docs/COLLABORATION.md。零 worktree、零 War3.exe 启动/attach、零视觉判读/OCR、零 crates/ 触碰、零 menu_resolution_* 触碰。
- 查库命中即引（零重复取证）：E-0313 增补（FHRES-EV）§B/§D/§E＋行 15 认领块；增补（FHDRV-EV6）行 509/568/569（wf vt 表首 0x6f98dcd0＋COL 0x6fa86bd8／走查体 FUN_6f099210 自派发序槽 11→12→13／槽 12＝CGameUI 独占覆写恰 1）；EV3 A/FXENV-EV2（壳 FUN_6f766820＝环境总推进 FUN_6f770670 尾段 0x6f770705；管理器 [FUN_6f770f50()+0x34] 0x30B ctor FUN_6f879fa0）；E-0295/E-0254（基 A/B 恒等站与槽 21 wrapper）；摘要 e0313m §2.7（callee 全谱）；E-0011（OPENGL32 50 函数）；E-0240（CUnit vt+0x120、K 班 raw、主摘要行 147-148）＋R215 emu 摘要行 55/57（44B 逐位钉）。空洞投零桥 Capstone 探针（AUDIO-EV4/EV5 先例通道）。

## 证据 ID 与新增取证

- 本窗登记于 **E-0313 增补（FHSTRIP-EV）**（e0313.md §A–§E，插于消费注记十六之后、索引行迁移节之前）＋**E-0240 勘误登记节**（e0240.md 尾部纯追加）；零新 E-ID、零 REA job。
- 探针 `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`（sha256 `eb2668fb09ef282da9f51cdabe87b71fdfb4ab0f8b505c323a731396e9fff1be`）→摘要 `evidence/summaries/e0313n-fhstrip-ev-static.txt`（**PASS 71/71**，15,272 B，双跑同哈希 `8b13b2c8bfe58b57d7100426e30b670686114b819221de13121be6e6ae779a4d`）。零桥纯字节读（PeImage＋capstone，复用 probe_e0308_hero_static 基建）；零 REA job、零 emu 台、零运行期探针。

## 定谳范围

- **①驱动宿主（定谳）**：`FUN_6f87b100`＝闪电管理器条带绘制壳（归属域维持 R215：闪电域渲染提交侧）。驱动链全闭＝UI 控件走查体 `FUN_6f099210` 自派发 wf vt 槽 12（0x6f099449/44d `ff 50 30`，EV6 在档 re-pin）＝CGameUI 独占覆写**环境臂 FUN_6f3681c0**（绝对引用恰 1＝0x6f98dd00；体界 [0x6f3681c0,0x6f3683f0)；prologue 日夜模型守卫 FUN_6f185450→FUN_6f1331d0 三站 [esi+0x338/33c/354]；21 op 固定序列，op=0x14 恰一站 0x6f368368）→外层开关 FUN_6f363020（21 case＝15 直转发＋6 特形体）**case20→内层 K=0xf**→内层开关 FUN_6f76f060（17 case）**case15（0x6f76f143）**→薄包装 FUN_6f766810（call getter FUN_6f766760 惰建→E9 尾跳 0x6f766817）→FUN_6f87b100→FUN_6f87a9d0。
  - **勘正一**：R215「FUN_6f87b100 E8 caller＝0（表/虚候选）」＝E8-only 普查盲区——E9 尾跳站 0x6f766817 在档未见；全 .text E8+E9 双码复核 12 锚（每帧支 0x6f770705→FUN_6f766820→b640 对合在档；b230/b130/b1b0 复核确 0 站）。
  - **表/虚候选负面收束**：六锚（b100/a9d0/b640/b3b0/b200/b230）全镜像 dword 引用全 0＝条带通全族零 vtable 槽位/函数表项（方法验证锚：FUN_6f67dc40 恰 0x6fa4a824、FUN_6f3681c0 恰 0x6f98dd00）。
- **②条带体 callee 面（登记，世界渲染窗消费锚）**：有序直接 call 25 站（状态前段→恒等基装卸五站→绘制中段 FUN_6f1aa530×4＋0x6f771f7a→FUN_6f1ab2d0→状态恢复尾段）＋体内外转恰 1 站（0x6f87aa1d call esi 回调分派）；去重谱 **18 unique**。
  - **勘正二**：e0313m §2.7 谱 15 unique→18 unique——尾段三 callee 0x6f0e3520/0x6f0e3670/0x6f0e36c0（站 0x6f87b0c5/0ca/0cf）在档缺登。
  - 一跳分类：0x6f0e3xxx＝矩阵/状态带（部分续入 0x6f0e73c0/7340/7260/6530/3540/3550/3640 状态核）；FUN_6f1aa530（158B）/FUN_6f1ab2d0（150B）＝SSE 顶点数学叶体（callees=0）；0x6f771f7a＝IAT thunk→**MSVCR120!_libm_sse2_sqrt_precise**（条带体唯一导入触点）。绘制带 ≤3 跳递归 GL IAT 零命中＝**条带体直呼闭包内无 GL 提交面（负结论带界）**＝GL/顶点数组词汇归设备带（E-0254 FUN_6f0f0f30 面）＝世界渲染窗沿留。
- **③E-0240 36B↔44B 勘误（归属裁决）**：裁决＝**归 E-0240 归属窗收口（本窗执行登记）**。「36B 差报分发」＝转录层伪影——K 班 raw 无字节数声明；E-0240 自身 11 字段枚举＝44B；R215 emu L1 44B 逐位钉。登记落 e0240.md 勘误登记节（**纯追加，原文字节不动**）：量纲 36B→44B（11 dword）＋字段序勘误（机械序＝{常量×3, 域, 旧, 新, 0,0,0, −1,−1}；E-0240 转录域指针槽缺＋旧/新漂移＝伪码丢写 `mov [ebp-0x24],ecx` 与呈现序所致）＋e0313m §4.1「共 11 dword = 40 B」算术滑差同窗收口（摘要字节不动）＋「36B＝消费侧读取域」假设关闭（监听者实现体读取域仍沿留）。消费面 44B 口径维持。

## 探针读数与哈希（关键钉）

- E9 尾跳：0x6f766817 `e9e4481100`→0x6f87b100；薄包装 FUN_6f766810 `e84bffffff8bc8e9e4481100`（12B）。
- getter FUN_6f766760：FUN_6f770f50 门→alloc(0x30, tag 0x6f952094)→ctor FUN_6f879fa0→[esi+0x34]；E8 caller 9 站。
- 内层表 17 项 @0x6f76f148（case15→0x6f76f143→0x6f766810）；外层表 21 项 @0x6f3632d0（case20→0x6f36316f→K0xf）。
- 环境臂 op 序列 21 站全录（op0x14@0x6f368368；op0xf@0x6f36837c；op0x15@0x6f36839a）；走查体 re-pin 0x6f099446/449/44d/454。
- 条带体 callee 尾段三站字节钉 `e8568486ff`/`e8a18586ff`/`e8ec8586ff`；vt 槽位对拍 u32(0x6f98dcfc)=0x6f368480、u32(0x6f98dd00)=0x6f3681c0、u32(0x6f98dd04)=0x6f0a2270、vt-4 COL=0x6fa86bd8。

## 验证结果

- 探针自检 **71/71 全 PASS**（含双跑同哈希）；全量未跑（多窗口令）——本窗纯档面＋纯静态探针，零 crates 触碰故无 cargo 套件；evidence_index_format 未触发（EVIDENCE.md/TRACKS.md 不在本窗文件域，索引零触碰）。
- 登记纪律：勘误/收口＝追加原条目详情档（E-0240 勘误节引 FHSTRIP-EV）；E-0313/E-0240 索引行增补列 token 未同步＝归收班/归属窗（dev-damage-native-e0240 白名单先例）。

## 未决项（移交）

1. 外层尾域表外体 0x6f363289/0x6f36329b 可达性（静态表外＝死码候选或第二通道）。
2. 双层开关业务名：内层 17 case／外层 21 case case 目标（0x6f736980/0x6f736bd0/0x6f714040/0x6f737a50/0x6f7378d0/0x6f766aa0/0x6f7668d0/0x6f766c70 等）＋特形体族（FUN_6f368e30/0x6f367980/0x6f368a90/0x6f3597c0）＋内层 getter 0x6f771060 单例 [0x6fbee158] 业务名——不越证。
3. 环境臂 21 op 中 op0x14 外 20 op 业务面；FUN_6f186300/FUN_6f1331d0 细读。
4. 条带体状态核下游（0x6f0e7xxx/0x6f0e65xx）与 GL 提交面汇合点＝世界渲染窗沿留。
5. 差报监听者实现体（vt+0x20 接收方）读取域＝沿留（E-0240 未决①域；36B 假设已关）。
6. 走查实例身份细读（wf=[CGameUI+0x3bc] vs vt 0x6f98dcd0 实例=DAT_6fbe6350 双在档读法）＝帧宿主域既有裁决面，本窗不重裁，仅引用。

## 文件面

`docs/evidence/e0313.md`（认领块＋增补 FHSTRIP-EV 节，LF）／`docs/evidence/e0240.md`（勘误登记节，LF 纯追加）／`evidence/parsers/probe_e0313n_fhstrip_ev_static.py`／`evidence/summaries/e0313n-fhstrip-ev-static.txt`／`.zcode/plans/battle-parity-ledger.md`（R217 节，LF）／本记录。共享索引 EVIDENCE.md／TRACKS.md 零触碰。

## 补记（提交后，2026-12-10）

- **提交**：`0588e3bf`（`docs(ev): E-0313 增补 FHSTRIP-EV 对局线纯取证窗（对局台账 R217）…`），files changed=6 回读核对 ✓，工作树六文件与 HEAD 一致 ✓。
- **基漂移如实记**：认领行原记「实读 HEAD=`a13cd89b`」记法不严——`a13cd89b` 为会话起始系统快照 HEAD，本窗未当窗实跑 `git log`；实落提交父基＝`0c7b8b20`（窗内他窗先落六笔：937108e2 屏3 分辨率验收件／9325e06e 载图验收套件增补／d19d0622 TRACKS 拆两线／a481eac1 载图正式入口验收 lib 侧／69e42b4d E-0325 菜单 R166／0c7b8b20 SPLAT-W5b 世界渲染 w44#57）。台账末节 R216 认领判据（当时实读）不受影响；window_stage CAS 无冲突；共享档 diff 在两基下均恰只含本窗增量（提交前逐档核过）。台账 R217 开工行已同批勘正。
- **收班状态**：EVIDENCE.md／TRACKS.md 索引 token 未同步＝归收班/归属窗（本窗文件域不含）；`evidence_index_format` 未触发（索引零触碰）。
