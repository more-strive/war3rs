# 任务记录：CLICKCONFIRM-EV 点击确认总装体宿主起点与全形＋六 callee 业务名＋0x6f043ff0/0x6f055c90 业务名取证窗（battle 台账 R399）

- **日期/窗型**：2026-12-16；battle 线纯取证窗（调度续棒令＝R398 沿留①②）；模型 GLM-5.3-Flash；基点 HEAD=9b08e994（fetch 同点）。
- **目标**：消费 CTARGET-TAIL-EV R398 沿留移交（R399 起）①②——①点击确认总装体宿主起点与全形（六 callee 业务名）②0x6f043ff0 与 0x6f055c90 业务名。

## 证据 ID 与依赖（查库先行命中即引）

E-0210（命令对象布局／Cheat×19 带／CNetCommandCheatCritter TD 0x6fb8bfdc 码 0xa0021＝e0210-commands 表 1／FUN_6f1c3330）、E-0250（FUN_6f46f440 GetOrAdd／vt+0xb8）、E-0213（FUN_6f039860 勘正）、e0313（0x6f043ff0=RefMini）、e0333（FUN_6f33b410=列点击音）、e0279（FUN_6f33b330="ConstructingBuilding"+种族）、E-0106/E-0055/E-0021（0x6f055c90=CObserver 构造）、E-0264 增补四（FUN_6f76f910）、E-0318（+0x5c 位族）、E-0340（FUN_6f653220 morph 写入位族／FUN_6f668e40）、E-0240:117（FUN_6f66ea60(1)∧bit25）、WSIM-EV19（FUN_6f34f3a0）、WSIM-W25（FUN_6f1ccf30）、CTARGET-NAMES-EV R395/R396、CTARGET-TAIL-EV R398。

## 定谳

1. **宿主起点销案**：FUN_6f67a2e0＝CUnit vt slot101（vt 0x6fa4a704+0x194 唯一 .rdata 引用·零 E8 caller 纯虚槽面）·extent [0x6f67a2e0,0x6f67a71f) 1088B·**三 ret 0x14**（0x6f67a6e4/0x6f67a70c/0x6f67a71c）·标准序言（R398「起点异形沿留」销案）·39 站/33 目标·5 栈参+ecx=单位。
2. **全形**：序段（CGameUI 单例门→FUN_6f272c50 thunk→本机玩家替换→+0x44/+0x278 两选圈记录槽）→选圈记录段（建记录/显隐/名字串比较/GetOrAdd 三连）→尾段三支（主支＝句柄哨兵→FUN_6f677e90 复位→FUN_6f359940(0)→bit25/26 谓词→FUN_6f33b330 臂→bit19 42 连击→FUN_6f35df10→Pissed 支→vt+0x19c；副支＝FUN_6f677e90→FUN_6f33b410）。
3. **六 callee 业务名**：FUN_6f35df10=CNetCommandCheatCritter(0xa0021) 栈装配发送体（42 连击彩蛋·布局与 E-0210 命令对象布局逐字段吻合）；FUN_6f359940=CGameUI 选中单位借出委派薄包装；FUN_6f66e310/FUN_6f66ecd0=[CUnit+0x5c] bit25/bit26 谓词（前门 FUN_6f66ea60 三级精化门·e0240:117 同体）；FUN_6f33b410=列点击音（e0333 在档·thunk 字节复核）；FUN_6f33b330="ConstructingBuilding"+种族（e0279 在档·字节复核）。
4. **②两址**：0x6f043ff0＝RefMini 引用对迷你转储体（e0313 在档·字节复核）＝CGhostImage slot17 尾跳真身（+0x20 子对象转储槽）＝R398「共享释放尾跳」称谓翻正候选；0x6f055c90＝CObserver 构造原语（E-0106/E-0055/E-0021 在档·12B 字节复核符）＝ctor 双 call 两域。

## 验证（实际输出）

- `python -I evidence/parsers/probe_clickconfirm_ev.py --write`：**PASS=70 FAIL=0**；`--check`：PASS=70 FAIL=0，摘要双跑同哈希 `c8a1f045e9da2ec6772ee1349050bb9effb140c2059a76c8a6fa08587b93d831`。
- 首跑 19 红全自身钉值缺陷（pin 长度多带 1-2B×12／imm 地址偏移×4／hex 抄错×3）逐笔对照真字节修正；另口算 rel32 一次错（0x6f053ff0）被 python 精算纠正（真值 0x6f043ff0·R398 修正在）＝计算走脚本不口算再证。
- 纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令〕。

## 未决项（沿留移交 R400 起）

①总装体余 callee 业务名（0x6f272c50 尾续 0x6f272bc0/0x6f272380/0x6f35a860/0x6f359b30/0x6f3f8140·8250·8340/0x6f3dce30/0x6f5c6040/0x6f417b90/0x6f3fcbb0/0x6f668890/0x6f668e40/0x6f336c30·50/0x6f76d5f0·f4e0·f510·f520/0x6f02a260·f2f0/0x6f322cb0/0x6f1a7bf0）；②[CUnit+0x5c] bit19/25/26/27/16 位业务名定谳（归 E-0318/E-0340 域窗）；③42 击彩蛋服务端消费链（泵 case 0x21→FUN_6f2fc950）；④FUN_6f355080 空借出臂语义与 [CGameUI+0x3f4] slot68 派发对象；⑤R398 沿留③④⑤⑥⑦照录。

## 账目

docs/evidence/e0213.md（增补 CLICKCONFIRM-EV R399·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R399 节·同口径）＋docs/tracks/tr-battle.md（前沿行 R399 插入·同口径）＋evidence/parsers/probe_clickconfirm_ev.py＋evidence/summaries/clickconfirm-ev-20261216.txt（两新件）＋本记录（新件 LF）＝工作件留 .local/clickconfirm-ev/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
