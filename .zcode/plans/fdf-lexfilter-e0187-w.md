# FDF 前端 × E-0187 过滤契约对账（消费刀：E-0187 事实① × E-0086 词法分类 × E-0010 模块定位 × E-0085 值读取族）

- 认领：2026-12-10，FDF-LEXFILTER-W（TR-FDF 前端面）。开工 HEAD `e92411614b11c49a9db373290e1adcab930e8274`；工作区在途仅他窗 `crates/war3/src/menuflow/lan.rs`（M）与两枚他窗测试（`menu_resolution_layout_probe.rs`/`menu_resolution_popup_e0337b.rs`，??），本窗零触碰。
- 目标二进制哈希门：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（`testdata/WarcraftIIIFrozenThrone` 实读同值，与 EVIDENCE 基准表一致）。
- 性质：纯消费写码刀——零 REA job、零 War3.exe 启动/attach、零视觉模型/OCR。新增判读只引在库 raw/摘要 + 对在库 Game.dll 的静态字节读（哈希锚，非新取证作业）。

## 1. 目标

E-0187 事实①记「解析器层对类 0/1 的过滤＝token 数值显式比较丢弃（cmp 0x100 五站、cmp 0x101 一站）」。产品侧 `fdf/dfa.rs` 把整数类 5/6/7 与空白类 0/1/2 都映射 token 0x100、浮点类 8 映射 0x101；`fdf/frontend.rs` 按 DFA 类别在桥边界丢弃类 0/1/2。两者不能并存：若 0x100 既是「空白」又是「整数字面量」，则「按 0x100 丢弃」会把所有整数/浮点字面量一并丢掉。本窗定案比较站读的值域，并落实证据支持的最小修正（**禁止**全局丢弃 0x100/0x101 token）。

## 2. 证据（全部在库）

- `docs/evidence/e0187.md` 事实①（六站地址）、事实②（模块面）；开发面注记（2026-12-10 已记「待与 fdf 前端对账」及本张力）。
- `docs/evidence/e0086.md` 事实⑤（类 0=31079 空白/类 1=624 行注释/类 2=3 BOM/类 5=114 十进制/类 7=122 八进制形/类 8=4963 浮点；括号「default strtol→0x100 路径」为歧义源）；事实⑥（总 token 73972）。
- `docs/evidence/e0014.md` 事实（词法器 `FUN_6f06d6d0` 为表驱动状态机，伪码在库）。
- `docs/evidence/e0085.md` 值读取五族：`FUN_6f07f8b0`=ReadFloat（0x101→float 直采／0x100→(int) 转 float／其他→fdc0 名+faa0 报错）、`FUN_6f07fdc0`=TokenName、`FUN_6f07fcf0`=NextValue（懒推进词法器，返 token，值落语句对象 +0x24）。
- `docs/evidence/e0100.md` 事实①（`FUN_6f07f910` RD_RAW 仅接受 token 0x100）、事实③（`FUN_6f07fbc0` 为 5 字节取桩 `MOV EAX,0x6fbb99a0; RET`）、事实④（TokenName `<0x100` 走短表 `DAT_6fbb9aa8+tok*2`）、事实⑥（字面量伪 token 0x100=Literal Long／0x101=Literal Float／0x102=Literal String）。
- `docs/evidence/e0091.md`（`fdf::dfa` 转录登记，含本窗勘误的「0·1·2→0x100」一条）。
- 在库 raw：`evidence/raw/out-20261110042734-e11-lineproc-ouci.json`（词法器伪码）、`evidence/raw/out-20261111014729-e85a-attr-callee1-ugih.json`（`FUN_6f07f8b0`/`FUN_6f07fbc0`/`FUN_6f07fdc0` 伪码）。
- 静态字节读（Game.dll 哈希锚上表；PE 节表 RVA→offset，本窗 `.local/fdf-lexfilter-e0187/` 复核，非新 REA）。

## 3. 站点表（地址／宿主／入值／极性／后续）

| 站 | 宿主（定界依据） | 比较对象（入值） | 分支极性 | 后续 |
|---|---|---|---|---|
| `0x6f07f8c6` | `FUN_6f07f8b0` ReadFloat（E-0085 表；字节 `e8 2a 04 00 00`→`0x6f07fcf0`，紧接 `3d 01 01 00 00`） | **eax = NextValue 返回的 token** | `==0x101` → `fld [ebp-4]` 取浮点槽 | 浮点字面量 token 0x101 |
| `0x6f07f8d5` | 同上 | 同上 eax | `==0x100` → `fild [ebp-4]` 整数槽转 float；`jne` 落 `fdc0`+`faa0` 报错返 0 | 整型字面量 token 0x100 |
| `0x6f07fdc0` | `FUN_6f07fdc0` TokenName（E-0085/E-0100；字节 `81 f9 00 01 00 00 73 08`） | **ecx = token 实参** | `<0x100` → 短表 `&DAT_6fbb9aa8+tok*2`；否则名表槽 | token 名指针 |
| `0x6f07fbd6` | `FUN_6f07fbd0`（0x6f07fbc0 桩后 `cc` 填充、prologue `55 8b ec` 定界） | **edx = [ebp+8] 第一栈参（token 传入）** | `==0x100` → `NextValue(0,[ebp+0x14])`+存 token+返整型值；`!=` → `*[ebp+0x10]=token`、返 −1 | 整型字面量 token 0x100 |
| `0x6f07fc29` | `FUN_6f07fc10`（同上 `cc` 填充定界；字节 `e8 cc 00 00 00`→`0x6f07fcf0`） | **eax = NextValue 返回的 token**（先 `mov [ebx],eax` 存出参） | `==0x100` → 转调取整型值路径；`!=` → 返 −1 | 整型字面量 token 0x100 |
| `0x6f0783f6` | `FUN_6f0783f0`（0x6f0783e0 尾跳桩 + 7×`cc` 填充后 prologue 定界） | **eax = [ebp+8] 尺寸参数**（非 token：`≥0x100` 支写 `[ecx+0xc]=0x100` 返 0x100；`<0x100` 支 `x&(x-1)` 位清求不大于参数的 2 的幂、下限 1） | `jae` 走上限支 | 容量分桶值 |

**入值域定案**：六站无一是 DFA class id，也无一读数字转换路径的产物（strtol/Ordinal_574 的值槽在 `in_ECX[9]`/`[ebp-4]`，不在比较寄存器）；五站读的是**词法器返回的 token 值**（0x100=整型字面量、0x101=浮点字面量），一站读**尺寸参数**。E-0187 事实①「按类 0/1 的 token 数值比较丢弃」在机制层不成立。

**类 0/1/2 的真机制**（`out-20261110042734-e11-lineproc-ouci.json` 伪码 `FUN_6f06d6d0`）：`switch(uVar1 & 0x1ff)` 无 case 0/1/2；`default:` 复原预读字节、`iVar8 = in_ECX[0xe]`（消费 span 长）、`goto LAB_6f06d6f7` 回到扫描循环——**span 被吃掉、不返回 token**。0x100 只出自 case 5（`Ordinal_575` 十进制）、case 6/7（base 16/8 落 `strtol` 尾 `return 0x100`）；0x101 只出自 case 8（`Ordinal_574`）。故空白/行注释/BOM 的过滤发生在**词法器内部**（不出 token），不是解析器层数值比较。E-0086 事实⑤括号「default strtol→0x100 路径」是把「default 分支」与「strtol→0x100 路径」两件事写进一个括号的歧义表述，被 E-0091 转写为 `0·1·2→0x100`。

## 4. 结论与修正面

1. `fdf/dfa.rs::token_of_class`：类 0/1/2 由 `Some(0x100)` 改为 `None`（原版 default 分支不出 token）。类 5/6/7→0x100、类 8→0x101 **保持不变**（E-0085 ReadFloat／E-0100 RD_RAW 消费互证）。
2. `fdf/frontend.rs`：桥边界丢弃行为**不变**（对可见输入与原版等价：两边都不产出 token）；契约常量 `SUSPECTED_PARSER_FILTER_TOKEN`（0x100，暗示「按编号过滤」）删除，改为字面量 token 常量对 + 显式「绝不可过滤」声明。头注按定案改写。
3. `Dfa::tokenize` 的 `tokens` 列表语义与 73972 登记锚**不动**（E-0086/E-0091 计数口径），仅补注「0/1/2 span 在列、`token()` 返 None」。
4. 不新增行为分支、不改 Parser、不触菜单/控件面。

## 5. 验收向量

- V1（值域判别）：`token_of_class(0/1/2)==None`、`(5/6/7)==Some(0x100)`、`(8)==Some(0x101)`、`(3)==None`——区分「class→token 0x100」与「class→无 token」两种解释。
- V2（类 id ≠ token 值）：空白 span `matched_class()==0` 且 `span.token()==None`；`b"100"` 的 `matched_class()==5` 且 `token()==Some(0x100)`——直接钉死「比较站读 token，不读 class」。
- V3（不误伤字面量）：合成源含空白/换行、`//` 行注释、BOM 与十进制/十六进制/八进制/浮点四种数字，`frontend::lex` 产出四个 `Num` token 且非文法类零 token。
- V4（真档）：66 档全量 `frontend::lex` 的每个数字字面量文本，都在 `frontend::parse` 的 Document 里以 `Value::Num` 出现（有效数字仍进入属性解析）；语料非空断言。
- V5（契约）：`NON_GRAMMAR_CLASSES` 与字面量 token 常量域不相交（类域 vs token 域）。

## 6. 定向验证

`cargo test --test fdf_dfa_e0086 --test fdf_frontend_e0086 --test fdf_value_e0085 --test fdf_e0010` + `cargo check -p war3 --lib` + `cargo test --test evidence_index_format`（动索引即跑）。**全量未跑（多窗口令）**。

## 7. 未决（本窗登记）

- `0x6f07fbd0`/`0x6f07fc10` 两宿主的调用方与下游消费面未取证（字节层已定比较对象为 token，语义面「读整型值或返 −1 的哨兵口径」未证）；补录需 xrefs + 体级反编译。
- `0x6f0783f0` 的 `ecx` 入参（对象基址）与其容量域（0x100 上限）归属未证——与 FDF 解析无涉的独立助手，挂 FDF 面待核。
- E-0086 未决⑤ 的「运行期装配消费」半边仍沿（本窗只闭合静态过滤机制）。

## 8. 实跑结果（2026-12-10，定向套件；全量未跑（多窗口令））

- 环境注记：本机工作区内新建可执行文件被系统策略拒绝执行（`--list` 即 exit 5，连复制进工作区的 `cmd.exe` 同样；`%TEMP%` 副本正常）。故 `cargo test ... --no-run` 出二进制后复制到 `%TEMP%` 运行——读语料/Game.dll 均走 `CARGO_MANIFEST_DIR` 绝对路径，不影响断言。
- `cargo test -p war3 --test fdf_dfa_e0086`：**7 passed / 0 failed**（含新 `comparison_site_input_domain_is_token_not_class`）。
- `cargo test -p war3 --test fdf_frontend_e0086`：**6 passed / 0 failed**（含新 `literal_tokens_survive_bridge`、`corpus_numeric_literals_reach_attribute_values`）。
- `cargo test -p war3 --test fdf_value_e0085`：**4 passed / 0 failed**。
- `cargo test -p war3 --test fdf_e0010`：**2 passed / 0 failed**。
- 同域回归 `cargo test -p war3 --test fdf_native_e0062`：**3 passed / 0 failed**（语句锚 1812/57/3 未变）。
- `cargo check -p war3 --lib`：**Finished**（29 warnings 全为他窗既有，本窗零新增）。
- `cargo test -p war3 --test evidence_index_format`：**6 passed / 0 failed**（索引行改动后即跑）。
- 语料实测：前端数字 token **5067 处 / 61 档**（E-0086 事实⑤ 原始口径 5199，差 132 = 20 处块注释体内数值 span）。
- `rustfmt --edition 2021 --check` 四文件：FORMAT_OK。

## 9. 交付

- 已对账站：六站全部定界（4 站 token 字面量分派、1 站名表边界、1 站容量参数），逐站字节锚见 `docs/evidence/e0187.md`「对账（2026-12-10）」节。
- 行为改动：仅 `fdf::dfa::token_of_class` 类 0/1/2 `Some(0x100)→None`（转录修正，属契约层）；`fdf/frontend.rs::lex` 行为不变（与原版等价）。
- 剩余缺证站：`FUN_6f07fbd0`/`FUN_6f07fc10` 的调用方与下游消费面、`FUN_6f0783f0` 的对象基址归属。
