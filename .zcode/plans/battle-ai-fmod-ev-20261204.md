# 任务记录：FMODEV——FUN_6f053df0 位级复核与 CAgentTimer 分段契约（2026-12-04 纯取证窗，对局线 R93）

## 目标

复核 Game.dll `FUN_6f053df0`（Blizzard 软浮点 `fmod`，E-0250 朝向归一化/E-0328 fmod128/E-0330 AI 线程定时/E-0309 物品定时共用核）的位级行为，交付 AI（U-AIC1）与物品（I24）可共同消费的输入输出契约；判定 R90 沿留的「250.5 mod 120 余量差 12 ulp」来自哪一步软浮点舍入。行为代码由后续写码窗消费，本窗零 `crates/` 改动。

## 证据 ID 与依赖

- 主登记：**E-0330 增补三**（`docs/evidence/e0330.md`，本窗写入）；EVIDENCE 索引 E-0330 行增补列同步。
- 查库复用（只引用不重裁）：E-0250 事实AV（朝向归一化算法级记录＋Q4c 12 点真字节，`e0250j-pathclose-emu.txt` Sec 4c）；E-0253 增补二（软浮点加 0x6f0529d0/减 0x6f0528b0/乘 0x6f0527e0，ABI `f(ecx=&dst, edx=&x, [esp+4]=&y)`，2 万对真字节谱 `e0328-um18-softfloat-vectors.txt`）；e0211n §2（FUN_6f053ff0=表法倒数、表 `0x6f952fc0` 起 1025×u32）；E-0330 增补二（G2/E8/T01–T07）；E-0309 增补五事实五（Arm/Cancel/GetRemaining＋Q5-TMR 真字节组）；E-0328 K-7（SetBlightPoint fmod 128）。
- 二进制哈希核对一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`；Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`。

## 资源 / REA 依赖

- 零 REA job、零新 E-ID、零桥、零 War3.exe 启动/attach、零写内存/注入类探针。
- 取证通道：零桥 capstone 静态钉形＋unicorn `uc_emu32` 真实 Game.dll 字节执行台（`.local/pylib` unicorn 2.1.4，纯静态字节仿真，不触本机原版进程）。

## 产物

- `evidence/parsers/probe_e0330_fmod.py`（sha256 `f17ef27ed4a0956e72ddd5d0d6a52562862ec349342944cb6f6b6c972055f9a0`，`python -I evidence/parsers/probe_e0330_fmod.py [--write]` 可复跑；五节：S 静态钉形／R rcp 模型与原语复确认／V 验收向量谱／D 12ulp 归因／T CAgentTimer 集成）。
- `evidence/summaries/e0330-fmod-vectors.txt`（64/64 PASS；双跑文件同哈希 `3ae192ad267dc1aecbd503dc096b89858b94557e1a19ae64512c5ed48e6e852f`；内容 sha256 `5411873074bffe34a2a1ed0645fa2b014a0368e83cb9c04e06a0231739ad90fa`）。

## 关键结论（详见 e0330.md 增补三）

1. **ABI/算法**：`fmod(out=ecx, x=edx, y=栈参)`＝`soft_mul(frac(soft_mul(x, rcp(|y|))), |y|)`＋单次夹回双臂（r≤0 且 −ay≥r 加 −ay；r>0 且 r≥ay 减 ay）；非零结果符号=x 符号；`|out|<|y|` 严格；零结果恒 +0.0。
2. **12ulp 归因**：rcp(120)=`0x3c088889`（相对差 +5.215e-08）→ 商 `soft_mul(250.5,rcp)`=`0x4005999a`（真商 2.0875）→ frac 精确 → 尾乘=`0x4128000c`。分解（ulp(10.5)=2^-20）：**商偏差 +12.000、尾乘截断 0.000、合计 +12.000**——全部来自商路径（rcp 表插值近似×24 位截断乘），frac/尾乘自身舍入 <1ulp。产品 soft_sub 复算得精确 10.5，缺商偏差项。
3. **CAgentTimer 分段（与余量核分列）**：chunks=`int(dur)`（0x6f052f30 纯位操作截断，无 FPCW 依赖）**idiv 有符号整除** int(120)——E-0309「int(dur)/120」口径精确，E-0330「floor(dur/120.0f)」为正域等价改述（登记勘正候选级）；`[+0x14]`低字总块/`[+0x16]`低字余块；fmod 调用站 `ecx=&dur槽复用、edx=dur_ptr、栈参=&0x6fbb8324`；0.0001f 下界只作用于入队步长（无 dur 钳位）；OnExpire 尾段门 `comiss tail vs 0.0f`（<0→直接 fire 不排余段；≥0→`|=0x10000`+清 bit4+`0x6f043260` 排余段，体内 max(tail,1e-4f)）；**整倍数 tail=+0.0→排 0.0001f 微段后最后一次到期才 fire**（T2 实测钉）；负 dur<−120 域界（idiv 负商→word 0xFFFF 无符号分块路径，T4 实测钉，域外认知）。
4. **向量谱**：72 向量真字节=位级模型 100%；对 IEEE 位型不符 27 例；整倍数 k×120（k=1..500）尾恒 +0.0 精确；`−120/−240→+0.0`（IEEE −0，差异钉证）；`|x/y|≥2^23` 尾塌缩 0（域外）；`x/0→−0.0`；跨探针钉 `100/2π=0x40b81245`、`−7/2π=0xbf378137` 与 e0250j Q4c 同值，E-0328 128 域采样同值。

## 给 AI 窗的替换点（U-AIC1 销案）

- `world_runtime/ai/timer.rs` 现以 `soft_sub(dur − chunks×120)` 复算余量＝`0x41280000`；替换＝按 e0330.md 增补三 §1 模型复算商路径（`soft_mul(frac(soft_mul(dur, rcp(120))), 120)`＋夹回双臂），RECIP_TABLE（1025 项，e0211n §4 已在产品 jass 侧落码）直接复用；验收钉 e0330.md 增补三 §3 核钉向量＋§4 契约 5 条。

## 给物品窗的计时输入输出契约（I24）

- E-0309 增补五事实五的 Arm/Cancel/GetRemaining 契约不变；`tail = fmod(dur, 120.0f)`（0x6f053df0）位型按本核（`Q5-TMR-LONG-250.5` 的 tail 钉值 `0x4128000c` 同源）；GetRemaining 的 `soft_mul(float(rem−1),120)` 不涉及本核；整倍数到期多一段 `1e-4f` 微段是原版行为。

## 可复用范围

- 模型与向量谱适用于一切 0x6f053df0 调用面（E-0250 朝向 y=2π、E-0328 y=128 对齐、E-0330/E-0309 y=120 定时）；域界（NaN/Inf、y=0、|x/y|≥2^23）已单点钉样，域外深谱留待真实消费面。

## 未决项

1. NaN/Inf 输入域未取（合同域为有限正规数；有真实消费面时再钉）。
2. 产品落码（AI 替换点/物品消费）归写码窗，本窗零 `crates/` 改动。
3. rcp 表 1025 项全表转录已在库（e0211n §2 RECIP_TABLE），本班未重复；换版二进制需重钉表哈希。

## 验证结果

- `python -I evidence/parsers/probe_e0330_fmod.py --write`：**64/64 PASS**，双跑同哈希（输出见上文产物哈希）；退出码 0。
- `./war3rs.ps1 test`（powershell 全量，混合在途树）：退出码 **101**——红在 `battle_item_e0309::integration::hero_pickup_drop_aiab_refreshes_attrs_and_derived`（37 passed/1 failed，该测试件属他窗 item2-w 在途改动，cargo 首红即停，evidence_index_format 件未及执行）；已跑 28 个件全绿。
- 定向 `cargo test -p war3 --test evidence_index_format`：**5/5 PASS，退出码 0**（读工作树 EVIDENCE.md，含本窗 E-0330 行与他窗在途行，全部合规）。日志 `.local/test-fmodev-20261204.log`、`.local/test-fmt-fmodev.log`。
- 文件面：`docs/evidence/e0330.md`（增补三，71 行插入，纯 LF 对齐 HEAD）、`docs/EVIDENCE.md`（仅 E-0330 行增补列）、`docs/TRACKS.md`（仅 TR-BATTLE 己句）、`.zcode/plans/battle-parity-ledger.md`（R93 节）、本记录、`evidence/parsers/probe_e0330_fmod.py`、`evidence/summaries/e0330-fmod-vectors.txt`。工作树他窗在途（model3d 族）未触碰。

## 收尾补记（提交态事实）

- 提交两笔：`67ac4014`（本窗七文件）＋`cf1f4803`（E-0229 行误回滚修复，1 行）。
- **事故与修复**：`67ac4014` 的 EVIDENCE.md blob 构造于 menu 窗 `6202978b` 落库**之前**（旧基点 ae048c23），把该窗 E-0229 行的开发列/增补列增量（面2⑤⑧消费）回滚；行尾守卫只拦混合行尾（拦下了 TRACKS），未拦基点陈旧。`cf1f4803` 按父版逐行恢复，核毕=cf1f4803 的 EVIDENCE.md 对 `6202978b` 唯一分歧行=360（E-0330 本窗 token），E-0229 行=父版逐字节一致，其余 387 行零触碰。台账/TRACKS 两 blob 因行尾守卫返工重建于新基点，事后逐行核对零回滚。
- 过程教训（已记多窗工具链账本）：blob 构造与 update-ref 之间他窗可落库——**提交前必须以当时 HEAD 重建 blob**，行尾守卫不兜底基点陈旧。
- 工作树他窗在途（item2-w 物品族/remain7-w/menuflow/model3d 族等）全程零触碰；sentinel 收尾 clean。
