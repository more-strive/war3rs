# 菜单第 56 轮：菜单像素面纯取证窗（T3）——第 54 轮读数未决的解释＋E-0302 采样核键范围构造——任务记录

日期：2026-11-26/27。窗口：T3（菜单像素面·取证）。零 `crates/` 触碰、零 War3.exe 启动/attach、零 REA job、零预览包重打、零视觉判读；像素面只做文件数据域 FK 与确定性投影。

## 目标

- **Q1** 可见度记录带的构建体与种群（E-0303 未决①）——静态定位写入站、给出种群规则；对契约 7 给「维持／反转／仍待运行期」的明确结论。
- **Q2** 采样核的键范围构造（E-0302 未决④）——序列区间内而轨上无键取什么；t==end 端点键归属；早于首键／晚于末键取什么；须对上第 55 轮 `tests/anima_seqclock_e0302.rs::corpus_unresolved4_*` 三条语料约束。
- **Q3**（余量）加色 5 件 q1 带缺席机制；趟记录 +0x20/+0x24 两体 FUN_6f13c1b0／FUN_6f13c270。与全帧偏暗有无关联只按证据说。

红线：不把读数当规则；bright 背离与全帧偏暗的归因必须有写方体级证据或直读实值；原版同相位对拍归他机／用户手动。

## 开工核对

- 公共纪律：读项目记忆 `war3rs-window-common-prompt` 并照做；二级索引 INDEX-menu.md 已读。
- `git fetch`：经全局代理两次 `TLS connect error … unexpected eof`；收尾前按记忆 `war3rs-git-proxy-tls-direct-push` 用 `git -c http.proxy= -c https.proxy= fetch` 直连取到 origin/main=`586723d9`（他窗对局 R36，00:07 落；其后 HEAD 同步到该提交——共享主目录）。任务书引用的 `89722cbd`／`4f776526`／`5895ed3f` 均在 main 可见。**经直连 fetch**。
- 基准身份：`testdata/WarcraftIIIFrozenThrone/` War3.exe `487622df…e5e0f2`、Game.dll `e04d1716…d0c3a`——与 `docs/EVIDENCE.md` 逐位符（提取器逐跑再断言）。
- REA 桥：`node D:/tools/rea-snapshots/rea-job.mjs --status` → 驱动未运行、Ghidra 桥冷、队列计数 6（含探针文件）。按纪律不预热、不开冷桥；全程零桥 capstone 通道，零 job。
- 工具：Python 3.12.10＋capstone 5.0.7（`python -I`）；Rust 工具链 `D:\c-migrated\{cargo,rustup}`（定向套件用）。
- 他窗在途（零触碰）：`docs/evidence/e0250.md`、`docs/evidence/e0300.md`、`.zcode/plans/battle-motion-ev2-20261126.md`、`.zcode/plans/worldrender-w44e-matrix-ev-20261126.md`、`evidence/parsers/e0300-w44e-*.py`、`evidence/parsers/probe_e0250g_agile.py`、`.zcode/plans/parallel-development-prompts-20261126b.md`。

## 证据 ID / 资源 / REA 依赖

- 消费证据（只读引用）：E-0303（事实①②⑤⑥⑪⑫⑬⑮、落码契约 4/7/8、可直接落码清单、未决项、第 53 轮消费注记）；E-0302（事实①–⑤、落码契约、未决④、第 55 轮消费注记「不落」一节）；E-0276（事实①②③④）；E-0282（E/G/I/N 节）；E-0235（㉕㉖㉗、消费注记）；E-0234（k/m/u 六档表与 alpha ref）。
- 在库 raw（零重投）：e0276j/k/l/m/n/o/q/t、e0282h/i、e0299c、e0302b/d/f、e0303a、e235al/an——伪码与在库 asm 交叉核对。
- 资源：`testdata/WarcraftIIIFrozenThrone/` 基准语料（覆盖序 War3Patch→War3xLocal→War3x→war3，首中即用）；8 模型生效档哈希在 `evidence/summaries/e0302-keyrange-corpus.txt` A 节。
- REA：**零 job**。

## 查库

- `docs/evidence/` 全文＋`evidence/summaries/` 按函数名检索：FUN_6f77c440（e0235/e0282/e0303）、FUN_6f77a940（e0235/e0276/e0282/e0303）、FUN_6f789eb0（e0265/e0276/e0282/e0299/e0302）、FUN_6f77a720（e0276/e0282）等均有体或摘要级引用；**真空洞**＝记录带构建体（c440 所读带的写方）、帧范围构造体、采样器无键支路（aad0／ae30／d460 的 n=0 返回）、提交分拣门读法、四元数施加原语——零桥直取。
- `crates/` 源码只读核对：`render/geoset_anim.rs`（半开区间、n=0 取 GEOA 静态 alpha、头注引证 c440）、`render/anima.rs`（`sample_track` 整轨首键保持、`quat_to_mat3` 取 `q[0]` 为 w、`track_time`=t mod dur）、`render/model3d.rs`（`animate` 用 `build_palette_band` 无 PIVT 补偿、`perspective_e0295`）、`menuflow/window.rs`（角层 ortho(0,1,0,1,0,500)）、`model.rs`（`parse_materials` 跳段 KMTA／KMTF；`MaterialLayer` 注记「键轨体消费面=沿留」）、`tests/anima_seqclock_e0302.rs`（三约束的实现与断言下界）。

## 三问结果

### Q1（E-0303 事实⑯–⑱；契约 7＝**维持**）

- KMTA＝层 alpha 键轨：二进制读体 FUN_6f828c60 把 KMTA 轨读进层+0x2c（与 KGAO 同读体 FUN_6f826dc0），静态 alpha→层+0x44；轨键数=层+0x30。
- 记录带＝CAnimData+0x88 的 CAnimMaterialLayer[]（类名串、0x20 步）：预计数 FUN_6f775c90→工厂 FUN_6f7855c0→编排 FUN_6f774a60→层遍历 FUN_6f776790（层序号跨材质累加）→追加体 FUN_6f785260（门 `[层+0x30]≠0`，rec+0x1c=层序号=帧字节偏移）。**种群＝每个带 KMTA 键轨的 LAYS 层一条，与 KGAO／GEOA 无关**。
- ⇒ FUN_6f77c440 是**层 alpha 动画→帧字节**的写方，不是 KGAO（KGAO 经 b710 写色基条目 +3）；E-0303 事实②「KGAO→帧字节／双重施加」与事实⑬残差勘正。
- 语料：背景两档＋角层四档 KMTA 层数=0；Logo 两档各 1。结论：**契约 7 维持**——无 KMTA 的层静态 init 永久有效。仍待运行期的只剩支路适用面（节点动画对象 +0x54 bit0x80 决定 cab0／cc30 支），但两支下该结论同成立，不影响契约 7。

### Q2（E-0302 事实⑥–⑩；未决④闭）

- 帧范围构造体 FUN_6f78a090：**闭区间 [start,end]**（全轨族共用，直呼站 11 处）。
- 三问直答：(1) 序列区间内而轨上无键——**节点轨不施加＝绑定姿态**（位移 0、恒等旋转、单位缩放）；标量轨（KGAO／KMTA）n=0→缺省 1.0（Reset 后首遍写定）。(2) t==end 的端点键——**区间内**。(3) 早于首键——节点轨 a=末键、沿回绕段外推（帧内分=(t−t(首))/回绕跨度）；标量轨取末键值；晚于末键——节点轨沿回绕段向首键插值，标量轨末键保持。
- 附带定谳：四元数分量序＝(x,y,z,w) 实部在末（施加原语 FUN_6f1aac70＋引擎恒等常量＋语料）；全局序列钟＝独立累加钟（FUN_6f77b8a0）；选择入口零直呼在零桥 E8/E9 通道复核成立。
- 三条语料约束逐条回答见 `e0302.md` 第 56 轮增补节「语料对合」：(a) 角层无键轨引擎＝绑定姿态，登记的 0.22／1.67 是产品把齿轮 KGRT 首键 (0,0,0,1) 读成绕 z 180° 的量；(b) 端点键闭区间计入（齿轮／导轨双键轨插值；TopRight 六键在非菜单序列尾）；(c) `_exp` Stand 键范围读法不改有/无键，但首键前／尾段回绕读法仍有差（首帧 279.57）。

### Q3（E-0303 事实⑲⑳）

- 加色 5 件「q1 带缺席」＝提交分拣使然（门 FUN_6f1387e0：首可见趟 fmt<2→逐趟带，否则→距离带）；事实⑥两臂勘正。
- 趟记录 +0x20＝Unshaded 位、+0x24∈{10,11,12}（模式码，非 UV 体）；+0x20 消费站 FUN_6f13aba0（材质色通道取向）；+0x24 消费站未逐。
- 与全帧偏暗：**无写方体级关联证据**。

## 对第 54／55 轮读数未决的回答（证据级）

- 第 55 轮「缺省读法位移 0.22／1.67 与现行画面不容」：0.22／1.67 是**齿轮镜像出屏**的量，不是面板位移；引擎规则下角层 Death 首帧＝绑定姿态（四个齿轮件在屏底角，现行首帧画面缺它们），尾帧 TopLeft 七件全部滑出正交域、TopRight 留右导轨＋Plane21——「0.67s 后左下格变亮」与引擎规则一致。
- 全帧约 1.4× 偏暗、bright 反向：**无归因证据**。新登记两处产品≠引擎的姿态面：(1) 四元数分量序——`_exp` 首帧 gs0／gs2／gs10／gs11 落位不同（gs0 产品假设下横跨全宽 x[−142,805] y[185,248]，引擎序下仅左缘；与第 51 节未决③「gs0 Albatross 不透明整块域」形态相容＝候选根因，未做像素归因）；(2) 键范围／回绕读法与全局钟（`--time-offset 50000` 稳态相位在全局轨上非引擎等价相位）。

## 文件面（本窗）

| 文件 | 内容 |
|---|---|
| `evidence/parsers/e0303_keyrange_extract.py` | v1 逐指令断言提取器（320 条） |
| `evidence/parsers/probe_e0302_keyrange_corpus.py` | v1 语料探针（8 模型 KMTA／KGAO／节点轨闭半开对拍、端点键全表、层模式码） |
| `evidence/parsers/probe_e0302_corner_death_pose.py` | v1 姿态 FK（BIND／ENG／PROD＋四元数序＋全局钟＋屏幕落位） |
| `evidence/summaries/e0303-keyrange.txt` | 320/320，sha256 `3de9e73187e28bb09ddd598aa9b48f29ac3c963bee405dccab145e7401c3a4f0` |
| `evidence/summaries/e0302-keyrange-corpus.txt` | 18/18，sha256 `e1bd8d9590fd1aacae5450be9edd4270a1492e9b1d9dde4aaa00aa692f5e8fff` |
| `evidence/summaries/e0302-corner-death-pose.txt` | 27/27，sha256 `4be94a87624f8ec2cddb4abed4cab9f873f470645add66cc72773a11620411a6` |
| `docs/evidence/e0303.md` | 增补节（认领块＋事实⑯–⑳＋契约 7 维持／新增 8、9＋未决项）；CRLF 纯追加 81 行 |
| `docs/evidence/e0302.md` | 增补节（认领块＋事实⑥–⑩＋语料对合＋落码契约定稿五条＋勘正候选＋未决）；LF 纯追加 84 行 |
| `docs/EVIDENCE.md` | E-0302／E-0303 两行增补 token |
| `docs/TRACKS.md` | TR-RENDER 范围行／可写刀／待取证／前沿行、台账末节索引菜单行、TR-HARNESS 前沿行 |
| `.zcode/plans/menu-parity-ledger.md` | 第 56 轮节（CRLF 纯追加 16 行） |
| 本任务记录 | — |

认领块说明：两档证据详情档的认领块与增补节同批落笔（取证阶段先于登记，未在开工时单独提交）——如实记。

## 验证结果（聚焦口径，全量未跑）

- `cargo test --workspace --test evidence_index_format`：**5 passed / 0 failed，EXIT=0**（0 行重编，0.17s；日志 `.local/menu-evidence56-20261126/evidence_index_format.log`）。
- `e0303_keyrange_extract.py` 断言门 320/320，`--summary` 双跑同 sha256 `3de9e731…1c3a4f0`。
- `probe_e0302_keyrange_corpus.py` 断言 18/18，双跑同 sha256 `e1bd8d95…e8fff`。
- `probe_e0302_corner_death_pose.py` 断言 27/27，双跑同 sha256 `4be94a87…411a6`。
- 零行为代码，全量 `./war3rs.ps1 test`／`build` 未跑（按任务书「零行为代码不跑全量」）。

## 未解决问题

1. 节点动画对象 `+0x54 bit0x80` 的置位条件（cab0／cc30 支、全局钟适用面）——对象图静态未逐；运行期单点=读菜单节点动画对象 +0x54。
2. 距离带（DAT_6fbc6bc0）的排序与逐件绘制归属；趟记录 +0x24 消费站。
3. 引擎 T·R·S 施加序与 PIVT 消费的体级证据（沿 E-0235 ㉕／E-0276 残项①）——本窗 FK 读数按产品 `Skeleton::evaluate` 同构口径。
4. 全帧约 1.4× 偏暗与 bright 反向：无归因证据；四元数序＝候选根因。
5. 原版同相位、同宽高比机械对拍未执行（他机／用户手动）。

## 后续消费接口（写码窗）

- 只认 `e0302.md` 第 56 轮「落码契约」五条与「勘正候选」五条；`e0303.md` 第 56 轮契约 7（维持）／8（KMTA）／9（提交带）。
- 首刀建议＝四元数分量序 xyzw（`render/anima.rs::quat_to_mat3` 一处），落码后重取第 54 轮同口径读数再归因。
- 可复跑命令：`python -I evidence/parsers/e0303_keyrange_extract.py testdata/WarcraftIIIFrozenThrone/Game.dll --summary`；`python -I evidence/parsers/probe_e0302_keyrange_corpus.py testdata/WarcraftIIIFrozenThrone <out>`；`python -I evidence/parsers/probe_e0302_corner_death_pose.py testdata/WarcraftIIIFrozenThrone <out>`。

## 坑实录

见菜单台账第 56 轮节（六条）。

## 收尾补记（2026-11-27）

- 远端：`458abf60` 经直连推送落 origin/main（reflog「update by push」02:53:33）；收尾时经代理 `ls-remote` 复核 `refs/heads/main=458abf60…`（直连路由此刻被重置，属网络波动）。
- 账目订正：本记录「后续消费接口」与台账第 56 轮「契约记账」原把 `e0302.md`「勘正候选」计为六条，证据档实为**五条**（第 179–183 行：`quat_to_mat3` 序／`sample_track` 节点轨用法／`geoset_anim.rs` 闭区间与缺省／全局轨时间基／E-0276② 已求值旗）；补提交 `f05570a2` 订正（两文件各一行；TRACKS 与 EVIDENCE 行无此计数）。
- 盘面复核：`e0303.md`／`e0302.md` 盘面字节与 HEAD blob 逐字节相同（首笔提交输出的 `SKIP-WORKTREE-SYNC: docs/evidence/e0303.md` 系工具对已被本窗改过的盘面保守不覆盖，终态无偏差）；三份入库摘要 sha256 与上表一致。
- `.local/menu-evidence56-20261126/` 清理：删可再生中间产物（raw 文本抽取件 `dump/` 31 件、各轮跑出、与入库摘要相同的副本、增补草稿与 blob 构造件），留 scratch 脚本 15 件与提交说明／提交输出／`evidence_index_format.log`。
