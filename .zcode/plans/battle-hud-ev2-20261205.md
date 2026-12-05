# HUD-EV2 任务记录（2026-12-05/06）

- **窗口身份**：HUD-EV2 纯取证窗（对局线 TR-BATTLE；承接 E-0333 未决④⑤⑥＋⑦配方；零 `crates/` 行为码、零 REA job、零 `War3.exe` 启动/attach；零桥 capstone＋`uc_emu32`）。任务书＝`.zcode/plans/parallel-development-prompts-20261205c.md`「补位记录 › 补位一」〈HUD-EV2〉（逐字核对一致）。
- **开工基线**：开工 `HEAD`＝`e4eac14d`；落库基 `a9e3daa7`（期间 INPUT-EV2 `3c8a86f4`/`a9e3daa7`、UANIM-2 `81752543`/`47076e40`/`8d5d77ab`、HUD-W 台账 R106 等笔落库，与本窗文件面零交集）。目标二进制 sha256 `e04d1716…09d0c3a` 吻合；`uc_emu32 --selftest` 10/10；哨兵净。`war3rs-window-common-prompt` 本机不存在——公共纪律按 AGENTS.md／docs/COLLABORATION.md／evidence/README.md／EVIDENCE「登记格式」＋任务书点名本机记忆 14 份照办（已读）。开工/收班前 `git log` 与 AGENTS 令段已重读（无新令入库）。
- 工场：`.local/hud-ev2-20261205/`（探索脚本六件、disasm 转储、supplement.md、tracks_head 快照；不入库）。

## 目标与问句

Q-C（最先）tooltip 构建体与四把维护键名；Q-A 小地图基矩阵/合成段、u/v 产生方、绘制管线、视口多边形与裁剪、点击/相机移动体、派发者；Q-B 肖像装载链/'lga+'/三字段/相机回调/刷新门与条几何/图标 Update/选择→脏链/FUN_6f3ad030 五站；⑦运行期取值配方；E-0209 沿留②③④。

## 证据 ID 与增补位置

不占新 E-ID（预占 E-0336 未用——本窗全部落既有面收窄）。增补＝`docs/evidence/e0333.md` 文末「增补（HUD-EV2）」节（HUD-W 消费注记在途未提交，本窗节按 HEAD blob＋仅本窗增量落库，盘面追加在其后）＋EVIDENCE 行增补 token＋TRACKS 三处（TR-BATTLE 挂号＋⓪前沿句＋台账末节索引对局行 R107 段）＋台账 R107 节。**任务书点名的 R103 双节去重已由 INPUT-EV2（`3c8a86f4`）先行完成（保留节节头已改体例形），本窗照实不动。**

## 取证件（六探针→六摘要；--write 双跑同 sha256、--check 逐字节一致）

| 探针 | 摘要 | 断言 |
|---|---|---|
| `probe_e0333c_tooltip_static.py` | `e0333c-tooltip-static.txt` `bd47b89f…70140` | 148/148 |
| `probe_e0333c_tooltip_emu.py` | `e0333c-tooltip-emu.txt` `513ce136…beaa6` | 32/32 |
| `probe_e0333a_minimap_static.py` | `e0333a-minimap-static.txt` `67b1c85d…84d8` | 47/47 |
| `probe_e0333a_minimap_emu.py` | `e0333a-minimap-emu.txt` `006c5518…5b488` | 15/15 |
| `probe_e0333b_portrait_static.py` | `e0333b-portrait-static.txt` `57513383…970c` | 39/39 |
| `probe_e0333b_portrait_emu.py` | `e0333b-portrait-emu.txt` `8f74bcb8…d18fe8` | 14/14 |

合计 295/295。语料面按 testdata 基线四档（链序 E-0130；explode 走 probe_e22c_explode 配方自转录）。

## 四问结论（详见 e0333.md 增补节；此处只列分支）

- **Q-C 可落码（C1–C3）**：tooltip 四盖分派/三分支格式/维护逐档环（带起点与三停条件）/尾段七栈参（空串⇒NULL）；**四把键名 UPKEEP_NONE/UPKEEP_LOW/UPKEEP_HIGH/UPKEEP_HIGH%d（档−2 构造＋UPKEEP_HIGH+" %d" 回退）＋键值原文（GlobalStrings.fdf/InfoPanelStrings.fdf，War3Patch 生效档）**；观察者路玩家名惰建（PLAYER＋" %d"）；广播体另两宿主（回放观察槽切换体/3cc 转发）；行选择子写方上游（启动链 '.w3g' 检测）。沿留：E-0209 沿留③④。
- **Q-A 可落码（C4–C5）**：基矩阵构建（五项式 f＋基×1/f）黑盒 I/O；合成段乘序字节级定谳（K6 更正 M(+0x798)=S×M(+0x708)）；点击体/相机移动体。**阻塞/线索级**：u,v 产生方与派发者、`FUN_6f02370` 转录、Draw 调用序执行台、绘制管线语义。
- **Q-B 可落码（C6）**：装载链九步；'lga+'＝句柄系统类型标签域（池双表解析七例）；三字段域归属；相机通道 6/5 回调；`FUN_6f3ad030` 五站索引 5/6/3/2/1；选择→脏链（30 源→帧回调表消费→肖像总调度）；图标 Update 三站。**阻塞**：肖像条几何、变体查询体、+0x260 忙位写方。
- **⑦ 配方**：七组 BSS 运行期单元的 ReadProcessMemory 只读配方（执行须用户批准）。

## 过程要点（如实记档）

- 勘误候选两条入档：K6（E-0333 §Q2⑤ M(+0x798) 乘序读反）、K7（本档 §Q1③ 替身标签→真键名＋键值原文）。
- 合成段乘序靠操作数设定指令链（push/lea edx/ecx）逐站引证定谳——FUN_6f1a8140 的 C=A×B 语义此前已执行台对拍（E-0333 H10），乘序声明不新增对拍面而以字节引证承载。
- 本窗自纠（探针调试）：_sprintf 字节原生（UTF-8 直通不解码）；func hook argc 必须逐体核 ret N/4（FUN_6f34daa0 argc=2、FUN_6f0a3a10 argc=3、FUN_6f33def0/6f339390 argc=1）；FUN_6f3ac2c0 的 OBSERVER 格在本机容器 +0xf0（资源条无关）；INFO/WOOD 环带起点首档=0（prev=−1+1）与「与前一档同值即停」语义由执行台读数修正静态初读；`UPKEEP_HIGH%d` 缺键回退键序＝[K,K,UPKEEP_HIGH]（A/B 各查一次）。
- 台账/EVIDENCE/TRACKS 均从 HEAD blob 重建（工作树叠他窗在途件：HUD-W e0333 消费注记 +79 行在途、TRACKS 行工作树落后于 HEAD——只读不碰）。

## 实现范围

零行为码。产出＝e0333.md 增补节＋EVIDENCE 行 token＋TRACKS 三处＋台账 R107＋六探针（evidence/parsers/）＋六摘要（evidence/summaries/）＋本记录。

## 验证结果

- 六探针合计 295/295；六摘要 `--write` 双跑同 sha256、`--check` 逐字节一致。
- 定向套件 `cargo test -p war3 --test evidence_index_format`：见下（主目录他窗在途 lib 改动时按 INPUT-EV2 先例走隔离树实跑）。

主目录实跑（提交 `3466dde8` 前）：首跑「列内容_开发增补单段上限」红（token 段 52 字>50）→缩至 40 字后 5/5 绿；提交后 HEAD 复跑 5/5 绿：

  running 5 tests
  test 表结构_连续无空行且行数与索引头计数一致 ... ok
  test 列内容_标题56状态枚举日期规范 ... ok
  test 行序_id升序且唯一 ... ok
  test 列内容_开发增补单段上限 ... ok
  test 链接_格式与详情档在档 ... ok

  test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
  EXIT=0

- **全量未跑（多窗口令 2026-12-05）**：`./war3rs.ps1 test`／`build`、`cargo test --workspace` 均未跑——本窗零 `crates/` 触碰（`evidence_index_format` 只读 docs/，不受他窗在途 lib 改动影响，主目录直跑）。
- 提交 `3466dde8` 回读核对：files changed=17（4 blob＋6 探针＋6 摘要＋本记录）、+2512/−3；e0333.md 增补节/EVIDENCE token/TRACKS 三处/台账 R107 在 HEAD 逐项在位；SKIP-WORKTREE-SYNC 四条＝盘面保留他窗在途态（正常回执）。
