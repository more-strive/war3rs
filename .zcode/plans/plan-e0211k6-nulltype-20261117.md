# 任务档：E-0211 增补K⑥ NodeNull 语境型注入方（取证窗，2026-11-17）

## 目标

闭合 E-0211 增补K⑥「NodeNull 语境型注入方（+0x10 写点）」，使写码窗有依据修复 Booty Bay main 在 `ForceEnumPlayers(ALL_PLAYERS, null)` 的 0x13 压栈门返回码 6 停点。不修编译器、不放宽 VM 有效性检查（本窗零 src/tests 改动——已达成）。

## 复核（开工）

- 停点未变化：`script_runtime/tick_exec.rs:98-99` 注记 K⑥ 未决；`script_runtime/compiler.rs:1035` null 字面量发射 `OP_LITERAL, r, 0, 0, 0`（型 0）→ `stream_vm.rs:1114` 0x13 门 `kind==0` 拒→码 6。`tests/world_entry_script_e0231.rs` needle `code=6 ret=-` 与 e0245 §118 一致。
- 查库命中（不重取）：K 摘要 `evidence/summaries/e0211k-compilerchain.txt`（发射序/NodeNull FUN_6f7e9b80 锚）、K raw（构造器 42 体/发射体 28 体）、J3 摘要行 108/126（槽型码域/0x11 kind==2 重铸）、L 摘要（压栈原语）、N 摘要（vtable 区直读）、e0245 §69/74/118（ForceEnumPlayers 契约/停点归因）、raw j-e（解释器全文）/j-f（门体 FUN_6f7f30c0/提交 FUN_6f7ec660/弹 FUN_6f7f2f60/编组 FUN_6f7ef590）。

## 本窗新取证（3 job 5 调用零 isError；共享热桥 driver 24588）

- job-e0211k6-a-checks（14 检查体批+vtable 直读×2）→ raw 297fedbd…；job-e0211k6-b-checks2（6 体）→ raw 62094d84…；job-e0211k6-c-chain（4 体）→ raw 5a18a002…（哈希与 evidence_id 见摘要 §0）。
- 零桥 PE 直读一处：NodeType 构造器字节→NodeType::vftable=0x6fa63cf0→check=FUN_6f7f8fe0（恒 0）。

## 定谳（全链）

1. **语境型注入方=FUN_6f7eb970（NodeCall 检查体 vt+4@0x6fa63cdc）**：逐参 `null(+0x10==2)→+0x10=形参型、+0x14=形参父链`；int←real 插 NodeCast（FUN_6f7eb3d0）；型失配→0x23/计数失配→0x24。
2. 构造器基值 2（FUN_6f7f47a0）；检查体恒 0（FUN_6f7f8e50）；发射器读 `+0x10` 字节为 0x0c 的 b（FUN_6f7e9b80）——注入直接成槽型；非 call 语境零注入（Set 检查尾 FUN_6f7ebc30 赋值矩阵只验不改）。
3. 型 id 域全谱：{2=null,3=code,4=int,5=real,6=string,7=handle 族（派生型经 +0x14 链，归约 0x5d 直证）,8=bool}+数组=基+5。
4. VM：槽 0x28B；+0x1c 型域/+0x18 提交域（FUN_6f7ec660 快照）/+0x20 值；0x13 门=提交域 0→码 6；**null 槽 {2,2,0} 过门**；编组 'C'↔3 配对否则传 0/'H' 透传/'S' 解引零硬错；比较 default 值等。
5. 消费契约：**唯一必改=compiler.rs null 发射 b:0→2**；stream_vm 0x0c/0x13、tick_exec ForceEnumPlayers null 免疫均零改（已引擎同形）；用例 u1..u4 见摘要 §6。

## 未决项（登记于摘要 §7 与 e0211.md 增补K⑥）

K⑥-①..⑧：0x23/0x24 文案↔行为张力（勘误候选）、NodeCast in_ECX 归属、FUN_6f7e87b0/提交值生命周期钩体、0x2b guard 语义、数组 id 逐臂、slot_kind::HANDLE=2 命名勘误候选、引擎注入 id vs 本侧恒 2 有意偏差、null code 经 FUN_6f7ece50(0) 新注册语义。

## 实现范围

零 src/tests 行为改动。产物=任务档+evidence/jobs/raw/summaries 自有前缀（e0211k6）+docs/evidence/e0211.md 增补K⑥节+docs/EVIDENCE.md 索引行增补列追加。

## 验证结果（实际输出）

- `CARGO_TARGET_DIR=… cargo test -p war3 --test evidence_index_format`（冻结树 HEAD 8496d2ea+本窗文件单变量；主树 game_client 在途红归他窗不代修）：**5 passed; 0 failed**。
- 共享 tree 状态：工作树仅新增本窗自有文件+两文档编辑；EVIDENCE.md 行编辑初版误落日期列，当轮已纠正为增补列（col6），测试复验过。

## 未闭合边界声明

引擎编译期注入使 call 实参 null 发射形参 id（7/3/…），本侧最小契约恒发 2——门/编组/比较/0x11 重铸四消费路径逐条等价（论证在摘要 §5①/§7⑦），非逐字节发射对等；八项未决如实登记。
