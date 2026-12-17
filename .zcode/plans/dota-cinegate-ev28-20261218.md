# DOTA-CINEGATE-EV28 任务记录（2026-12-18·续棒第八刀）

## 目标
续棒令取 R509 沿留④⑤拼刀＝FUN_6f66a710 宿主 0x6f4d1072 回扫未达收尾＋FUN_6f4d0c60 own-body。fetch 后台账末节现读 **R510**（他窗 EV20 续棒六＝R507 沿留①拆段二收尾·增补三十二被占）＝取 **R511**·增补**三十三**零撞号。件名核查 ev28 零冲突。

## 对账定谳（④⑤同体闭合）
**站 0x6f4d1072∈FUN_6f4d0c60 extent（[0x6f4d0c60,0x6f4d10a3)）＝宿主即 FUN_6f4d0c60 本体**——R509 回扫未达成因＝宿主回扫辅助的「线性解码遇内部早退 ret 即断」启发对 SEH 大体内多早退失效（既档坑「合法早退 ret 非界→extent 区间包含最强判据」形）＝本刀以线性可达真界走查（ret+cc 终止）机器证明区间包含。

## 证据 ID 与依赖
- 闭合：R509 沿留④⑤（本窗前刀）→R511。
- 既档 join：e0231（CBuffCyclone vft=0x6f9d0370 既档·姊妹 CBuffCycloneTwo 同段）、e0002 摘要（RTTI 全类表 CBuffCyclone）、e0328（R508 FUN_6f66a710 extent 61B＋R509 移交④⑤行＋E-0169 cookie）、e0336（FUN_6f66a710 查体）、e0169/e0213（0x6fbb81d4 槽常量族）、e0250（FUN_6f038ae0）、e0264（FUN_6f31f0d0）。
- 零桥取证：capstone＋PE 直读（Game.dll sha256 e04d1716…0c3a 探针 S0 门）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 实现范围（纯取证零码）
- **FUN_6f4d0c60 extent 补钉**＝[0x6f4d0c60,0x6f4d10a3) **1091B/371 裸 ret**＝55 8b ec＋SEH（handler 0x6f8ff3e8＋cookie 0x6fb6a774＋fs:[0]＋sub esp 0x20）＋尾后 3B 0xCC＝thiscall ecx=ebx 对象（[ebx+0x30] 惰性取·零→call FUN_6f038ae0）。
- **callee census（线性流读数）**＝63 call 站＝**37 静态种＋13 虚站**（[eax+0x29c]/[eax+0x64]/[eax+0x84]/[eax]×2/[edx+0x1c]×3/[edx+0x29c]/[esi+0x88]/call eax×3）＝0x185 模型域（FUN_6f185460/6f185a40/6f186d30/6f186f20/6f186fc0）/0x6f3 技能域（FUN_6f31f0d0 e0264 既档）/0x6f6 单位域混编＝线性走查一次边界失配后自再同步注记（0x6f4d1055 不在流·0x6f4d105a 起恢复·站窗 SEQ 用窗起独立解码）；**逐句全转录（371 行）沿留另批**（深夜拆小批·对齐 R502/R505 专刀形）。
- **站 0x6f4d1072 语境**＝尾段 tag 0xb 查 ebx（FUN_6f66a710·e0336 既档查体）→命中则 FUN_6f50faf0(0xb)＋FUN_6f515460(4) 应用 edi＋[0x6fbb81d4] 槽常量块（e0169/e0213 既档族）＝旋风 buff 状态编排尾段。
- **caller 谱**＝E8/E9/imm32 三通道全零＝**vt-only 纯分派体**（R501 FUN_6f038da0 同形）。
- **vt 成员＋COL→RTTI 走查**＝全文件 dword 恰 1 处＝唯一 vt 0x6f9d0370 偏移 0x340（slot208 高槽大表类·专有成员）＝COL 0x6fa9a8fc（sig 0）→TD 0x6fb93f64（.data）→**RTTI 类名实读 .?AVCBuffCyclone@@＝CBuffCyclone（e0231 vft 既档＋e0002 全类表既档）**＝FUN_6f4d0c60＝CBuffCyclone vt slot208 专有成员（旋风 buff 状态编排体）。
- 账目＝e0328.md 增补三十三节＋台账 R511 节＋tr-battle.md 前沿行 R511 置顶＋探针/摘要两新件＋本任务记录；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰零卷入。

## 未决项（沿留移交 R512 起）
①FUN_6f4d0c60 own-body 逐句全转录（371 行）＝另批专刀②FUN_6f4d0c60 类域下游（CBuffCyclone 类域/应用对象 edi 身份）＝按需③tail 新 callee（FUN_6f50faf0/FUN_6f515460/FUN_6f5154f0/FUN_6f67fb00/FUN_6f31f0d0 等 extent 面归各既档域窗）＝按需④R509/R510 沿留余项承原样。

## 验证结果
探针 `evidence/parsers/probe_e0328_cinegate_ev28.py` **65 PASS / 0 FAIL**（S0＋E1 extent/序言/SEH/insns/tail＋E2 census 63/37/13＋E3 站窗 SEQ 21（窗起独立解码）＋E4 三通道全零＋E5 vt/COL/RTTI 类名 8 断言＋J1 八断言六档既档 join）＝`--write` 双跑＋`--check` 复跑 EXIT=0＝摘要 sha256 `d43046c9fb38e2b02053af539e3afe759fb73f910bbee596c30ceefc1fb739a8`（2050B 纯 LF）＝自检红三笔均自身面（尾后断言 3B/2B 读差／虚站手数 10→机器 13／线性走查失配段站窗改窗起独立解码＝机器读数为准钉值修正）。纯取证零 crates（cargo 门不适用）；**全量未跑（多窗口令）**。
