# SPELLSLOT-EV 任务记录（2026-12-17，U-S20 表 2 十一件效果槽函数体级转录·纯取证窗）

## 目标

消费 speceff4 沿留「表 2 的 11 件（raw 伪码在库，只需零桥 capstone 钉字节＋转录入档＋探针双跑）」：把 `ChainLightning/HealingWave/Renew/Repair/Restoration/ItemGiveGold/ForkedLightning/Exhume/ManaBurn` 的 11 个效果槽函数体级转录登记进 E-0310，为 `spell/effect` 写码窗补证据。零 REA job、零 crates 改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账

- 前窗 DOTA-SPECEFF-W（sess_6f47eff5）以对账核转收班（任务面已被接棒窗 DOTA-SPECEFF2-W 落库 `3e286575`＝R434）；本窗＝同会话续开下一入口（speceff4 沿留第 2 项）。
- `git fetch`（TLS 瞬态一次，重试通）后 HEAD 前移两笔＝`080b56ac`（RENDER-MTX10-EV／BATTLE-UIREAL-EV 两对账核转收班，均与本窗面零交集）。`ListSessions`（speceff）三窗全 idle＝无同面在途。
- 台账真身（HEAD blob）末节现读＝**R439**（首用正则漏全角括号形误报 R173，已修正宽正则重数）＝取号 **R440**。
- 基准身份：`Game.dll` `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针 S0 断言）。
- REA 桥自核：驱动未运行、Ghidra 桥冷、队列 41＝零桥 capstone 通道，不预热、不动共享 spool。

## 证据 ID 与资源/REA 依赖

| E-ID／资源 | 本窗关系 |
| --- | --- |
| E-0310 | 增补三 Q3（代表簇槽钉）、增补三 BSS 钉（`0x6fb59478` FLT_MAX／`0x6fbb81d4` 0.0f／`0x6f053b90` CReal 构造）、消费注记三（`0x6f685690` 构造器序）＝在库 join 零重证；本窗新增**增补五** |
| speceff4 表 2 | 十一件清单＋七份 raw 出处＝任务面出处；表 2 槽语义标注被本窗勘正候选①覆盖 |
| E-0313 EV9/EV10 | `0x6f4b8930` 期望值／`[+0x1c]` 类型 ID／`0x6f4c6e10@0x6f4c6e72` 同构窗（本窗全转录该体） |
| E-0169 定谳③ | `0x6f3f7410/0x6f3f7470/0x6f3f6920/0x6f654740/0x6f3ede60/0x6f46e090/0x6f3cdc00/0x6f511f10` 取值体/门/构造体级 |
| E-0240 班B/C | `0x6f685690` 构造器序／`0x6f661060` 十一参形（本窗 D3 十三参形对照基准）／`0x6f043700` 订阅原语 |
| E-0231／E-0340 | D2 池闭族 `0x6f04d150/0x6f04d1f0/0x6f04d0f0` 在档（Q9 join） |
| E-0257 | `0x6fbe4238` CGameState 单例（D4 join） |
| E-0211 增补W | `0x2b61676c` 'lgal' 会话 tag（D1/D2 门值） |

资源依赖：零。REA 依赖：零。

## 定谳（详见 `docs/evidence/e0310.md` 增补五与摘要 T1–T11）

- **D1** `0x6f3ebc50`（Renew 族 vt+0x420·662B）＝双速率持续回复通道；**新事件码族 `0xd01d0/0xd01d1/0xd01da` 在库首钉**（`0xd01c1` 复用已档）。
- **D2** `0x6f3ebef0`（同族 vt+0x424·1327B）＝三支主效果体；`[abil+0x150/158/160/168]` 四内嵌修饰器 `call [eax]` 刷新形；`'Aldb'` 0x41426c64 联动支。
- **D3** `0x6f4c6e10`（CL/HW vt+0x43c·399B）＝**`0x6f661060` 十三栈参新形**（11 参形第 10/11 参间插 `0xf`＋目标 widget）。
- **D4** `0x6f5306d0`（ItemGiveGold·88B）；**D5/D7** FL/MB 生命周期槽族（vt+0x438/434/430 同构/异形对拍）；**D6** `0x6f5b94b0`（Exhume·294B）＝尸体创建＋0x400 临时能力门，真字节 `[vt+0x8c]`（伪码 vt+0x94 勘正候选）。
- **勘正候选三件**＝①表 2 槽语义标注（效果实体生命周期族 vs 四路目标分派）②D6 `[vt+0x8c]` ③D2 `or 0x280` 双站。登记于增补五，不翻原文。

## 验证结果

| 项 | 读数 |
| --- | --- |
| 探针 | `evidence/parsers/probe_e0310_effectslot_ev.py` **158 PASS / 0 FAIL** |
| 双跑 | `--write` 双跑＋`--check` 复跑同哈希 sha256 `401f9e091d2378fdc7e9d03c428689a19978b20c90cc883ea4fe1640cf40bc52`（摘要 69,421 B） |
| 自检红 | 三轮 15→1→1 笔，全自身钉值缺陷（push/call 站位看串×3／imm32 小端误读／指令字节数配比×4／hex 错位／shape 未规整／Q9 档归属错），逐笔真字节修正＝先例续证 |
| cargo 门 | 不适用（零 crates 改动）；全量未跑〔多窗口令〕；evidence_index_format 未跑（索引 token 零触碰） |

## 沿留移交（R441 起）

①G1 余量体级（`0x6f56e3f0`/`0x6f56ea20`/`0x6f5b74b0`/`0x6f56e410`/`0x6f56da80`，再 AOsh/AUcs/AOcl/AEbl/AHwe/AOsf/Ablo/Aply）②G0 46 类清单探针化登记③`0x6f4af500`（D3 回调）与 `0x6f4c53e0`（AOcl 跳链回调）体级④`vt+0x430` 挂 Buff 三体＋`vt+0x42c` 取值器⑤G3 执行向量⑥槽族语义勘正①归属窗裁定（E-0313 域窗）。

## 账目

`docs/evidence/e0310.md`（增补五）＋台账 R440 节＋`docs/tracks/tr-battle.md` 前沿行＋探针/摘要两新件＋本记录。工作件（pseudo 抽取/recon/日志）留 `.local/dota-speceff-ev/` 不入仓。共享档 BLOBFILE 自落位前一刻 HEAD blob 纯 LF、显式 `--base`；EVIDENCE.md/TRACKS.md 零触碰；他窗在途件零触碰零代修零卷入。
