# FXENV-EV2 取证窗任务记录（2026-12-06，对局线 FX 环境第二班纯取证窗）

## 目标

收 docs/evidence/e0313.md 未决项三组「首批消费刀只存状态、逐帧行为未取」的环：Q1 漂浮文字逐帧老化/淡出/屏投影（U-2 TextTag 半边＋U-7）、Q2 地面贴花逐帧相位推进（U-2 贴花半边）、Q3 闪电段几何（U-2 闪电半边）；Q4（取到哪算哪）U-8 CGameState ctor 初始值＋FloatStatAttr::write_diff；Q5（取到哪算哪）U-6 光照域模型装载回调三体。零 REA job、零 War3.exe 启动/attach、零 crates/ 行为码。

## 证据 ID 与资源/REA 依赖

- 基档：e0313.md 全文（E1–E6 契约表、未决 U-1..U-8、消费注记一）＋两摘要 e0313-fx-env-{static,emu}.txt＋两探针（复跑未改）。
- 查库复用：e0332.md S5（显式时间槽 [0x6fbe3d70]／写体 FUN_6f186d60／游戏毫秒 FUN_6f30d610）、e0333.md（无时间槽新项）、e0231.md 事实 G/D（IdleTick/AsyncIdleTick handler→CGameUI+0x238/+0x23c 累加槽；GameTick 四族步进）、e0334.md（文字链域 0x6f0ce/0x6f0e1——TextTag UI 帧同族）、e0253.md 增补二（RNG 核 FUN_6f199400 终裁、字节偏移表读、全局单例 [0x6fbc5fb0]）、e0328.md、e0300.md（增补十一贴花交叉引用）、E-0234 记忆（0x6f9517c0 表）。
- 零桥通道：evidence/parsers/zero_disasm_cs.py／zero_disasm_func.py；执行台 uc_emu32.py（--selftest 10/10 开工过）。
- 目标核验：Game.dll sha256 e04d1716…d0c3a ✓（开工核，静态探针复核）。

## 本班定谳（详文见 e0313.md 增补节 A–F）

1. **Q1 逐帧核 FUN_6f8781e0**：`test [rec+0x30], 0x12`（bit1 Suspended∪bit4 已销毁跳过；bit2 隐藏不跳）→ `age += dt`（值传参）→ Permanent(bit3) 支 `[rec+0x27]=[rec+0x28]`（alpha 复位，不动 alpha 逻辑）→ 非 Permanent：`lifespan ≤ age ⇒ FUN_6f877060(mgr, h)` 自动销毁（与 DestroyTextTag 同体：bit4 置、压空闲表、活跃−1、双销拦截）；否则 `FUN_6f878260(rec)` 淡出核。
2. **淡出核 FUN_6f878260**：`age ≤ fadepoint ⇒ 不动 alpha`（comiss jbe，NaN 无序也跳）；`A = trunc(base_alpha(+0x28 byte) × clamp((lifespan−age)/(lifespan−fadepoint), 0, 0.99))`——**钳制上界 0.99f**（[0x6f964d88]=0x3f7d70a4），写入 [rec+0x27]（颜色 dword 的 A 字节）。
3. **dt 步长来源**：CGameUI 帧宿主 **FUN_6f368480**（vt 0x6f98dcfc，E8 零调用方＝虚表派发）：入口 `[+0x23c]`（AsyncIdleTick 载荷累计，E-0231 事实G FUN_6f3617d0 写）取出清零→[+0x390] 累计钟；TextTag 推进 dt=**[+0x238]**（IdleTick 载荷累计，FUN_6f361830 写），帧尾清零；帧头 FUN_6f30d610（游戏毫秒）→FUN_6f186d60（写显式时间槽，E-0332 S5.2 同站）。与 E-0332 S5 显式时间槽不同槽（精灵动画 vs TextTag）。
4. **双池架构（勘正候选面）**：池₁＝CGameState+0x2c8 内嵌（ctor FUN_6f262a60 尾段 0x6f262d2a；native 全部 15 个 `add ecx,0x2c8` 转接站归它）；池₂＝[0x6f770f50()+0x30] 惰建（FUN_6f766bc0，alloc 0x88，同 ctor FUN_6f876550(串id, 0.05f)）——由环境上下文总推进 FUN_6f770670→FUN_6f766c80 推进；pool₂ 全参创建体 FUN_6f876b00（pos/vel/height/color/lifespan/fadepoint/旗全参＋立即建帧）为引擎内部通道，JASS native 不触。
5. **Q2 贴花相位推进 FUN_6f73ec80**：门 FUN_6f72e0e0=[rec+0x2c]!=-1；dt 门 ≥2^-8（[0x6f95be14]）；tick=FUN_6f7712e0(dt×256.0f)（trunc）；三相位推进序 birth(+4≥+0x3c→1)→paused（暂停中 +4 钳=+0x3c；非暂停 +4≥+0x3c+0x40→2）→decay（+4≥+8 总 tick→**FUN_6f736750([rec], [rec+0x2c])** DestroyImage、+0x2c=−1、+4=0、返 0）——**相位切换帧 jmp（0x6f73ecf5）不连推 decay**；宿主链 FUN_6f770670→FUN_6f742860（FUN_6f7276d0＋[world+0xb0]）→FUN_6f7426d0（[coll+8]/[coll+0xc]；完结压 [coll+0x14] vector 复用）。颜色：推进体不写 +0x34；当前色渐变在渲染提交边界（+0x34 仅创建/Finish 写）。
6. **Q3 闪电几何 FUN_6f87a410(rec, out)**：len=double sqrt（_libm_sse2_sqrt_precise）；**段点数 n=trunc(len/AvgSegLen+2.0f)+1**；中间点 `pts[i]=A+d×(i×(1/(n−1)))+noise_i×(NoiseScale×len)`（**inv=1/(n−1)=1/段数**，d×i 先 ×inv 后两步 f32）；noise 装配 `f=(rand&0x7fffff)|0x3f800000∈[1,2)`、`rand<0 ⇒ 2−f 否则 f−2 ∈(−1,1]`；**RNG＝专用槽 0x6fbf16a0**（.data BSS；uc 台静态初始化 thunk 后 {0xee721ed6, 0x34708874}）——非 JASS 全局 [0x6fbc5fb0]。每帧体 FUN_6f87b3b0：TexCoordScale fmod 相位（[rec+0x7c]）、脏位 +0x48 门（0 跳重生成）、重生成后 UV/索引装配（1/(2n−2)、1.0f/0.5f 交替）、**每帧无条件 0.75×rec 段点＋0.25×全局缓冲（0x6fbf16a8，FUN_6f87a410 第二次生成重采样）抖动**。Duration(+0x44) 无逐帧消费（仅元数据＋getter）＝到期处置不存在；脏位消费点=FUN_6f87b3b0 头 `cmp [esi+0x48],0`。
7. **Q4 U-8 闭**：CGameState ctor FUN_6f262a60：+0x28 TIME_OF_DAY 格构造 FUN_6f771ab4(+0x28, 0x10, 1, 元素ctor 0x6f201c20)＝{base=+0x2c: 0, vel=+0x30: −1, eval=+0x34: −1}；+0x5c scale 属性对象（vt 0x6f96fd60）{+0x60: 0, +0x64: −1, +0x68: −1}；+0x80 is_day int 属性对象（vt 0x6f96fd88）{+0x84: 0, +0x88: −1, +0x8c: −1}——**产品零初始化 (0.0/0) 与引擎一致**。写核 FUN_6f03afb0（ecx=属性对象）：域解析 FUN_6f037350→当前值钳 [域+0x78, +0x80]→diff＝软减→FUN_6f10e2c0 差报——**不直接回写 base/vel/eval**（回写方＝差报消费链，未逐）；产品 write_diff 的清零 vel/eval 约定与引擎真形差异登记为消费注记。
8. **Q5 U-6 推进**：回调三体读数真式——FUN_6f36ea90：`out=(TIME_OF_DAY×[light+0x39c])÷[light+0x398]`（软乘 FUN_6f0527e0＋软除 FUN_6f052af0；键 0x80202 格解析 FUN_6f2676d0(game,2)＋FUN_6f03adf0 读）；FUN_6f362650：`out=[light+0x19c]→FUN_6f3431c0` 12B；FUN_6f36ea70：`out=[light+0x18c]` 12B 快照。调用形状=(ecx=light ctx, edx=out, 栈 0/1)。[+0x398]/[+0x39c] 装配站：同形偏移全域 84 站不可区分＝沿留。

## 执行台对拍与验收向量

- 探针 `evidence/parsers/probe_e0313b_fxenv_ev2_emu.py` → `evidence/summaries/e0313b-fxenv-ev2-emu.txt`（**74/74**，双跑同哈希）；静态 `probe_e0313b_fxenv_ev2_static.py` → `e0313b-fxenv-ev2-static.txt`（**56/56**，双跑同哈希）。
- T1：跳过门/Permanent alpha/age==fp 不淡出（comiss jbe）/just-over 198（t=0.9998 clamp 0.99）/near-end 1/crossed-lsp 0/neg-span 198/NaN 不变/销毁 bit4+空闲表+活跃数/双销拦截/查找界 100。
- T2：V1 两帧相位 0→1（+4=256→512）/V2 暂停钳/V3 相位 1→2（+4=768；切换帧 jmp 不连推）/V4 单帧完结（DestroyImage 栈参 [img=5]＋img=−1＋复位＋ret 0）/V5 dt 恰等 2^-8 不推进/V6 tick=1/V7 无图像门。
- T3：段点数 8（trunc(100/20+2)+1）／8 点逐位（RNG 初态 0x12345678/0x7c746084）／末状态 {0xee721ed6, 0x34708874}／步进 3×(n−2)。
- T4：37 条静态字节门（ctor 三属性站/元素 ctor/常量/关键指令/RNG 槽站×3/BSS 初值）。
- 观察注记：FUN_6f7712e0（CRT _Dint trunc）主段纯 SSE 真跑可达；跨 emu_start 的同输入 tick 读数在本台出现非确定（unicorn 观察异象），跨帧断言改由单帧向量＋trunc 模型组承载（T2.tick 组），详 emu 摘要注记。

## 未决项（新增/沿留）

- Q1 仍阻塞：屏投影体与 vel 逐帧积分（帧渲染域 0x6f0caa90→0x6f0cb4a0→0x6f0cb110 链与排版度量 FUN_6f0d7e30 已定位，逐句未取）；UI 帧类身份（0x8c B 文本帧、帧管理器 0x2c8 B、全局单例 [0x6fb66558]/[0x6fb66568]/[0x6fb66594]）未反索 RTTI。
- Q2 沿留：贴花渲染侧渐变采样（imageType=4 渲染管线）；FUN_6f7276d0（总推进前置）。
- Q3 沿留：pool₂ 全参创建通道的调用方语义（0x6f76d740 转发体上游）；FUN_6f7668e0/6f766ad0 等环境子系统推进体归型。
- Q4 沿留：属性写核的差报消费链（FUN_6f10e2c0 下游回写方）。
- Q5 沿留：[light+0x398]/[+0x39c] 装配站（同形偏移全域 84 站不可区分）；昼夜切换的光照插值消费站（渲染提交边界，FUN_6f368480 内 day/night 模型推进站已记）。
- 双池语义：pool₂（[0x6f770f50()+0x30]）与池₁ 的实例分工（JASS native 只触池₁；pool₂ 帧挂同构屏）沿留归属窗勘正候选（E-0313 D3「池内嵌于 CGameState+0x2c8」陈述对池₂ 不成立，需勘正注记）。

## 验证结果

- 开工：git log 核号（开工 HEAD=6dc6d35c）；Game.dll sha256 ✓；uc_emu32 --selftest 10/10 ✓。
- 台账末节开工时 R113 ✓；收班 HEAD 前移（419061ad M-TEXT-3、ea097361/c24cc006 核账补丁）——台账 R114 节按 HEAD blob 重建，先落保号、后到让号。
- 探针裸跑 74/74＋56/56；--write 双跑同哈希（emu fe32a30f…／static 49fd6085…）；--check 逐字节一致。
- evidence_index_format：见收班节（隔离树实跑记录）。
- **全量未跑（多窗口令 2026-12-05）**。零 REA job、零 War3.exe 启动/attach、零 crates/ 改动。

## 收班

- **提交**：b33fd408（files changed=9，1181+/5−；回读核对逐文件：EVIDENCE 1 换 1〔仅 E-0313 行增补段〕、TRACKS 4 换 4〔索引 TR-BATTLE 行／台账末节索引对局行 R114 头插／TR-BATTLE 前沿句 ⓪ 段替换·原 R113 段降「此前⓪」／TR-RENDER 前沿行尾 Q5 一句〕、台账 9+〔R114 节〕、e0313.md 68+〔增补 A–H 节〕、探针两件＋摘要两件＋任务记录新增）。共享文档三件走 PATH=BLOBFILE（盘面字节=提交字节；SKIP-WORKTREE-SYNC 三条「盘面已偏离基点」＝盘面即新 blob 终态，良性不覆盖）。
- **验证终数**：emu 探针 74/74（双跑同哈希 fe32a30f…b7a571）、static 探针 56/56（双跑同哈希 49fd6085…c202853）；evidence_index_format 主目录直跑 5/5（盘面共享文档无他窗在途 hunk、终态即提交字节——未走隔离树）；提交前核号 git log -1=ea097361、sentinel clean；提交后 python 字节回读四份文档内容断言全过。**全量未跑（多窗口令 2026-12-05）**。
- **零 REA job、零 War3.exe 启动/attach、零 crates/ 改动、零新 E-ID（预占 E-0337 未用；EVIDENCE 末号仍 E-0336）**。
- 台账 R114 保号成功（追加前 HEAD 末节=R113；中途 419061ad/ea097361/c24cc006 三笔他窗落库均未触对局台账，blob 构造于 b33fd408 父=ea097361 基）。

