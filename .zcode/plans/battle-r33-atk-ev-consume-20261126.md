# battle R33 攻击域增补六消费刀（2026-11-26，W2 纯消费写码窗）

- **目标**：消费 `docs/evidence/e0257.md` 增补六「落码契约 C1..C6」。零 REA job（纯消费）。
- **证据**：E-0257 增补六全节+落码契约；`evidence/summaries/e0257r32-atk-ev.txt`；raw 七份
  （e0257p/q/r/u/v 逐体回读 asm——**摘要「自足」不直接采信**，四槽体/三查表体/6f327020/
  位组装/四槽体/Evasion 四槽/6f1b9690/两检查/find/contains/is-derived 全部直读原文）。
- **依赖**：R31 既有真算面（owner_fallback_038ae0/missile_art_6f3f88b0/record_entry_3fa750/
  coords_66edb0）复用；r31/r30/r29 仿真器复用（H 段 oracle 再生成）；tailsim_r32.py 栈对位
  双源（与 6f327020 asm 直读互证）。
- **判读翻案落码**：R32 增补六既定两处（发布体清 6 参非 5 参、r1 驻 param_6）+R29「{this,r2}
  压栈」半翻案，全部按 asm 落 `effect_tail`。

## 判读纪要（asm 直读 vs 摘要/契约的三处出入）

1. **`byte[+0x33]` 极性（重大，勘正候选）**：增补六摘要 事实E.1 与契约 C4-① 称
   `c≤0x5a→0x800000、>0x5a→0x400000`。逐句直读 e0257r raw asm（0x6f691288..0x6f6912e3）：
   `CMP ECX(0x19),EAX(c−0x41)→SBB ESI,ESI→INC ESI→CMOVNZ ECX(0x800000),EAX(0x400000)`
   ——`c∈'A'..'Z'` ⟺ `c−0x41≤0x19 无借位` ⟺ `ESI=1（NZ）` ⟺ **取 0x400000**；其余（含
   c<'A' 与 c>'Z'）→0x800000。与现行码（R27/G2 oracle）一致、与摘要反向。CMOVNZ 语义由
   同段 bit5/bit3/bit7 三处（双方判读一致）交叉钉死。**按「asm 为权威」维持现行行为**，
   C4-① 落地=两支精化注记+边界向量钉值；摘要极性登记勘正候选（见 e0257.md 注记八）。
2. **6f327020 RET 0 升格**：增补六沿留①称「RET 0=平衡推导、体级 asm 未取」；e0257v raw
   实有 6f327020 asm（两出口 0x6f327095/0x6f32709e 均**裸 RET**）——推导结论升格为直读。
3. **Evasion 2c4/2c8 表空不写出参**：Evasion 版（0x6f3f8840/0x6f3f8980）两表全空时仅返
   出参地址、不写——与 CAbilityAttack 版（缺省臂必写 [0x6fbb81d4]/[0x6fbe617c]）不同形；
   登记面注记（不建模）。

## 实现范围（C1..C6）

- **C1 槽族转录**（新模块 `crates/war3/src/world_runtime/attack_tail_slots.rs`）：
  `tail_vt_2d0`（FUN_6f47b870 三指令全闭：`[能力+0xe8+idx*4]` attacktype 直读）、
  `missile_table_read_homing_6f3256c0`（entry/count 双零→0、`arr[min(idx,count−1)]` CMOVC
  无符号夹取）、`missile_table_write_arc_6f325670`/`missile_table_write_speed_6f3256f0`
  （同形，缺省臂=[0x6fbb81d4]/[0x6fbe617c]）、聚合 `tail_vt_slots`（槽族 owner 解析=
  `[能力+0x30]`∨6f038ae0 真算——独立于发布尾 p3 优先链；`PlayDataMissileFace`
  {entry,count,array} 显式=查表核哈希层沿留）。RET n 序常量 [0,0,4,4,0x18]（asm 直读）。
  Evasion 四槽=登记面注记（恒 0/[表+0x70]/[表+0x6c] 写/表空不写——不建模）。
- **C2 发布体六参对位**（`attack_chain.rs`）：`EffectTailInputs` 撤销显式四字域
  （vt_2d0_out/vt_2cc_out/vt_2c4_out/vt_2c8_out/publish_bounce）改 `slots: TailVtSlotsFace`
  真算；`effect_tail` 发布尾调六参 {owner,owner,B1,A1,r2,r1}；R29/R31 旧注记（「驻栈字
  =显式四字」「发布体清 5 参/r1 不驻栈」「{this,r2} 压栈」）按 asm 改写；
  `EffectPublishInputs.p3..p6` 文档=真算语义+B1/A1/r2/r1 对位；[0x38]/[0x0c] 补
  「param_2 栈槽复用作 vt+0x1c 输出缓冲」注记。
- **C3 门宿主被调真算候选**（新模块 `attack_find_ability.rs` + `attack_gate_hosts.rs`）：
  `FN_FOURCC_ITEM`(0x6f63a8d0='item')/`FN_FOURCC_AINV`(0x6f53b6f0='AInv') 常量体——查询体
  早退域比较字与 journal 值改常量真算（`type_const`/`record` 输入域撤销）；
  `find_ability_6f46f440`（快表五槽+掩码对门+walker 链遍历+bit5 门二分+param_3 匹配二分+
  is-derived 兜底——asm 逐句）；`record_contains_6f52b590`（item 空→0、容量降序扫描）；
  `is_derived_6f02fbf0`（`b=='aga+'∨a==b→1`、否则 6f02fc20 读数显式）。两检查 6f1c4fe0/
  6f1ccfd0=单例 stat(+0x38/+0x78) 位测试对——6f1c3330/6f23de10 转发体不在库，按契约维持
  显式 check 读数不转录（C6 注记补语义）。查询体 `get_or_add/rec_check` 输入域更名
  `find_ability/record_contains`（读数显式维持——契约「若接真算」可选项未接，链面不进
  查询体输入）。
- **C4 位组装三点补真算**（`attack_exec.rs`）：`NonUnitBitsFace`（CUnit：vt+0x114=0x6f6693e0
  `[+0x24c]` 直读/vt+0x13c=0x6f671fc0 `[+0x5c]>>8&1`；CWidget：0x6f634ea0 恒 0/0x6f635550
  `vt+0x12c()<=D` 谓词（NaN→0）；Other 显式）+四槽体常量锚；`class_bits_248` 注记=CL 低字节
  读点（全字掩码等价）；byte[+0x33] 两支注记+勘正候选引用；`[+0x24c]` 整字维持。
  `[+0x248]/[+0x24c]` 写站=登记面不落码（沿留②）。
- **C5 测试**（新文件 `crates/war3/tests/attack_tail_e0257r32.rs` 11 测）：A 面（站点锚+
  表项三态×索引三态×三键矩阵+缺省臂两读数+槽 owner 独立解析）、对位（六参真值序+journal
  调用序+RET n 序+case 2 全链）、D 面（常量族+find 快表/尾判/门二分/兜底+contains 边界+
  is-derived 三臂）、E 面（byte[0x33] 边界 0x41/0x5a/0x5b/0xff 按 asm 极性+248 低字节
  8 组合+24c 整字+非自目标三支真算对拍含 NaN）。既有适配：attack_chain G8 四字断言与
  asm_inputs/W_PUBLISH 改真算派生值；attack_gate H 段 15 向量+随机 4096 经 oracle 再生成
  （`.local/r33-atk-consume-20261126/gen_r33_h.py`+`fmt_tables.py`：常量钉死+type_const
  抽取撤销+type 池换入 'item'；words=70056/FNV 0x4045a51c/直方图 36 项）。
- **C6 命名勘正**：FN_RECORD_GET_OR_ADD→FN_FIND_ABILITY（Find 非 GetOrAdd）、FN_RECORD_NEW→
  FN_FOURCC_AINV、FN_QUERY_TYPE_CONST→FN_FOURCC_ITEM、FN_RECORD_CHECK→FN_RECORD_CONTAINS；
  AttackQueryOp 四事件随刀改名（TypeConst/RecordNew/GetOrAdd/RecCheck→FourccItem/
  FourccAinv/FindAbility/RecordContains——word 标签 2/4/5/6 不变）；FN_CONSULT_CHECK_A/B
  注记补「单例 stat(+0x38/+0x78) 位测试对」；FN_POSITION_EXPAND 与 attach_6f669be0 注记补
  「vt+0xe4=附件高度查询槽」。

## 未决项（沿留）

- 增补六沿留①..⑥ 全数不变（6f317a710 哈希核/写站 152 站/0xa9·0xaa 码级/6fbd110 asm/
  四宿主函数级 resolve/FUN_6f02a380 键名）；6f327020 RET 已由本刀 asm 直读升格（沿留①
  前半闭）。查表核哈希层与表基身份、`[槽 owner+0x30]` 读数（随 lookup_ecx 回传）仍显式。
- 查询体 find_ability/record_contains 读数显式域未接链面真算（契约可选项）。
- `AttackBitsInputs` 未按 NonUnitBitsFace 改型（显式域维持，类型化解出经 `resolve()` 喂入
  ——多态穷举沿留）。

## 验证

- 定向：attack_chain_e0257_e0247 **47/47**、attack_gate_e0257 **16/16**、attack_tail_e0257r32
  **11/11**、melee_parity_e2e_b8 5/5、evidence_index_format 3/3、lib 内联 attack_* 单测 16/16。
- 全量+build=**隔离 HEAD 树**（6c0059bc 基+本刀 12 文件叠加；主树他窗在途 terrain_cliff_types.rs
  未跟踪红挡+工具链清理尾段）：`cargo test --workspace` **2961 passed/0 failed/0 ignored**（292 结果块
  全 ok、Doc-tests war3 块 0 测试通过、退出码 0）＋ `cargo build --workspace --release` **exit 0**。
  共享树同日全量=291 块全 ok/0 failed（唯一败笔 Doc-tests war3 E0462=旧工具链态 std 以 .dll.lib
  形态被 rustdoc 拾取——新套下隔离树不复现，非代码面）。
- 事故实录补：**EVIDENCE.md E-0257 行被文档账目窗 W0（6c0059bc）卷入其提交**（R31 字体刀同型）——
  已成 main 事实，本刀不重提；本窗提交面不含 docs/EVIDENCE.md。

## 实录

- **拼接事故**：H 段两表用 python 拼接时块尾搜索 `'];'` 命中表头 `[&[u32]; 15]` 内的同形
  子串——新表插在表头中段、旧表残行滞留，且二次修复时误删 Q 表与 HIST 之间的
  SHELL_H_WORDS/SELECT620_HIST 两表（rindex('];') 取到的是残段末而非旧 Q 表末）。两步
  修复：残段精确清除（defect=非表头处的 ']; 15] = ['）+ 从 HEAD 原位恢复两表。教训：
  大表拼接必须以「行首锚+行尾锚」整行匹配，不能裸搜子串。
- R31 G8「驻栈出参区四字」断言即旧 bounce 回显——改真算派生值 {B1=0x2c8,A1=0x2c4,
  r2=0x22,r1=0x11}（表格值选取与旧哨兵同形，tail_calls 期望零改动）。
- H 段再生成：gen_r33_h.py 复用 x86emu_r31 仿真器（type_const/record_new 钉死常量注入
  spec），LCG/编码两侧同构；random 流 words 69484→70056（AInv 路径在 'item' 自身下
  可达+非单位路由门调用形变化）。
- **内联向量两处自伤（全量 lib 目标跑出，定向集成目标不覆盖 lib 单测）**：①find_ability
  掩码对门/链空向量误用 'AInv' 作搜索 kind——快表 kind 恒先于链门直返（asm 序：快表
  switch 在前），改非快表 kind 0x9999；②vt+0x1c 链命中向量同病；③is-derived 兜底期望
  idx 2 错——`6f02fc20(b)` 只依赖 kind，兜底值对全部 a≠b 成员一致 ⇒ 命中必为首个过门
  成员（引擎语义再钉：兜底无逐成员差异化）。
