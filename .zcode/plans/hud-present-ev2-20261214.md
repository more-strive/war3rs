# HUD-PRESENT-EV2 对局 HUD 呈现沿留续取证窗任务记录（2026-12-14，battle 台账 R343；LF）

## 窗口性质与号位

- 性质：TR-BATTLE 纯取证窗（零 `crates/`、零行为代码、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台〔纯静态：REA 共享热桥＋零桥 PE/capstone 探针＋MPQ 覆盖链 FDF 直读〕）。
- 号位：实取 **R343**（号位两度让号：任务书预取 R339，班初 HEAD `81a2ef04`→`d127570a` 兑现 CAM-EDGE-EV2B 预占号 R336；班中 R339 CAM-EDGE-EV2 `29428689`、R340 HUD-PRESENT-W `468ad80e`、R342 HUD-EMIT-W `7b976f2a`、R341 CAM-EDGE-W `7ef9a69f` 依次落库；按「先落库保号、后到让号」顺延实取 R343；落库前重读台账 HEAD blob 5,082 行真尾零撞号）。
- 撞车核验：`ListSessions("HUD-PRESENT")` 确认前身窗 HUD-PRESENT-EV 已收班落库 `23a76f5d`（R337）；班中 R342 HUD-EMIT-W 节明注向本窗让域（改走发射接线写码窗，零文件交叠互认）；只读复用 `.local/hud-present-ev/` 留盘 body 与在库 `ev59-a..d` 四 raw。

## 开工对账

- 目标二进制哈希（`certutil -hashfile` 实跑与探针双核吻合）：
  - `testdata/WarcraftIIIFrozenThrone/War3.exe`：`487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
  - `testdata/WarcraftIIIFrozenThrone/Game.dll`：`e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 共享 REA 桥：`node D:/tools/rea-snapshots/rea-job.mjs --status`＝驱动运行中 pid=41180、Ghidra 桥热、队列 0。job 前缀 **`ev60-`** 空闲（`ev58/ev59/ev59e/ev99` 已占用）。
- 共享档 HEAD blob 行尾现读（`git cat-file blob HEAD:<path>` 实测）：六共享档（`e0333.md`/`e0335.md`/`e0209.md`/`e0264.md`/`tr-battle.md`/`battle-parity-ledger.md`）HEAD blob 均为纯 LF（`cr=0`），落库全部自最新 HEAD blob 构造纯 LF BLOBFILE＋显式 `--base`，保全 R340/R341/R342 全部增量。
- 避雷清单（零触碰零卷入）：CAM-EDGE-EV2'/CAM-EDGE-W 全部改动、`docs/EVIDENCE.md`/`docs/TRACKS.md` 索引 token（归收班窗）、`logo.png`、盘面台账陈旧基中间态。

## 证据 ID 与资源/REA 依赖

- 既有证据复用（命中即引，零重证）：E-0130/E-0140/E-0165/E-0169/E-0177/E-0197/E-0209/E-0211/E-0223（含 R99 `e0223.md:923-924`）/E-0231/E-0234/E-0235/E-0250/E-0262/E-0264/E-0278/E-0300/E-0310/E-0333/E-0335；前窗 raw `ev59-a..d`。
- 本窗新增 REA jobs / raws（4 job 90 调用＝89 正结论＋1 归只拒）：
  - `evidence/jobs/ev60-a-minimap-leftover.json`（18 调用，`84c94ea7…4f8dfc`）→ `evidence/raw/out-20261214110522-ev60-a-minimap-leftover-ng4p.json`（246,560 B，`985b2606…66af834`；17 正＋1 处 `procedure_pseudo_code(0x6f3a3120)` `invalid_request` 既有归只拒）
  - `evidence/jobs/ev60-b-cmdbar-leftover.json`（29 调用，`c69aa59d…0907d`）→ `evidence/raw/out-20261214110652-ev60-b-cmdbar-leftover-r3gm.json`（339,764 B，`d6054649…bd9fef`；29/29 全正）
  - `evidence/jobs/ev60-c-upperbutton-leftover.json`（20 调用，`a681fc7b…57d7b98f`）→ `evidence/raw/out-20261214110652-ev60-c-upperbutton-leftover-uruc.json`（233,520 B，`81fa835d…d43405ef`；20/20 全正）
  - `evidence/jobs/ev60-d-statbar-leftover.json`（23 调用，`ef84f1ba…2f31cd`）→ `evidence/raw/out-20261214110653-ev60-d-statbar-leftover-72i3.json`（303,754 B，`24bb2a47…b6ad6c`；23/23 全正）
- 本窗新增探针与摘要（双跑同哈希）：
  - `evidence/parsers/probe_e0333n_hud_present_ev2.py`（27,433 B，sha256 `dba08705fb4ed0a2f9412114c9129215ad9cb6626dc520cdce9a49e43f396659`）
  - `evidence/summaries/e0333n-hud-present-ev2.txt`（11,034 B，sha256 `f4c8effbe4354e1d5271a22ce8a1757ca5f4a24e891fdd89e22926b4ed15f807`）
- MPQ 语料直读（覆盖链 `War3Patch.mpq → War3xLocal.mpq → War3x.mpq → war3.mpq`，复用 E-0025/E-0040 explode 表）：
  - `UI\FrameDef\UI\UpperButtonBar.fdf`（`War3Patch.mpq` 生效，2,916 B，sha256 `f185b4f4dc4d7eca1a732451c6fd85ced15fcfb32dd6bb700ad43adc765d3e1c`）
  - `UI\FrameDef\GlobalStrings.fdf`（`War3Patch.mpq` 生效，69,972 B，sha256 `8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7`）

## 目标与实现范围（纯取证零码，四面全闭）

1. **面 A＝小地图绘制管线沿留（`docs/evidence/e0333.md` 增补 HUD-EV12）**：①`0x6f387dfb` 定谳 `FUN_6f387dd0`（`CMinimap::~CMinimap` 析构体，勘正 HUD-EV11 A1）＋`.?AUPing@@` RTTI 两表释放；②复核 `ev59-a` 完整 raw 补闭 Update（第二 ping 表 256 槽＋`[+0x187]` 标脏）与视口指示尾段（`+0x750..+0x770` 投影）；③③⑥查库引闭 `FUN_6f1a85a0/6f1a9110`（E-0333 增补一）与 `FUN_6f0e3890`（E-0234/E-0300），勘正 HUD-EV11 A5/A6；④扩展名表 `.tga/.blp`＋GPU(`FUN_6f6fe6d0`)／CPU(`FUN_6f6fea00`) 两加载器与七槽资源名全表；⑤`+0x580` 1×1 纯白动态纹理与 `+0x5b4/+0x198` 0x1cB 节点；⑦按下/拖拽两臂 `M(+0x72c)` 六槽内联填 `(u,v)` 全闭。
2. **面 B＝命令卡按钮呈现链沿留（`docs/evidence/e0335.md` 增补二）**：①`vt+0x2dc` 终裁＝**技能冷却剩余时间**（`CAbility` 默认 `0.0f` / `CAbilitySpell` 覆写 `[+0xd0]->vt+0x18`）；②`CCommandButton` vt[0..11] 全 12 槽定名＋勘正 `vt[0]=0x6f332030` 为 `OnRect` 内缩 2% 覆写（非 Record 绑定入口）；③四辅助体全闭（三件查库引闭＋`FUN_6f3a7cb0` 93B 补闭）；④冷却遮罩驱动全链（`FUN_6f3b5810→FUN_6f3901d0→FUN_6f38fdd0`、`CommandButtonCooldown` 模型、`CSpriteFrame+CSimpleGlueFrame`）、三组附加子帧与图标装载链 `FUN_6f336dd0`（正常槽 `0x15`/禁用 `"%sDIS%s"` 槽 `0x16`/`DefaultButton` 兜底）；⑤`vt+0x64` 目标＝`CSimpleGlueFrame::Hide (FUN_6f0c1870)`。
3. **面 C＝UpperButtonBar 沿留（`docs/evidence/e0209.md` 增补二）**：①勘正主表 `[4]=0x6f0bce10`（非 `0x6f38a240`，前窗两表抄串）＋`[9]=FUN_6f398340`（四子按钮装配＋单人 `KEY_LOG/LOG` vs 多人 `KEY_CHAT/CHAT` 动态 SetText 写方）；②`CSimpleButton` 状态贴图切换全链（ctor 按下偏移 ±0.001f 与 FDF 逐位对合、`vt[28]=FUN_6f0bb860` 三态切换、`vt[20/21]` 按下释放、`vt[23/24]` Hover 进离高光）；③`FUN_6f356ac0` 七辅助体全闭；④MPQ `UpperButtonBar.fdf` 四态垂直切片 `TexCoord`（`UpperMenuButtonTexture`）与 `GlobalStrings.fdf` 五键直读闭合。
4. **面 D＝世界血条与 COccupUI 沿留（`docs/evidence/e0264.md` 增补七）**：①**世界血条真本体＝`CStatBar`（vt `0x6f98f52c`）每帧写站与三段着色公式终裁**（`FUN_6f383f60` ctor 8 callers 含 `CPreselectUI.cpp:0xdd` `FUN_6f374e60` 建 type=5 小血条；`slot13=FUN_6f3a49c0` 0.25s 轮询→`vt+0x78/vt+0x74` 读生命比 r 按 `0.3/0.6` 阈值三段算 ARGB 写 `FUN_6f0bfa30` 并调 `vt+0x6c SetMinMaxValue`）；②勘正 `CWorldFrameWar3` `[+0x3b4/+0x3b8]`＝`RallyIndicator`（0x18B）与 `[+0x594/+0x598]`＝`WaypointIndicator`（0x1cB），彻底排除出血条/选圈族；③四 COccupUI 辅助体＋④三池 caller＋⑤`FUN_6f0bc130` 第二参透传全闭。

## 验证结果

- REA：`ev60-a/b/c/d` 四 job 共 90 调用，**89 正结论＋1 归只拒**（`procedure_pseudo_code(0x6f3a3120)` `invalid_request`，与前窗 `ev59-a#19` 同址同行为）。
- 零桥＋MPQ 探针：`python -I evidence/parsers/probe_e0333n_hud_present_ev2.py --write`（两跑）与 `--check`：**129/129 PASS / 0 FAIL**，双跑同 sha256 `f4c8effbe4354e1d5271a22ce8a1757ca5f4a24e891fdd89e22926b4ed15f807`（11,034 B）。首跑 2 红全为探针自身钉值（`DAT_6fbb81d4` 位于 BSS 无文件映像、`FUN_6f3a7cb0` `cmp eax,-1` 实为 `8b d1 8b 42 24 83 f8 ff` edx 形），复核后自纠归绿。
- 纯取证窗零 `crates/` 触碰＝`cargo check`/`test` 门不适用；**全量未跑（多窗口令 2026-12-05）**。
- 行尾与共享档守卫：六共享档均自最新 HEAD blob 纯 LF 构造（`cr=0`），增量单调正增（e0333 1,018→1,073／e0335 326→387／e0209 555→625／e0264 428→490／台账 5,082→5,094／tr-battle 159→160），零他窗行回退或丢失。

## 未决项（沿留移交 R344 起）

- 低优非阻塞尾项（四面主体清单已全闭）：①面 A `+0x5b4/+0x198` 两枚 0x1cB 节点在 `CMinimap::Draw (0x6f3a3120)` 汇编内的具体批次角色；②面 B `FUN_6f398b30` 冷却进度归一化算式体级；③世界血条 3D→屏上锚定投影体 `FUN_6f358cf0`/`FUN_6f359220`（已在 render 线 R99 `e0223.md:939` 沿留⑤挂账，本窗不重复登记）。
- 消费窗接转入口（后续 HUD-PRESENT-W2 / 发射接线窗）：校正 R340 `cmdbar_bind.rs`/`upper_buttonbar.rs`/`statusbar.rs` 注释四笔勘正；消费冷却遮罩驱动链、`CSimpleButton` 状态贴图与 `UpperButtonBar.fdf` 四态 UV、`CStatBar` 三段着色公式及 `CMinimapDragEvent (0x10065)`。
