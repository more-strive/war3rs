# 菜单页取证窗（w14）任务记录：A/B/C 级缺口面收口（menuflow 沿留 §5 展开）

开工：2026-11-18。窗=worktree `../war3rs-w14`（detached 7576593d）+ testdata Junction
+ 独立 CARGO_TARGET_DIR（`../war3rs-w14-target`）。
基准哈希复核：War3.exe `487622df…e5e0f2` / Game.dll `e04d1716…09d0c3a`（开工实测一致）。
本窗=取证窗（登记 E-ID 后退场，不写行为代码、不触 `src/`）。

## 目标

按 menuflow 交付窗沿留 §5 展开的 A/B/C 级清单，一次铺满菜单子系统缺口面：
A1 SP case0x1a 触发源 / A2 MM case3 LAN 链终态 / A3 装载路触发源 / B1 Options
控件初值装载序 / B2 弹窗窗型残项 / B3 弹窗回投搬运一跳 / B4 E-0167 残项 /
C1 Credits / C2 RealmSelect / C3 CTitle 绘制面 / C4 BN 静态状态机 / C5 档案族 /
D1 LMLoad / D2 BNChatroom / D3 QuickReplay / D4 TeamSetup·PlayerSlot / E 级视余量。

## 证据 ID

- **E-0270** 菜单导航入场编排与定时器回投链（A1+机制面+槽30 族）
- **E-0271** LAN/装载会话生成与网络事件投递链（A2+A3）
- **E-0272** 弹窗回投与选项残项收口（B1+B2 残+B3+B4）
- **E-0273** 主菜单 C 类屏与 Realm/Credits/BN/档案静态链（C1-C5+D1/D2/D4+E）
- 销案/勘误回写：E-0102/E-0114/E-0118/E-0121/E-0122/E-0167/E-0238/E-0246（增补 token）。

## REA 依赖

共享热桥 `D:/tools/rea-snapshots/rea-job.mjs`（driver pid 24588，Ghidra 桥热）；
binary_session 复核=Game.dll（e04d1716…）后直投，目标未切、未冷启动、未终止进程。
9 批 job（e270a..e270i）=`evidence/jobs/job-e270*.json`；raw 9 份入
`evidence/raw/out-20261118*-e270*.json`（哈希在详情档）；探针
`evidence/parsers/probe_e270_menu_nav.py` 83/83 双跑同哈希 →
`evidence/summaries/e270-menu-nav.txt`（`ddf8c83b…d5168b`）。

## 实现范围

纯取证：9 job+9 raw+探针+摘要+四详情档+EVIDENCE.md 四新行（计数 265→269）+八行
增补 token+TRACKS TR-GLUE 挂号/TR-PREFS 交界注记+matrix 九处改判（含
**LMLoad C→A 解锁**与 §2c.3 A 级解锁段）。零 `src/`、零 `crates/` 触碰。

## 未决项（详见各档尾）

E-0270：① tag 0x1a 布防时序运行期细节 ②FUN_6f186520 监视本体/回投执行侧
③FUN_6f057d50 一次性/周期。E-0271：①逐网络消息→事件号/kind 映射（P3）
②MM case0x16 直接 fire 站 ③会话挂接三体 ④FUN_6f2ed9d0/6f154da0。E-0272：
①控件初值逐字段写序（E-0120 e116b raw 在库）②callback vt+0xc 搬运体实现
③EscMenuBackdrop 宿主字段 ④Confirm +0x194 初值写站 ⑤DialogButton 键↔kind。
E-0273：①MM+0x5d8 写方 ②BN Main +0x168 写方 ③TeamSetup/PlayerSlot handler
体语义 ④列表滚动/选择 case12、EditBox 运行期 ⑤D3 QuickReplay（E-0008 运行期原样）。

## 验证结果

- 探针：`python -X utf8 -I evidence/parsers/probe_e270_menu_nav.py` → **83/83 PASS**
  双跑同哈希（`ddf8c83b…d5168b`）。
- 登记回归：`evidence_index_format` 等见收尾记录（§收尾）。
