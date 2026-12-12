# BRIDGE-FIX-W3：bridge 测试期望同步窗（12dc7972 串堆迁 core 同源继承红第三棒清算）2026-12-12

## 目标

CAM-CONSOLE（e9df2f93）班中登记移交欠账清算：12dc7972（串堆迁 core＋NativeBridge intern_string/runtime_string_text 桥面扩形）同源继承红两套件期望同步＝`jass_vm_exec_e0211`／`variable_events_e0242`（编译红——`VmSession.strings` 字段已卸＋trait 两必选法未实现）。基线同步性质窗：零新 REA job、零新 E-ID、零产品行为改动（只动测试期望/宿主形与注记）；BRIDGE-FIX-W（首棒，.zcode/plans/bridge-fix-w-20261212.md 现读为准）配方沿用。

## 开工对账

- 动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 哨兵 clean（开工 HEAD e9df2f93；班中并行窗落库 ab359d98 WSIM-W15 R269——其账目 objdb/unit_attrs/docs 台账系与本窗触及面零交集；另有他窗在途 M 件 script_runtime/compiler 系四件〔compiler.rs/expr.rs/lexer.rs/stmt.rs，20:28:08〕零触碰零卷入）。
- `git log 12dc7972..HEAD` 对两测试文件零触碰＝欠账未被任何后继窗处置（两文件末次触碰均在 12dc7972 之前的 bf4e2b4e/570b12d8/941bb0f0 系）＝顺延认领成立。
- ORDER-CONST-W db2f519a 单源化间接影响面核对＝formation_band/spell orders 常量 join 零值变（commit 自证「所有常量值面全等」）＋battle_spell 系两套件实跑全绿（读数见验证节）＝间接面零漂移。

## 逐红清单与同步依据（修复前实跑红读数＝编译红，`.local/bridge-fix-w3-build-red.log`）

红型＝**编译红**（非断言红）：`cargo test --no-run` 两目标共 6 error：

**variable_events_e0242.rs（5 error）**：
1. E0046 L106：`impl NativeBridge for VarEventBridge` 缺 `intern_string`／`runtime_string_text` 两必选法（12dc7972 trait 扩形）。
   同步＝VarEventBridge 增 `strings: StringHeap` 字段（堆宿主随桥——产品 TickExecCore 同形）＋两法实现 `self.strings.intern/get`（产品 `tick_exec/native.rs:133-137` 逐句同形）；ctor 随增。依据＝12dc7972 stream_vm.rs trait 文档「堆宿主=TickExecCore（引擎=进程级 CStringManager 单例 DAT_6fbb8748 同形）＋两必选法」。
2. E0560 L183／E0026 L188（run_fn）：`VmSession` 构造/解构含已卸 `strings` 字段。
   同步＝构造卸 `strings:` 行、解构改 `let VmSession { globals, .. }`、restore 卸 `self.strings`（globals take/restore 分域形保留）。依据＝12dc7972 `VmSession { globals, bridge }` 现形＋结构文档「运行期串堆=core 域，经桥达」。
3. E0560 L202／E0026 L211（run_entry）：同上第二站。
   同步同 2。
4. 附带注记面：`symbols` 字段 doc「运行期串堆域桥不可见=U-VE-3」改「varName 不承运行期串域=U-VE-3」（12dc7972 后堆已桥可见；U-VE-3 守卫 L133 `assert!(var_id < RUNTIME_STRING_BASE)` 语义不变维持）。
5. 文件内 `StringHeap` 导入保留（桥字段续用）；零断言期望改动（全文件无堆域内容断言站——grep 定谳 L30-214 全站点为构造/解构/restore 面）。

**jass_vm_exec_e0211.rs（1 error＋1 隐性运行红）**：
6. E0609 L508：`session.strings.get(...)` 字段读（parity_with_lib_stream_vm 尾断言）。
   同步＝新增测试侧最小堆桥 `HeapBridge { strings: StringHeap }`（NativeBridge 实现：info 空＝程序零 native 面；call 零槽；intern/get 两法=产品 TickExecCore 同形）＋lib 侧会话 `VmSession::with_bridge(&mut bridge)`＋尾断言改经 `bridge.strings.get(label_id)` 读（label_id 先取、`drop(session)` 释放桥借用后读）。依据＝12dc7972 拼接 0x20 臂（stream_vm.rs:965）`bridge.intern_string` 且无桥=结构化拒「串拼接臂（无执行会话）」（stream_vm.rs:959-963）——**隐性运行红**：原测试 lib 侧为无桥会话（注释「程序零 native 面」故无桥），编译修复后 spin 的 `label+"x"` 拼接必结构化拒＝`result.expect("lib vm err")` panic；同步须带桥而非仅删字段读。对拍语义保全＝串拼接仍双侧对拍（domain 堆 vs HeapBridge 堆，同内容同 id 0x70000000），全局槽值对拍（label slot==0x70000000 两侧全等）不变。
7. 文件内 L400 `assert!(id >= RUNTIME_STRING_BASE)`（deterministic_double_run）＝既有期望已合新契约零改动；L309/345 I2S 结构化拒＝域侧孪生 vm_exec.rs 面（12dc7972 未触该文件——`git show --stat` 定谳）零改动。

## ⑤ 产品真 bug 裁定

零。两红均为 12dc7972 桥面扩形的测试宿主形漂移（编译红＋拼接臂无桥结构化拒=产品契约行为非缺陷——产品 TickExecCore 恒带堆桥）。

## ④ 注释残迹只读核验（零触碰）

`attack_chain.rs` `OrderControlUnsupported::Stop` doc 现文仍为「stop（0xd0005 引擎特殊值——攻击域取消语义未证）」＝**未清**（db2f519a 明文移交「归攻击域窗」，其窗未处置；0xd0005 经 R257 注册表勘正实为 BUILTIN_ACCEPT 域）。本窗登记维持移交：归攻击域窗，零触碰。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 修复前红读数：两目标编译红 6 error（E0046×1/E0560×2/E0026×3/E0609×1，run log `.local/bridge-fix-w3-build-red.log`）。
- 同步后：`jass_vm_exec_e0211` **7/7 EXIT=0**（`.local/bridge-fix-w3-run-jass.log`）；`variable_events_e0242` **4/4 EXIT=0**（`.local/bridge-fix-w3-run-varev.log`）。测试执行通道＝`cargo test --no-run`→拷用户 Temp 执行（`.local/run_test_temp.sh` 配方）。
- 同域回归：`battle_misc_ui_flow_e0328_bridge` **14/14**（零回归——首棒基线 14/14 维持）＋`battle_spell_e0310` **8/8**＋`battle_spell_closure_e0310` **10/10**（db2f519a 常量单源化间接面零漂移实证；`.local/bridge-fix-w3-reg-*.log` 三件）。
- `cargo check -p war3 --lib` EXIT=0。
- rustfmt 触及两件二跑收敛幂等（FMT-OK＋FMT-IDEMPOTENT）。
- 行尾守恒：两触及件 i/lf w/lf（jass 件盘面 autocrlf 检出 CRLF 形经编辑归 LF＝blob 真身 LF 不变；diff 69+/35− 无整文件行尾翻动）；任务记录新件纯 LF。
- 树态注记（如实）：绿读数构建于他窗在途 compiler 系 M 件（20:28:08）之上（我测试 exe 20:28:25 链入其态，编译零冲突、测试全绿）；ab359d98 WSIM-W15 落库与本窗触及面零交集。绿读数为共享树现态实跑非净 HEAD 态（多窗口令下共享 target 口径）。
- 基准哈希动前 sha256sum 实跑一致（见开工对账）。

## 账目

- `crates/war3/tests/jass_vm_exec_e0211.rs`（+52/−13 含 HeapBridge 新段＋rustfmt 归位）。
- `crates/war3/tests/variable_events_e0242.rs`（+35/−17 含桥两法＋TestCtx 卸字段）。
- `.zcode/plans/bridge-fix-w3-20261212.md`（本件，新件 LF）。
- 零 `crates/war3/src/` 触碰、零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- EVIDENCE.md／TRACKS.md 索引 token 归收班窗（BRIDGE-FIX-W 先例）；tr-battle 台账行零触碰（本窗非台账认领窗）。
- 他窗在途件零触碰零卷入：script_runtime/compiler 系四 M 件（compiler 域窗）、evidence/ ev17 系未跟踪件（取证窗）、cam-finish-brief 未跟踪件。
- 构建日志与运行读数留 `.local/bridge-fix-w3-*.log` 不入仓。

## 未决移交

1. `attack_chain.rs:137` 注释「stop（0xd0005）」张力＝归攻击域窗（本窗只读核验未清维持移交；ORDER-CONST-W db2f519a 原移交对象）。
2. BRIDGE-FIX-W 系前棒遗留现状（现读 1eb2fcc2 W2 提交定谳）：`battle_cache_hashtable_e0319`／`native_coverage_audit_e0211` 期望同步与 `misc_ui_flow_natives/mod.rs` 头注／`hero_natives.rs:91` 两处 src 注释残迹＝**W2 已清**零欠；W2 自身移交接转＝hero_natives GetHeroProperName 串返回域未随七族迁移核证（其域窗）＋gameclient-string-heap 窗遗留沿留原样（GetPlayerName 读侧链尾调体未逐等）。
3. 他窗在途 compiler 系 M 件落库后本两套件是否续绿＝其域窗落库时自验（本窗绿读数已含其 20:28 态实证零冲突）。
