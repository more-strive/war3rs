# 任务记录：AUDIO-TAIL75-EV（audio 台账轮 75）

- **日期窗**：2026-12-17（含调度侧「下午单窗令」停轮后续跑令补位续跑）。
- **身份**：war3rs 仓库 audio 线取证窗（ZCode 派工体系窗·模型 GLM-5.3-Flash）；调度基点 1be26bf2。
- **目标**：E-0281（docs/evidence/e0281.md）串/表域＝轮 74 沿留移交④⑤两件取证：④节点 dtor 其余 caller 宿主体级（0x6f1a1e60/0x6f1a2160/0x6f1a2140/0x6f1a1cf0 带）；⑤61c0/45e0/3ea0 PROPARRAY 域体级。两件逐体 extents/助记级定谳＋caller 归属结论写回台账末节与 e0281.md 增补节。纯取证零码零 REA job（桥冷→零桥 capstone＋PE 直读通道）。不取：①（模型域按需）②③（按需）⑥uc sim1（内存护栏）⑦（轮 69/70 归属域件）⑧（运行期他机）。

## 证据 ID 与依赖

- **证据 ID**：E-0281（本刀增补节＝「2026-12-17 AUDIO-TAIL75-EV」·事实㊿–52）；引用不重证＝事实㉞（dtor/成员 dtor census 逐站·轮 71）、事实㊷（孤体子图八体·轮 72）、事实㊱（六 vt RTTI＋四表槽表·轮 72）、事实㊳（四胞胎拓扑＋共享体 census＋粒度取幂五件旧载·轮 72）、事实㊺（naked 4360/4380·轮 73）、事实㊹（4560/45a0/4b30/4b80/5530/5560 三宿主＋4020/40b0 正名·轮 74）、e0053 事实⑧（FF 25 disp32 直槽 IAT 读法＋0x6f1205ce=#403/0x6f120628=#401）、e0133（memset 0x6f7716ba）、轮 60 定谳H（Storm!#405 IAT=0x6f94e67c）、轮 65 事实⑪（#405 数组重分配用法形）。
- **资源/REA 依赖**：零 REA job、零新 raw；testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a＝探针 S0 断言过）；零桥 capstone＋PE 直读＋档 blob 直读；先例探针骨架＝evidence/parsers/probe_audio_tail74_ev.py（复用 pin/extent/e89_census/three_zero/summ_sha 与 S0–S1 join 结构）。
- **对账**：开工 fetch 后 HEAD=76772419（＝origin/main·MENU-R444-EV 先落零交集）；班中调度侧「下午单窗令」停轮（14:55），续跑令后复跑 fetch＝HEAD=53528a03（origin/main=3d6bc1cd＝DOTA-SPECEFF8-W 先落＋本机领先三笔用户手开窗短句风格提交 6cbb0a7a/26b34462/53528a03〔悬崖/HUD 面·与本窗零交集〕·盘面干净）；台账真身（HEAD blob 纯 LF）末节现读轮 74＝取号轮 75 零撞号；tr-audio 前沿行现文＝AUDIO-TAIL74-EV；共享档 blob 基点＝落位前一刻 HEAD 53528a03。

## 实现范围（纯取证零码）

- **事实㊿** T2 条目/表邻域带 [0x6f1a1ca0,0x6f1a1e95) 全带 10 体 extents 全钉（全三通道零孤体带）：1ca0 桶框摘链微体 22 条／1ce0 .H 释放微体 9 条〔沿留清单「0x6f1a1cf0」锚位精化＝1cf0 是其体内 push 站非体起点〕／1d00 条目 deleting 前缀体 7 条〔memdtor 1a50→E9 尾跳 ndtor 1b40＝事实㉞ 0x6f1a1d06/0x6f1a1d0e 两站宿主＝naked 4360/4380 同形位；E9 尾体＝body_end 扫描器局限 jmp 终界＋pad int3 双钉＝轮 74 先例〕／1d20 .H 释放微体重体 9 条／1d40 stride-0xc 寻址微体 8 条／1d60 头框 deleting dtor 37 条／1dc0 表 deleting dtor "delete" 形 18 条（call 1aa0 容器清理）vs 1df0 vt+8 槽 18 条（call 1bd0 表清理）＝同构两形对／1e20 条目 deleting dtor 微体 23 条／1e60 条目 deleting dtor 全形 21 条〔"delete"/-1〕vs 2910 vt+0 槽 16 条〔类 tag ".?AUCAnimList@@"/-2〕同构差一参对拍＋2140 RemoveAndRelease T2 同位死克隆 13 条（vs 轮 74 CB/CL 版 4af0/4b10 在役）＋2160 销毁辅体 29 条复钉＋2110 锚框重置 11 条/2130 读值 2 条微体＋1b40/1a50 census 复核＝事实㉞ 逐站全等。
- **事实51** PROPARRAY 域三体：3ea0 双段释放助体 [3ea0,3eed) 34 条（逐记录 ".H" 环→数组本体 #403(".?AUPROPARRAY@@",-2)·caller 全谱 10 站归属闭＝E8 恰 8 {4366/4386∈naked 前缀㊺·4569/45a9∈4560/45a0 条目 deleting 析构㊹·4b52∈4b30/4ba2∈4b80 ndtor㊹·553a∈5530/556a∈5560 释放 vt+0㊹}＋E9 恰 2 {3e13∈3e20·3ff0∈3f70}＋dword 零）；61c0 记录数组重分配迁移体 [61c0,633b) 135 条（旧尾 .H 释放环→#405 realloc@6229→败 #401@6242＋逐记录深拷贝迁移〔.H 数组 #405(0,n*4) 新配@62c0＋逐 dword 拷贝→旧 .H #403 释放〕→尾 #403 旧数组@632d·caller 全谱＝E8 恰 2 {5115∈50d0·65f9∈65c0} 零 E9 零 dword）；45e0 条目 deleting dtor 简形孤体 [45e0,4618) 23 条（三通道零·vs 4560/45a0 全形差＝单段 [ecx+8] 直取·T2 域同构位 1e20）。
- **事实52** 伴生三件：47f0 粒度取幂体真身 [47f0,4829) 21 条双出口（E8 恰 2 {50f6∈50d0·65e1∈65c0}＝轮 72 ㊳「粒度取幂五件」中 4560/45a0 经轮 74 ㊹ 勘正后取幂体正身·0030/1f90/1fd0 维持原载）；50d0 PROPARRAY 预留体 [50d0,5182) 69 条 Reserve(need,zeroFlag)（E8 恰 2 {4636∈4620 CB 节点 ctor·4716∈4700 CL 节点 ctor}＝CB/CL 条目 ctor 的 ANIM 数组预留站）；65c0 PROPARRAY 增长体 [65c0,6604) 32 条 Grow(delta,zeroFlag)（三通道零）；IAT 三桩钉（FF 25 disp32 直槽形）＝0x6f1205ce→0x6f94e5c8(#403)/0x6f12062e→0x6f94e67c(#405·轮 60 在档)/0x6f120628→0x6f94e678(#401)；cstr 五件＝0x6fb823d8=".?AUCAnimList@@"/0x6fb824a4=".?AUPROPARRAY@@"/0x6fb7a270=".H"/0x6f950b70="delete"/0x6f9518fc=stpl.h 全路径。

## 未决项（沿留移交·轮 76 起）

①释放体 4950/4980 caller 宿主体级（模型域六站归属）＝模型域按需；②静态 float 0x6fbe4018 读面＝按需；③T2 插体/工厂两段舞步与查体走链执行级对拍＝串/表域按需；④1d40 stride-0xc 寻址微体用途与 2110 锚框重置微体宿主归属＝串/表域按需；⑤uc sim1 干净复跑＝内存富余窗；⑥轮 69/70 沿留接转（模型域/枚举域/e0336·e0250 归属窗）；⑦孤体子图运行期判别＝运行期他机。

## 验证结果（实际输出；全量未跑〔多窗口令〕）

- 探针 `evidence/parsers/probe_audio_tail75_ev.py`：首跑 --write **273/276**（3 红全自身钉值缺陷＝①1d00 E9 尾体 body_end 扫描器局限〔cnt 29 至 1d37〕改 jmp 终界＋pad int3 双钉；②61c0 站址两笔笔误〔push -2 实址 0x6f1a6219 非 621b；0x6f1a6283=mov eax,[ebp-4]·0x6f1a6286=add esi,[eax+8]〕）→修正后 **--write 双跑 279/279 全绿（EXIT=0×2）＋--check 复跑 279/279（EXIT=0·同 checks 集）**；--write 双跑同哈希＝摘要文件字节 sha256 `08f431097871820e70a8f0dae371272fe60631ae3bc7ab1045f10c3d9ccee1b9`（第二次 --write 后字节不变）。
- 摘要 `evidence/summaries/audio-tail75-ev.txt` 2,670B 纯 LF（CR=0）。
- 行尾守恒：e0281.md／audio-asset-ledger.md blob＝纯 LF 尾追加（BLOBFILE·显式 --base 53528a03）；docs/tracks/tr-audio.md LF blob 行数守恒 12 行 CR=0（前沿行 1:1 锚替换）；探针/摘要/任务记录纯 LF 新件。EVIDENCE.md/TRACKS.md 索引 token 零触碰（evidence_index_format 未跑＝索引表零触碰）；crates/ 零触碰；无 cargo 面。
- 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 REA job。
