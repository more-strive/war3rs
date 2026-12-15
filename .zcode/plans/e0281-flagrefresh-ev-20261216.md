# 任务记录：E0281-FLAGREFRESH-EV（audio 台账轮 56·AUDIO-TAIL-EV 续棒接续刀自改名先例）

## 目标

消费 audio 台账轮 55 沿留②＝旗刷新域消费按需件三件（e0281 域）：
1. **FUN_6f7596b0 虚分派槽宿主 vtable/COL 类名归属**（槽 VA 0x6fa59cec）；
2. **FUN_6f7597c3 尾段**（bit24 置位支跳转目标体级）；
3. **FUN_6f759200 全体级**（轮 55 复位站 0x6f759218 宿主）。

## 开工对账

- 开工 fetch HEAD=a74f163a（本窗轮 55 已落库）＝零漂移＝台账末节现读轮 55＝取号**轮 56** 零撞号。
- ListSessions 核＝audio 台账无在做窗（PREFS-FILL-EV menu／BATTLE-TAIL2-EV battle／RENDER-TAIL2-EV render 异台账）零撞车。
- 工作树共享档 M 形＝BLOBFILE 陈旧基＝动档以 HEAD blob 真身重建（显式 --base a74f163a）。

## 证据 ID 与资源依赖

- e0229 L481：vt+0x64=FUN_6f74eaa0＝槽对合 join。
- e0281 事实C：FUN_6f753820=CDoodads vt+0xbc＝槽对合 join。
- e0249 事实E：[EDI+0xf8]=CDestructableDB＝轮 55 定谳C mgr 字段 join。
- e0229 勘误三：doo 记录 +0x84 旗标域＝bit24 域同构互证；e0298 FUN_6f74d290 `[rec+0x148]=0`＝寿命计时 init join；e0229 C-2：rec+0x14c 生命域。
- 二进制：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 基准门过）。
- 零 REA job（零桥 capstone＋PE 直读全程）；零新 raw；零新 E-ID。

## 定谳（实现范围·三件）

- **A（槽宿主归属）**：FUN_6f7596b0＝**CDoodads::vftable 基 0x6fa59c7c vt+0x70（idx 28）**——[-1]→COL 0x6facbc4c（sig=0·td 字段=绝对 VA 形 0x6fbb4460）→TD 名 `.?AVCDoodads@@`（TD+8 读法）；槽对合双证＝vt+0x64=FUN_6f74eaa0／vt+0xbc=FUN_6f753820 两处精确命中＝**mgr=CDoodads 单例闭合**（轮 55 [mgr+0xf8]=CDestructableDB join 兑现）；vftable 写方两站＝`mov dword [esi],0x6fa59c7c`（站 VA 0x6f74a893/0x6f74bedc＝ctor 域·imm32 恰 2）；vtable 区三段式＝CDoodads [0x6fa59c7c,0x6fa59e18)→CClippable（基 0x6fa59e1c）→CBlightPuffs（基 0x6fa59e48）。
- **B（尾段）**：FUN_6f7596b0 体界 [0x6f7596b0,0x6f7597db)（ret 4）；尾段＝vt+0x38 虚调（槽值 0x6f74e860·虚调(rec,0)）＋call FUN_6f74dfb0（轮 55 整覆写站 0x6f74e073 宿主＝旗重写助写体 join·零指针引用纯直调）。
- **C（FUN_6f759200 全体级·类属精化）**：＝**CBlightPuffs::vftable（基 0x6fa59e48·TD '.?AVCBlightPuffs@@'）vt+0x28（idx 10）**＝装饰物（荒地菌烟）动画状态推进体；体界 [0x6f759200,0x6f75929a)（50 条·ret 4）；rec+0x150 状态三分派＝state0 'birth' 失败→'stand'→状态 1／state1 [rec+0x148]>[rec+0x14c]→'death'→状态 2·否则 'stand'／state2 终态清 bit24 死态旗（站 0x6f759218）；动画名串字节钉 birth/death/stand；caller＝虚分派（E8/E9 零＋槽 0x6fa59e70 恰 1）。⇒ **轮 55 复位站 0x6f759218 宿主类属精化＝CBlightPuffs 动画终态支（登记不翻原文）**。

## 未决项

- 本刀闭账轮 55 沿留②三件＝旗刷新域消费面清，无新未决。
- 接转（按需/原样）：CDoodads ctor 双站宿主体级＝mgr 单例域按需；FUN_6f6f1f50/FUN_6f6f21e0 体级＋[rec+0x58] 动画控制器域＋FUN_6f74dfb0 全体级＝动画/旗域消费按需；CBlightPuffs 类域余面＝该类域窗；e0281 余残面（R1/R3/R4）＝原样。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0281_flagrefresh_ev.py`：**44/44**（--write 双跑＋--check 复跑同哈希 sha256 `6f056a6f431866e470a8dc52c86e3818cbc2d0555d0f1f054f13ed1b4a316b1d`；摘要 `evidence/summaries/e0281-flagrefresh-ev.txt` 26 行·LF=26/CR=0）。
- 自检红两笔全自身钉值缺陷（vt+0x38 槽值预写错值＋体界漏算 ret imm16 三字节）逐笔真字节修正＝「自检红先核自己钉值」先例续证（轮 55 双加 ra 缺陷教训守恒＝一律 img.r()/d[off()] 单次偏移）。
- 全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 REA job、零 crates 触碰。

## 收尾

- 提交（window_stage commit·显式 --base a74f163a）：docs/evidence/e0281.md＋.zcode/plans/audio-asset-ledger.md＋docs/tracks/tr-audio.md（三件 PATH=BLOBFILE）＋evidence/parsers/probe_e0281_flagrefresh_ev.py＋evidence/summaries/e0281-flagrefresh-ev.txt＋本任务记录。
- 工作件留 .local/e0281-flagrefresh-ev/ 不入仓；他窗在途件零触碰零代修零卷入。
- 沿留移交（轮 57 起）：①轮 55 沿留②已闭账＝旗刷新域消费面清②CDoodads ctor 双站宿主体级＝mgr 单例域按需③FUN_6f6f1f50/6f6f21e0 体级＋[rec+0x58] 动画控制器域＋FUN_6f74dfb0 全体级＝动画/旗域按需④CBlightPuffs 类域余面＝该类域窗⑤e0281 余残面（R1/R3/R4）＝原样接转。
