# 对局取证窗 R32：攻击域 E-0257 增补六——四虚槽目标体全链/门宿主被调七件/unit 域写站/余量十六件（2026-11-25）

## 目标

- R31 收刀「下一刀=取证班」的执行窗：把 R28–R31 攒下的无体被调和写站一次铺满（任务书必取五面 A–E+有余量件），登记为 E-0257 增补六。纯取证零码。
- 产出：e0257.md 增补六（含「落码契约 C1..C6」）+ evidence/summaries/e0257r32-atk-ev.txt + EVIDENCE/TRACKS 同步 + 台账 R32 节。

## 证据 ID 与依赖

| 面 | 证据 | 锚 |
|---|---|---|
| A 四虚槽目标体 | E-0257 增补六 | e0257p #1..#5 + e0257u #2..#4 + a6m9 vtable dump（登记） |
| B 发布体 asm 核 | 同上 | e0257p #10 |
| C 6f1b9690 asm | 同上 | e0257p #11 |
| D 门宿主被调七件 | 同上 | e0257q #1..#7 + xrefs 四件 |
| E unit 域写站/槽体 | 同上 | e0257r（位组装 asm+search+vtable 槽段）+ e0257v（四槽体+6f327020+表名串+resolve 12 站） |
| 余量十六件 | 同上 | e0257s/t/u/v |
| 前置引用 | E-0257 增补五（e0257k raw）、消费注记五..七、E-0240（stat 读核/ReceiveDamage）、E-0250（OrderTypeReg 单例）、E-0239（'aga+' 根通配）、E-0265（CUnit vtable 0x6fa4a704/FUN_6f66c930）、e0265「FUN_6f656da0 死亡处理器」 | 库内互证不重证 |

目标哈希：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（开工复核吻合；七 raw subject.digest 同值）。

## job/raw（evidence/jobs/job-e0257p..v + evidence/raw 同名）

| job | raw | sha256 | 内容 |
|---|---|---|---|
| e0257p-atk-vt-targets | out-20261125030220-…-e46h | d272059abd03680b… | A 四体伪码+asm、Evasion 四槽 asm、6f3ff2e0 asm、6f1b9690 asm（12 调） |
| e0257q-atk-dcallees | out-20261125030255-…-k4o9 | c802a1c6e2417c0c… | D 七件伪码+asm、四宿主 xrefs（15 调） |
| e0257r-atk-writers | out-20261125030329-…-ymm8 | 86e3c4cd9502bedf… | 位组装 asm、search_bytes 四 pattern、CUnit/CWidget vtable 槽段（8 调） |
| e0257s-atk-surplus1 | out-20261125030359-…-cd9y | c08bb9fafb7ff545… | 66edb0 链四件+88b0 两表+惰建+67ef60 伪码+asm（10 调） |
| e0257t-atk-surplus2 | out-20261125030424-…-ie08 | 69ea5800339b7e1a… | R27 余五件+6fbd110 伪码+五件 asm（7 调） |
| e0257u-atk-tail-targets | out-20261125031821-…-p9yj | 249aecae743601a5… | 6f3256c0/670/6f0 三体伪码+asm、回退名串三读（8 调） |
| e0257v-atk-writers2 | out-20261125033759-…-oem9 | e0678b41ac569ecc… | 四槽体伪码+asm、6f327020 伪码+asm、表名串三读、写站宿主 resolve 12 站（21 调） |

共享桥：node 26348 沿用，七 job 串行零 isError 零切目标；每 job 带 open_binary 头（game127.snapshot+ghidra）。A 面第一步（在库登记）：vtable dump=`evidence/raw/out-20261117063549-r2-atk-f-vtdump-asm-a6m9.json`（sha256 `1a1892990b9329e4…`）——四槽值与消费注记六勘误②一致。

## 关键定谳（详见 e0257.md 增补六与 summaries）

- **A**：vt+0x2d0=`this[0xe8+idx*4]`（attacktype，裸 RET）；vt+0x2cc=尾跳 6f3256c0（"rangeMissileHoming" 查表 arr[min(idx,count−1)]，RET 0）；vt+0x2c4/0x2c8=出参区写（"rangeMissileArc"/"rangeMissileSpeed"，RET 0x4）。**发布体 6 参={owner,owner,B1,A1,r2,r1}，RET 0x18 清 6 参——R31「清 5 参/r1 不驻栈」两处翻案**；r1=幽灵参全程路过。6f327020 无栈参/RET 0=栈平衡唯一自洽解（tailsim_r32.py 扫描；体级 asm 沿留）。
- **B**：6f3ff2e0 逐句核对通过；RET 0x18=清 6 参；param_2 栈槽复用作 vt+0x1c 输出缓冲。
- **C**：6f1b9690=RET 0x4；旧==新短路；DEC 支死码=结构性（R31 判读成立）。
- **D**：'item'/'AInv' 两常量体；**6f46f440 勘正=FindAbility**（快表五槽+链遍历）；两检查=单例 stat(+0x38/+0x78) 位测试对；6f52b590=容器含 item；6f02fbf0=is-derived（'aga+' 根通配）；0xa9/0xaa 域语义=判读候选（行为面维持 R30）。
- **E**：位组装 asm 全式（[+0x33] ≤'Z' 两支/[+0x248] 低字节 bit5·3·7/[+0x24c] 整字）；CUnit vt+0x114=`[+0x24c]` 直读、vt+0x13c=bit8（两支汇同）；CWidget 同槽=恒 0/零值谓词；写站 152 站候选、CUnit 核区 9 宿主（初始化器/死亡处理器互证）；低段位生产链=写站+FUN_6f6693e0。
- **余量**：66edb0 链/88b0 两表/惰建/67ef60/R27 余六件全取；6f6bd110 伪码全谱（asm 沿留）；vt+0xe4=附件高度槽；6f671a50=低段施加族 0xb..0x1a。

## 未决项（沿留）

1. 6f327020/6f322c30 体级 asm（RET 0 判读=平衡推导）；FUN_6f17a710 哈希核与 DAT_6fbe6130/6158 表基身份。
2. 写站 152 站逐体域语义（噪声甄别）。
3. 0xa9/0xaa 码级语义；FUN_6f6bd110 asm；CWidget vt+0x13c 谓词（vt+0x12c）语义。
4. 四宿主上层函数级 resolve（站级 xrefs 在档）。
5. FUN_6f02a380 键名（R27 沿留③承袭，未投）。
6. 余量未投面：0x6fbe4238 位号语义（两检查 bit 参数）；'lga+' 对象域语义（域级）。

## 验证结果

- 零 crates/ 改动（红线遵守）；不改既有 oracle 常量。
- `./war3rs.ps1 test -Suite evidence_index_format`（或定向 cargo test）**5/5 绿**——EVIDENCE/TRACKS 索引纪律回归（本窗唯一全量门要求）。
- 栈对位双源：tailsim_r32.py（n 扫描唯一解）+ vtable 双 dump（a6m9+本班 read_bytes）。
- 工具与输出=`.local/r32-atk-ev-20261125/`（extract.py/vtable_a6m9.py/vtslots.py/tailsim_r32.py+各面提取件）。

## 实录（坑与解法）

1. **共享文件提交纪律**：EVIDENCE.md 编辑前 `window_stage.py sentinel --fix`（clean）；工作树含他窗在途取证件（e0303a/b/c 批）不碰不提交。
2. **heredoc 截断复发**（R31 实录③同坑）：e0257.md 增补六 heredoc 被 shell 截断（停在事实E 中段）——Edit 工具续写补齐；`cut -c` 截多字节字符=显示伪乱（用 Read 验证文件本体完好）。教训：**长文档一律 Write/Edit 直写**。
3. **手工栈推演四轮三错**：公共尾驻栈字对位手工推演连续得出三个不同结果（Σ 方程三版）——按 R29 纪律上机械模拟器（指令级来源标记+RET n 扫描）一次定谳。教训重申：**涉及栈/寄存器演变的判读一律机械直跑，不手算**。
4. **e0257k 摘要漏记一条指令**：公共尾 `0x6f3f6d03 PUSH EAX`（r2 上栈）在 R28 摘要 §二判读中缺席——是 R29「{this,r2} 压栈」误判的源头之一。**消费摘要判读时须回 raw asm 逐条核对**（R30 教训再现）。
5. **Ghidra 伪码渲染隐参**：6f1c4fe0/6f1ccfd0 伪码无 ECX 读（asm 铁证 RET 0x8 无 ECX 参）；6f3256c0 伪码 `FUN_6f327020()` 无参形掩盖 EDX 名串/ECX 对象双寄存器参——E-0251 教训（Ghidra 渲染 ECX 不可见）本班三现。
6. **他窗并行**：e0303 取证窗同日同桥投递（job/raw 时间戳交错 03:02..03:50）——共享桥串行无冲突；本窗提交按文件清单精确圈定，e0303 件不入。
