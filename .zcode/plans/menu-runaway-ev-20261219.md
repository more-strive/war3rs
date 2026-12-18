# MENU-RUNAWAY-EV 任务记录（2026-12-19·menu 台账 R486）

## 目标

menu 台账 R485 节沿留移交①②⑤闭合（来源 docs/evidence/e0246.md 批 u 节沿留移交行＝81dac91c7 落库）：

1. ①FUN_6f32da10 大体 own-body（RUNAWAY·拆段沿留——大体拆段刀形：段边界取 call 站相界）；
2. ②FUN_6f351690 this 归属（E9 尾跳 thunk 靶形·写站宿主类归属）；
3. ⑤fn 表三锚语义（无缝带分发域——锚值/分发语义机器钉）。

沿留③（71 件 callee 族「只在续消费时再取证」）、⑤偏好 0x21 'nomidi'（归偏好域窗）、⑥⑦承原样＝不自取（任务书避雷清单④）。

## 开工对账

- 调度基点 HEAD=d65e3bd4b；开工 fetch TLS 瞬态一次（本地 HEAD==origin/main 同点）。
- 班中基点前移四笔：7ba0c587e（RENDER-SDBHOST6-EV render 台账 R207）/31700cc5d（BATTLE-CARRY9-EV 续棒三 battle 台账 R544）/cf6ef881e＋645185ace（TESTVEC-SYNC-W audio 台账 R90/R91）——`git diff --name-only d65e3bd4b..HEAD` 与本窗三共享档（e0246.md/menu-parity-ledger.md/tr-glue.md）**零交集**逐笔核证。
- 台账末节现读 R485（零撞号）→ 取 **R486**；tr-glue 第一前沿行现文＝menu R485 行（动态锚 1:1 前插）。
- 前身窗 MENU-SCRIPT3-EV 会话续棒 2/2 满退休＝非死窗接替、无在途稿；其面照常对账核未消费（本窗消费面＝其 R485 沿留移交行①②⑤）。
- 盘面他窗在途件（?? probe_battle_carry10_ev.py＋battle-carry10-ev.txt＝BATTLE-CARRY10-EV 在跑窗；?? probe_render_sdbhost7_ev.py＝SDBHOST7 续棒窗）零触碰零卷入。

## 证据 ID 与资源/REA 依赖

- 既有引用（引用即闭零重证）：E-0129（0x6f32da10 播放引擎核·0x6f13faa0 callers-7·FUN_6f33d870 环4 停止同序列）/E-0279（FUN_6f33bb90『销旧』同型＋[0x6fbe5b60] 环境音源槽）/E-0280/E-0283（callers join）/E-0151（0x6f335520 负缓存 in-place play core）/battle 台账 R415 ⑤b（0x6f32da10 extent 1178B/336 条既档读数·本窗勘正候选标的）/R200 SDB2B（0x6f771125 cookie）/E-0246 批 s/t/u（357690 链/复位体/批 u 沿留移交行）/E-0264 D1c（CStatBar vt[13]=0x6f3a49c0 每帧更新体）/E-0209（CLogDialog vt 槽值带＋ctor/CHeroLevelBar ctor＋基构造 FUN_6f383f60）/E-0083（CLogDialog text_refs 0x6f3820e4）/E-0002（RTTI 全类表）/E-0168（vt[2] 派发环 join）/E-0244（屏槽3 虚调族域）/e0333 ⑦（0x6f392060 callers 表）/e0256（0x6f1c3330 procedure_callers 表）。
- REA job：零投（全走零桥 capstone＋PE 直读＋COL→TD 名串走查；空洞均为零桥可闭面）。
- 目标二进制：Game.dll sha256 e04d1716…0c3a 动前实跑一致（testdata\WarcraftIIIFrozenThrone\）。

## 实现范围（纯取证零码）

- **面①**：FUN_6f32da10 真体界勘正 [0x6f32da10,0x6f32de76) 0x466/317 条（6 站 ret 0x18＝5 早退＋尾）＋拆段 SEQ 三段（界=call 站相界：SEG1 [da10,db6a) 105 条/SEG2 [db6a,dd36) 110 条/SEG3 [dd36,de76) 102 条）＋**0x6f32de80 环境音源销旧序列独立体 0x2A/9 条新钉**（E8 进入通道恰 1 站 0x6f33b07f∈FUN_6f33b050〔0xCA/71 条新 extent〕·E-0279 销旧同型 join）＝**R415 ⑤b 合并读数勘正候选**（336=317+10 int3 垫+9）＋主块 callee 面（E8 25 站全表＋vt+0xc×4＋join 集＋push 0x6f989bf0/0x6f989be0 对站）。
- **面②**：CGameUI 主 vt[3]=FUN_6f3519c0 事件分发体 own-body（P1 0x22C/176 条 SEQ＋跳表 0x6f351bec 33 项 id0..0x20＋P3 0xD2/49 条 id0x1c 处理块）；id0 臂 0x6f351a49 尾跳 0x6f351690（全 .text E9 唯一站）；入臂前 44 条零 ECX 写＝ECX=this 保持；COL→TD '.?AVCGameUI@@'（批 t④ join）；体内写站 0x6f35199c `[ecx+0x180]`/读站 0x6f35198a `[ecx+0x400]`（批 t⑤ join）＝**this=CGameUI 机器闭＝批 u 沿留②闭合**；FUN_6f351690 extent/sha/E8 多重集复钉。
- **面⑤**：fn 表三锚＝C++ 虚调分发域定谳——0x6f98f560=CStatBar vt[13]（COL 0x6fa8814c·e0264 join）/0x6f991044=CHeroLevelBar vt[13]（COL 0x6fa888f4·同体共享·两表差分恰 3 槽 {2,9,23}）/0x6f98fb1c=CLogDialog vt[58]（COL 0x6fa883fc·e0209 join）＝0x6f39d750 own-body 0x58/35 条新钉（文本提交路·0x6f38d3c0 批 s join）＋0x6f3a49c0 own-body 0x5B/24 条新钉＋三 ctor 落位站 {0x6f3820e4/0x6f380da3/0x6f383f96}＝**批 u 沿留⑥（R485 ⑤）闭合**。
- 可写刀挂面：tr-glue 可写刀行新挂「CGameUI [0x180] 电影场景模式域机」（未消费·验收入口 probe S2b＋e0246 批 v）。
- 触及文件：docs/evidence/e0246.md（批 v 节）/​.zcode/plans/menu-parity-ledger.md（R486 节）/docs/tracks/tr-glue.md（前沿行＋可写刀行）/evidence/parsers/probe_e246v_runaway_ev.py/evidence/summaries/e246v-runaway.txt/本任务记录。crates/ 零触碰。

## 未决项（沿留移交 R487 起）

①分发体 id 0..0x20 逐 id 臂宿主 own-body 族（本窗只闭 id0 臂与 id0x1c 臂 P3 extent·余臂靶清单在摘要）；②0x10064/0x10065 特支与 >0x10065 域臂宿主 {0x6f351d50/0x6f3520f0/0x6f3512d0/0x6f352790} own-body；③FUN_6f33b050 own-body 逐句（extent 已钉）；④CLogDialog slot58 arg1 载荷语义；⑤批 u 沿留③ 71 件 callee 族承原样；⑥偏好 0x21 'nomidi'＝归偏好域窗承令；⑦R480①②/R477①②/R478①③④⑦ 承原样。

## 验证结果

- probe_e246v_runaway_ev.py：**74/74 PASS，首跑零自检红**（builder 生成器防手抄）；三跑 summary digest 同哈希 **5202bc90fc3f1cdae497d2a1ec42c9a80c6c0b0f9f0bdd0bf3320c5c19e33bb2**；摘要文件 evidence/summaries/e246v-runaway.txt 11703B 纯 LF·file sha256 d39a5383319b9999b59ff3cae9e7bd294d23250e74b4702c7327a13c4c5e8c79；探针文件 sha256 2161d10c357fcdc589a47163bfa4b04fe924ab6aee17d7d4847aa7fd9c3ba6cc。
- SEQ 八段 105+110+102+9+176+49+35+24=610 条全元组逐条对拍＋八段体/段 sha256 整流锚＋跳表 33 项全值＋COL→TD 四组＋ctor imm32 census 恰 1 各。
- cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）；**全量未跑（多窗口令）**。
- 红线自查：零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 OCR/图像、零 unicorn/执行台、零 REA job、零 crates 触碰、他窗在途件零触碰。
