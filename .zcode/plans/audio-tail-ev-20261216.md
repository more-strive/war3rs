# 任务记录：AUDIO-TAIL-EV（audio 台账轮 54）

## 目标

消费 audio 台账轮 53（b64a10b6）沿留移交第一件＝「EV22② fmt 截写勘误候选归其档裁定（仍开放·e0134 域）」：对轮 46 AUDIO-WATER-SLK-EV 在 e0134.md 增补 AUDIO-EV23 节登记的勘误候选（EV22②「Storm!Ordinal_578(目的,0x104,'%s\%s\%s'@0x6fa5308c,&DirBuf,&FileBuf,&FileBuf,j,'.mdl'@0x6f970c50)」fmt 引文截写＝真形 '%s\%s\%s%1d%s'）做归档裁定。裁定窗纪律＝不采信任何一窗转录，直接对 Game.dll 真字节独立复证后裁定；登记不翻原文（EV22② 原文维持）。

## 开工对账

- 开工 fetch HEAD=b64a10b6（调度基点同值零漂移）＝TERRAIN-WATER-TABLE2-W 轮 53 已落库。
- 台账末节现读（HEAD blob）＝轮 53；任务书快照「HEAD 现读轮 52，本窗自轮 53 起」陈旧＝按「台账末节现读顺延取号」取号**轮 54** 零撞号。
- 沿留第一件核＝EV22② fmt 截写勘误候选归其档裁定（e0134 域）＝非运行期/跨域/Storm 域、未被消费（轮 46 R45 沿留①与轮 53 沿留①两度明示零触碰）＝取件；已知勿取件（terrain_water_table.rs/lut_anim.rs/shore_sprite.rs 面＝TERRAIN-WATER-TABLE2-W 已收班域；FUN_6f6f1c80 走查器域＝轮 50/52 已清）零触碰。
- ListSessions 核：前棒窗 AUDIO-ALERT2-EV（sess_3a67767f）＝idle 已收班三刀（cb7dd144/1254a30d/a89c81a3）＝续棒满 2 次不再续＝零复活撞车；TERRAIN-WATER-TABLE2-W（sess_db4576d0）＝idle 已收班；PREFS-FONTFLAG-EV＝idle（menu 台账）；RENDER-TAIL-EV/BATTLE-TAIL-EV＝异台账（worldrender/battle）＝audio 台账无在做窗。
- 前棒窗前身（AUDIO-ALERT-EV sess_fe31cf7b）留盘三件（.zcode/plans/audio-alert-ev-20261216.md、evidence/parsers/probe_audio_alert_ev.py、evidence/summaries/audio-alert-ev.txt）＝按死窗留盘件消化：本窗 --check 复证 144/0（见验证节）＝保持未跟踪零触碰零提交（轮 47 先例同口径）。
- 工作树台账/tr-audio/e0134/e0279 呈 M 形＝BLOBFILE 落库后工作树陈旧基（先例在档）＝动档以 HEAD blob 真身重建基点（显式 --base b64a10b6）。

## 证据 ID 与资源依赖

- **E-0134 增补 AUDIO-EV22 节**：EV22②＝FUN_6f6e4d10 岸波组串取值体站级转录（体界 [0x6f6e4d10,0x6f6e4df7)·栈参 {行,组 i,目的 buf,0x104,j}·ret 0x14·尾调 Storm!Ordinal_578 fmt 引文 '%s\%s\%s'@0x6fa5308c·thunk 0x6f1205d4·站 0x6f6e4dd7）＝裁定对象。
- **E-0134 增补 AUDIO-EV23 节**：EV23②＝fmt 字节钉真形 b'%s\%s\%s%1d%s\0'＋勘误候选行「登记不翻原文，归其档裁定」＋真拼径 {shoreDir}\{shoreXFile}\{shoreXFile}{j}.mdl＋ext 0x6f970c50=b'.mdl\0'＋旁证 0x6fa53070='waterID'/0x6fa53078='TerrainArt\Water'＝裁定基准。
- 摘要侧证：evidence/summaries/e0134-shoreband-audio-ev22.txt（截写形引文）/e0134-waterslk-audio-ev23.txt（真形观察）。
- 零 REA job（零桥 capstone＋PE 直读通道全程）；零新 raw；零新 E-ID（裁定属既有 E-0134 域）。
- 二进制：testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a＝基准哈希门过）。

## 裁定与机械对拍（实现范围）

**裁定＝候选成立**：EV22② 引文 '%s\%s\%s'（8 字节）为真形 '%s\%s\%s%1d%s'（13 字节）的严格前缀＝截写（前缀截断）机制字节级实证；EV22② 原文维持不翻，后续消费一律按 EV23② 真形＝真拼径 {shoreDir}\{shoreXFile}\{shoreXFile}{j}.mdl（j∈[0,Var)）维持 EV23② 定谳。

机械对拍七件（零桥 capstone＋PE 直读独立复证）：
1. 真字节 b'%s\%s\%s%1d%s\0'（NUL@13·24B 邻域窗＝尾随 NUL×3＋'WESTRING' 邻串）。
2. 截写机制＝引文 8B≡bytes[0:8] 严格前缀＋余段 bytes[8:13]=b'%1d%s'。
3. ext@0x6f970c50=b'.mdl\0'＋旁证常量两件（EV23② 旁证对独立复证）。
4. 调用站站级钉（FUN_6f6e4d10 尾段·0x6f6e4d8c 真指令界起＝三臂列号站 0x6f6e4d8c/91/98 复钉与在档站对合）：vt 槽 5 站 0x6f6e4db1 call [eax+0x14]＋装配链 push 序 8 参（'.mdl'@0x6f6e4db4→j[ebx]@db9→&FileBuf@dc0/dc1→&DirBuf@dc8→fmt@dc9→0x104@dce→目的@dd1）→call thunk 0x6f1205d4@dd7＋caller 清栈 add esp,0x20=8×4 cdecl vararg 形＋mov eax,1@de4＋ret 0x14@df4。
5. 计算断言＝格式消费位（'%s'×4＋'%1d'×1＝5）≡ fmt 后 vararg 5（8 push−fmt/0x104/目的）1:1＝j→%1d、'.mdl'→%s 为格式消费位非死参的机械证明。
6. thunk 六字节 ff25c4e5946f＝jmp [0x6f94e5c4]＋IAT 槽 u32=0x80000242＝按序号导入 flag|0x242(578)＝Storm.dll!Ordinal_578 机械定谳。
7. imm32 普查＝fmt 0x6fa5308c 全文件恰 1 消费站（off 0x6e41ca·操作数 VA 0x6f6e4dca＝指令站 0x6f6e4dc9+1·∈FUN_6f6e4d10 [0x6f6e4d10,0x6f6e4df7)）＋thunk imm32 恰 1 站（off 0x11f9d6·prev=0x25）＋ext 14 站（共享 '.mdl' 常量·含本站 off 0x6e41b5→站 0x6f6e4db4）。

落位：e0134.md 文末「勘误裁定 AUDIO-EV22② fmt 截写」节（BLOBFILE 自 b64a10b6 HEAD blob 纯 LF 追加）＋勘误候选汇总节插 1 行（E-0124 行后）＋台账轮 54 节＋tr-audio.md 前沿行 1:1 锚替换（11 行守恒）。

## 未决项

- 本刀裁定闭账轮 53 沿留①＝e0134 域勘误候选面清零，无新未决。
- 接转（原样）：Storm!Ordinal_578 内业 0x1503a3f0 令牌拆分＝Storm 域；轮 52 沿留①–⑤＝e0326/e0303/0x6f75/e0250g/e0281 各域；TR-HARNESS/E-0151/静音带接线归 game_client 等。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0134_fmtruling_ev.py`：**37/37**（--write 双跑＋--check 复跑同哈希 sha256 `60328fd25fd952d44f875d9646870e9f2744fac711f840594d1d3efb71ff20eb`；摘要 `evidence/summaries/e0134-fmtruling-audio-ev.txt` 25 行·LF=25/CR=0）。
- 自检红三笔全自身脚本缺陷（docstring 非 raw＋摘要格式串字面 '%1d' 误当格式符＋imm32 操作数 VA 误当指令站址 off-by-one〔0x6e41ca→0x6f6e4dca＝指令 0x6f6e4dc9+1〕）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 前棒留盘件消化复证＝`probe_audio_alert_ev.py` --check **144/0**（与前身留盘任务记录/轮 47 所载一致；留盘三件保持未跟踪零触碰零提交）。
- blob 构造断言全过（三共享档纯 LF／e0134 插行锚＝E-0124 行后／ledger 尾锚＝轮 53 沿留行／tr-audio 11 行守恒）。
- 全量未跑（多窗口令 2026-12-05；纯取证零 crates 无 cargo 门）；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 REA job、零 crates 触碰。

## 收尾

- 提交（window_stage commit·显式 --base b64a10b6）：docs/evidence/e0134.md＋.zcode/plans/audio-asset-ledger.md＋docs/tracks/tr-audio.md（三件 PATH=BLOBFILE）＋evidence/parsers/probe_e0134_fmtruling_ev.py＋evidence/summaries/e0134-fmtruling-audio-ev.txt＋本任务记录。
- 工作件留 .local/audio-tail-ev/（文本件＋builder＋blob）不入仓；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。
- 沿留移交（轮 55 起）：①轮 53 沿留①已闭账＝e0134 域勘误候选面清零②Storm!Ordinal_578 内业＝Storm 域（原样）③轮 52 沿留①–⑤＝e0326/e0303/0x6f75/e0250g/e0281 各域（原样）④TR-HARNESS/E-0151/静音带接线归 game_client 等＝原样接转＝下一棒按台账末节沿留自任接续。
