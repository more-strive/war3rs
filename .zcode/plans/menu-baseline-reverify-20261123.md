# 菜单线复验基线窗（菜单台账第 39 轮）——任务记录

日期：2026-11-23。性质：**只验证、量化、记账**——零 REA job、零行为代码改动、
不启动 War3.exe、不 attach 任何进程。

## 目标

基于当前 main 出一份完整基线：全量门（test+build）、REPRO 双跑、主菜单帧差距
读数、D1..D6 复核，交用户复看并裁决下一步。

## 开工核对

- HEAD：`fb8c2d824af00498a3a9db9f219c955e3a3f07b7`（2026-11-22 15:36:38 +0800）；
  `git ls-remote origin refs/heads/main` 同值（远端无更新）。
- 基准身份（`sha256sum testdata/WarcraftIIIFrozenThrone/`）：War3.exe
  `487622df…e5e0f2`、Game.dll `e04d1716…09d0c3a`——与 `docs/EVIDENCE.md`
  「基准身份」表逐位一致。
- 并发检查（tasklist cargo/rustc/link.exe/menu_preview/war3）：开工时零进程。
- `git status`：仅两个既有未跟踪件
  （`.zcode/plans/parallel-development-prompts-20261117.md`、
  `.zcode/plans/progress-assessment-20261117.md`）——归属不明，视为他窗在途不碰。

### 任务书前提与本仓实际状态不符（如实登记）

任务书以下前提在本仓**不存在**，本轮一律按实际状态执行：

| 任务书前提 | 本仓实际 |
|---|---|
| aspect 轴序修正 `a4b6b4b8`（11-23 落库） | `git cat-file -t` = Not a valid object；远端 main=本地=fb8c2d82 |
| 前基线 source-commit `b8146ec7`、REPRO 基线 `4c348ef5…` | 两哈希均非本仓对象；仓内全文 grep 零命中 |
| `.local/menu-gap-20261123/run-offscreen.ps1`、`mm.s2` | 不存在；实有 `.local/menu-gap-20261122/cur.s2`（800×600 RGBA） |
| 台账「文档账目窗记录」未解决项①至⑦、第 38 轮 | 台账止于「第 37 轮续」（L1100）；无第 38 轮、无该节 |
| `docs/TRACKS.md`「逐轮实况台账」节 | 全文 grep 零命中 |
| `docs/evidence/e0295.md`「增补注记五」「落码契约」 | 档止于「增补注记四」（L141）；两者零命中 |
| 台账项「全量 test 未取得绿、须在 main 重跑补记」 | 台账与 D6 材料包均零命中 |
| 参考图路径 `<参考图路径>` | 未填占位符；第 37 轮所用
  `.local/run-menu-preview-20261120/reference-user.png` 在盘（实为 JPEG） |

盘面 `dist/menu-preview/manifest.txt`（2026-11-21 22:41）：
sha256=`5b31fbb3…`、source-commit=`09fef8b9`。

## 证据 ID / 资源 / REA 依赖

- 消费证据（只读引用）：E-0295（渲染走查帧数据/相机支透视）、E-0297、E-0301、
  E-0274、E-0233、E-0234（本轮不取证、不落码）。
- 资源：`testdata/WarcraftIIIFrozenThrone/` 基准语料（哈希见上）。
- REA：**零 job**（本窗不取证）。

## 实现范围

零 `crates/` 触碰。产物仅：本任务记录、台账「第 39 轮」、D6 材料包基线行、
`.local/menu-baseline-20261123/`（日志/帧/分析脚本）。

## 验证结果

全部在 main `fb8c2d82` 上实测（A..D 全程 HEAD 未变、工作树无他窗改动）。
日志与退出码文件均在 `.local/menu-baseline-20261123/`（`*.log` + `*.exit`）。

### A. 全量门

| 步骤 | 命令 | 退出码 | 实际输出 | 时间 |
|---|---|---|---|---|
| test | `powershell -NoProfile -ExecutionPolicy Bypass -File war3rs.ps1 test` | 0 | 284 套件，2844 passed / 0 failed / 0 ignored | 21:13:35–21:18:49 |
| build | 同上 `-File war3rs.ps1 build` | 0 | Finished release 1m03s，0 error，`war3` lib 14 warning | 21:20:25–21:21:30 |

零 LNK1104、零锁等待、零重试；各步前 tasklist 无并发 cargo。

**补充门（本轮新开，非项目定义门禁）**：默认门禁 feature 仅 `render`；预览包
特性集 `render fontraster win32` 下 7 套件被 `cfg(feature)` 挡在默认门外（约
37 个门后测试函数，含 D6 材料包行 17/20 引用的 `menu_version_text_frame`、
`menu_cjk_font_takeover`）。`cargo test -p war3 --features "render fontraster
win32" --test font_emit_e0224 --test font_atlas_e0224 --test font_kern_e0234
--test font_shadow_e0234 --test font_markup_e0111 --test game_client_menu
--test window_pump_backend_e0104` → **EXIT=0，7 套件 78 passed / 0 failed**
（21:48:34–21:50:28；`feat.log`）。

### B. REPRO（`war3rs.ps1 package-milestone`）

| 跑 | 前置 | sha256 | 结果 |
|---|---|---|---|
| run1 | 旧清单备份后清起 | `4e98eee2a4b4d3a48515b2f6b672257f8eebd41e2de679423aa30588faeab0e5` | 首跑 EXIT=0（lib 重编 54.5s） |
| run2 | 紧连 | 同上 | `REPRO … result=match` EXIT=0——**cargo 零重编译（0.20s），空比对** |
| run3 | 删两处 `menu_preview.exe` 强制重链接 | `50e3c3d1d2a7…f83ec31` | mismatch EXIT=1 |
| run4 | 同上 | `faaa6080744c…efc4f4` | mismatch EXIT=1 |
| run5 | 紧连 | `faaa6080…` | `result=match` EXIT=0（0.52s 空比对） |

- 五跑 source-commit 均 `fb8c2d824af00498a3a9db9f219c955e3a3f07b7`。
- 旧盘面基线：`5b31fbb3…`/source `09fef8b9`（备份 `manifest.prev.txt`）。
- **逐字节比对**（`exe-diff.py` → `exe-relink-diff.txt`；样本
  `exe-relink-A.exe`=run3、`exe-relink-B.exe`=run4）：9,449,472 字节仅 24 字节异
  ——COFF TimeDateStamp（`0x6b043ed1`→`0x6b043f01`）2 字节、调试目录 3 条目
  时间戳各 2 字节、CodeView RSDS GUID 16 字节；`.text/.data/.pdata/.reloc`
  逐节 sha256 相同，`.rdata` 仅差上述 20 字节；清零时间戳+GUID 后内容哈希同为
  `049cd0e9e5e67e1829c854e7194e381dd9926da3df966dc31032276122053899`。
- **定性**：链接元数据级非确定性，代码/数据逐位同一；非回归、非他窗在途。
  在档「双跑」第二跑恒为空比对，此前各轮 REPRO match 未触达实链接。
- **终态**：`dist/menu-preview/menu_preview.exe`
  sha256 **`faaa6080744c321d3439c7274d28db9aa0c38db3bc311eda55ce60af95efc4f4`**，
  manifest 同值，source-commit `fb8c2d82`。

### C. 差距复测

- 取帧：`dist/menu-preview/menu_preview.exe --datadir <testdata/WarcraftIIIFrozenThrone>
  --dump-frame <p> --frames 5`（余皆缺省），5 跑 EXIT=0×5；
  `SUBMIT-AUDIT screen=2 quads=165 textures=9 runs=27 draws=1`；adapter=NVIDIA
  GeForce RTX 3060（Vulkan）。帧：`mm.s2`、`mm2..5.s2`（各 1,920,000 字节）。
- 参考图：`.local/run-menu-preview-20261120/reference-user.png`（第 37 轮同一张；
  文件实为 JPEG 1999×1125；`decode-ref.ps1` 经 System.Drawing 解码）。
- 归一化：区域按全帧相对坐标 `floor(low·size)..floor(high·size)` 映射到各图，
  原生像素统计、不重采样；luma=Rec.601；dump 通道序=RGBA。
- 口径校准（`calib-cur37-rgba.txt`）：上带/中带复现第 37 轮读数；第 37 轮
  「中带」实为中行首格；「按钮列 33/22」不可复现（47 候选纵向范围，参考最近
  26），本轮按钮列改按明示口径。
- 结果全文：`frames-summary.txt`。读数（旧帧 → 本轮 5 跑 min–max ‖ 参考）：

| 读数 | 第 37 轮旧帧 `cur.s2` | 本轮 5 跑 min–max | 参考 |
|---|---|---|---|
| 上带 y0–200 c0/c1/c2 luma | 16.0/14.5/17.5 | 15.3–16.0 / 13.9–14.5 / 17.4–17.5 | 135.3/173.4/140.9 |
| 中行首格 RGB | (77,69,65) | (75.5–76.7, 68.6–69.0, 65.1–65.3) | (153,153,176) |
| 按钮列 x529–785 全高 luma | 40.7 | 39.0–40.7 | 53.3 |
| bright（601>140，2× 抽样） | 15,820 | 15,569–15,850 | 238,508 |
| 全帧均 RGB | (50,43,41) | (48.9–50.1, 42.5–42.9, 40.7–40.8) | (102.5,106.8,126.8) |

- 帧面非确定：5 跑 5 哈希，两两像素差 3.6–6.2%（一跑与其余 14.7–15.0%）；
  旧帧与新帧差 3.7–15.0%，同分布 ⇒ 三项差距与第 37 轮持平。

### D. DoD 复核

- D1 绿；D2 红（像素一致面未收敛）；D3 绿（机械面）；D4 绿（测试面）／REPRO
  分项实质未验；D5 绿（回归面：EVIDENCE 表行 297=唯一 ID 297，
  evidence_index_format 5/5）；D6 材料包已按本轮基线更新。明细见台账第 39 轮。

## 未决项

① REPRO 实质不可复现（链接元数据 24 字节）+在档双跑配方空比对——修法涉全
工作区构建配置，本窗不擅动，归用户裁决。② 屏 7 CampaignMenu 两贴图链读缺失
回落（`EscMenuEditBoxBackground/Border.blp`，payload-ok=3/5）——成因未查。
③ 首帧 dump 非确定——像素面验收须先定确定性取帧口径。④ 默认门禁不覆盖预览
包特性集——是否纳入门禁归用户裁决。⑤ 任务书所称 aspect 轴序修正 `a4b6b4b8`
/第 38 轮/「文档账目窗记录」不在本仓——如确有其物须先落 main 再复验。

## 收班补记（2026-11-23 深夜）

- 提交：主笔 `261f7341`（本记录+台账第 39 轮+材料包三件）+ 勘正笔
  `39b61e06`。主笔把验收材料包的 CRLF 检出形整文件入库（该文件入库 blob
  自建档即 LF）→ 主笔内此文件 diff 呈 +117/−91 整重写；勘正笔以 LF 形
  重装同内容，对 `fb8c2d82` 净差回到 +32/−6，盘面同步为 blob 字节。
- 提交间隙他窗落 6 笔纯 docs（`b0273774`/`b7d372b8`/`ce131ccc`/`349a0b09`
  TR-* 瘦身、`aa1733f8` matrix、`aa577a2f` gaps 表），本窗文件零卷入；
  `attack_chain.rs`/`attack_exec.rs` 在途改动=r27 消费窗活笔（22:51），
  未消费未触碰。**代码面自 `fb8c2d82` 后零变化 ⇒ 预览包
  （source-commit fb8c2d82）即当前 main 代码之包。**
- 产物留存：`.local/menu-baseline-20261123/`（帧×6、参考解码件、四脚本、
  各步 log/exit/meta、exe-relink-A/B 样本、manifest.prev.txt、两个提交
  消息件、台账第 39 轮底稿）；`dist/menu-preview/` 终态见 B 节。
