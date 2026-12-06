# FXENV-EV3 纯取证窗任务记录（2026-12-06，对局线 FX 环境第三班）

## 目标

补 FXENV-W 消费窗登记的证据洞（消费注记二未决 ①③⑤⑥），给下一次写码窗备齐可落码数据：Q1 闪电每帧体 FUN_6f87b3b0／壳 FUN_6f87b640 全转录＋执行台向量（fmod 相位式／脏位门与置脏站普查／UV·索引装配全式／全局缓冲惰初始化＋二次生成＋0.75·0.25 抖动；Duration 无逐帧消费负结论复核）；Q2 专用 RNG 槽 0x6fbf16a0 开局状态与播种站定谳（全 .text 引用普查＋0x6f019203 定性＋新 uc 实例只跑初始化读数）；Q3 光照回调三体执行台向量＋FUN_6f3431c0 转录；Q4 贴花完结记录复用表分配证据（先读 E5/D2 已载，缺才取）；Q5 差报方向字节定谳（FUN_6f03afb0／FUN_6f10e2c0 实参序）。零 REA job、零 War3.exe 启动/attach、零 crates/ 行为码、零新 E-ID。

## 证据 ID 与资源/REA 依赖

- 基档：e0313.md 全文（Q1–Q4、E1–E6、U-1..U-8、消费注记一、增补（FXENV-EV2）A–H、增补（SPLAT-EV）、**消费注记二（FXENV-W，HEAD 已落库）**——其未决 ①③⑤⑥ 即本班 Q5/Q2/Q1/Q3 问句）。
- 上游只引不重取：E-0253 增补二（RNG 核 FUN_6f199400／初始化体 FUN_6f1ae7e0 init(seed) 公式／软减 FUN_6f0528b0 dst=*edx−*栈参）、E-0322（init(0x12345678) 钉值）、E-0328（45 流与 JASS 全局指针 [0x6fbc5fb0]）。
- 开工核对：git log 核号（开工 HEAD=fa182115；收班时 HEAD 前移至 4bd9b934——FXENV-W 三笔〔e03c698f＋513dba97＋4bd9b934，台账 R120〕与 MENU-EV3 三笔〔cdba4aab＋e684273d 等，菜单台账 116〕相继落库，共享 blob 按收班时 HEAD 重建）；Game.dll sha256 `e04d1716…d0c3a` ✓（两探针内置核）；uc_emu32 --selftest 10/10 开工先过。

## 实现范围（纯取证）

- 静态：dump1–9 转录脚本（.local/fxenv-ev3/）→ 每帧体/壳/Move·SetColor 核/记录 ctor/创建体 FUN_6f87a1f0/resize 族（FUN_6f0d3620/0f1be0/0f1b80/0d3560/0de110）/静态析构登记壳 FUN_6f77121f/播种站族/CSplatEmitter ctor FUN_6f87b910/贴花槽分配体 FUN_6f713ca0/销毁核 FUN_6f736910/创建核 FUN_6f76d800/FUN_6f76f020/光照读数三体＋FUN_6f18ea90/6f18e700/属性写核 FUN_6f03afb0＋FUN_6f10e2c0/值求值 FUN_6f10d790 全读。
- 执行台（probe_e0313c_fxenv_ev3_emu.py）：S（RNG 开局＋T3 残留复现）＋fmod thunk 补真语义（弹两参压一参 patch＋site hook 记被除数/算除数）→ F（相位 5）→ U（重生成/UV/抖动三帧 16）→ L（光照＋Q5 8）→ M（壳序 2）＝37/37。
- 静态探针（probe_e0313c_fxenv_ev3_static.py）：函数清单 27＋槽引用普查＋播种站/族清单＋脏位站普查（函数界走查＋栈槽/他类剔除）＋UV 关键字节钉 26＋fmod 三站＋Q5 字节链＋复用表四链钉＝76/76。

## 定谳摘要（详见 e0313.md 增补（FXENV-EV3））

1. **Q2**：开局状态 **{0,0}**——播种站 FUN_6f019200（push 0; mov ecx,0x6fbf16a0; call rng_init；.rdata 0x6f9509c8 CRT 表注册）；EV2 T4 geo.rng-slot-value 门值 {0xee721ed6,0x34708874}＝T3 单台复用残留（emu 复现 18 步末态）；0x6f019203＝播种站立即数位。
2. **Q5**：diff＝**新−旧**（v 指针参；`mov edx,[ebp+8]=&v`＋`push &钳后当前值`→soft_sub）＝A1 七行向量方向正确；EV2 E 节「软减(当前值,v)／旧−新」措辞勘误。
3. **Q3**：光照 A 读式勘误＝**out＝([light+0x398]×T)÷[light+0x39c]**（除数＝遗留 push 字节流）；FUN_6f18e700 槽号＝**edx=8**（push 的 3 不选址）。
4. **Q1**：fmod 相位＝(double)(f32(dt+phase)) mod (double)TexCoordScale→f32（保号可负；==0 清 0、NaN 走 fmod）；UV 内点 v=0.0/1.0 交替、首末列 4 对 (0或1, 0.5) 常量覆写、字=身份序、缓存键=UV cap；**dirty 帧即使缓存命中也重生成 rec 点**；壳逆序遍历；NS×len 噪声幅度经非对角向量确认（EV2 D 节维持）；「先基向量后原地加噪声」结合序钉定；Duration 无逐帧消费维持（读站恰 2 getter）。
5. **Q4**：复用表 [coll+0x14] 存**槽号**；create LIFO 尾弹→FUN_6f7290b0 装填→失败回推返 −1；destroy 无条件压尾（双销别名之源）；完结压下标。EV2 C 节「完结记录指针」措辞勘误候选。

## 未决项（沿留）

- 病态输入（ASL≤0／非有限 len／截断后 n<2）引擎行为未取证（注记二口径不变）。
- E10 差报接收链下游 FUN_6f10e820 未逐；开局 GetTimeOfDayScale 读数（注记二②）未取证（FUN_6f10d790＝JASS VM 求值 FUN_6f108e10 已定位未逐）。
- FUN_6f87a9d0（0x760B 回调对象体，[edi+0x84] 回调＋[edi+0x48] 同偏移脏位）归属未定性（非闪电记录域，普查中剔除）；同族专用 RNG 槽 0x6fbe3f74/3f94/4044/610c/6dc4 的语义归属未逐（仅登记 init 站/种子）。

## 验证结果

- 探针双跑同哈希：emu 37/37 sha256 `48405aa117cecab4fd7f8c2d11af9f437f8e703f0b3c3b23ce366f5206807502`；static 76/76 sha256 `283b08dbadb8a28295f579e3cbd4b87518e784179f5bf9b038d22cbe76a42d38`（--write 双跑逐字节一致）。
- evidence_index_format：隔离树（git archive 4bd9b934＋四 blob 叠置、独立 CARGO_TARGET_DIR、testdata Junction 绝对路径）**5 passed / 0 failed EXIT=0**（首行构建被七窗并发 cargo 关班争用拖慢至约 20 分钟，结论无涉）。
- **全量未跑（多窗口令 2026-12-05）**。零 REA job、零 War3.exe 启动/attach、零 crates/ 行为码、零新 E-ID。
