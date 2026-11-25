# 对局线写码窗 R31：攻击效果装配族五体转录+R30 命名勘正刀（2026-11-25）

## 目标

- 消费 E-0257 增补五在库 asm（e0257k #4..#8），转录效果装配族五体，收窄/消灭
  `EffectAssemblyUnsupported`；公共尾/发布体 EDX 链按 asm 直证改正。
- 落 R30 收班自查勘误①：6f1b9690 按「类型校验的单位引用获取体」中性命名并转录（仅伪码），
  查询体早退域语义重述；行为不变。
- 纯消费零新 job；oracle 预期值一律解释器直算不手算。

## 证据 ID 与依赖

| 面 | 证据 | 锚 |
|---|---|---|
| 基体 B′ FUN_6f3f6a00 | E-0257 增补五 | e0257k #4 asm（batch #3 items[0] 伪码）；判读=e0257.md 增补五 §三.1 |
| 默认弹道艺术串 FUN_6f3f88b0 | 同上 | #5；§三.2 |
| 记录表取条目 FUN_6f3fa750 | 同上 | #6；§三.3 |
| 坐标合成 FUN_6f66edb0 | 同上 | #7；§三.4；软加 6f0529d0 asm=`evidence/parsers/_dump/e0250-d1/asm_6f0529d0.txt`（E-0250 定谳） |
| owner 回退 FUN_6f038ae0 | 同上 | #8；§三.5 |
| 句柄解析 FUN_6f037350 | E-0211（库内复用） | e0211r #8 asm；ev-r2h #7 同文复核逐字节一致；定义 e0248.md:79-80 |
| 公共尾 FUN_6f3f6cc0 | E-0257 增补五（R29 已判读） | e0257k #2 asm |
| 6f1b9690 伪码 | E-0257 注记六自查勘误① | `out-20261116140508-parallel-ev-damage-20261116_c-apply-rslz.json` #0 items[7] |
| Execute 站实参形 | E-0257 增补三（R27） | `evidence/parsers/_dump/e0257-atk/6f476f80.txt` :200（case3 0x200 置位支）、:368（case8） |

目标哈希：Game.dll sha256=e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a。

## 契约（asm 直读，开刀前逐句复核过 raw）

- C1 B′（RET 0x18=6 栈参）：`[obj+0x6c]=0`→`6f3fa750(ECX=能力,[能力+0x50])`→`[obj+0x7c]`→
  `[0x70/74/78]=*p2/*p3/*p4`（无空检；三坐标=FUN_6f67ef60()+0x38/+0x40 两域读数+`&param_1` 现值）→
  `6f3f6cc0(ECX=能力, 栈=obj,p5,p6)`。写序 0x6c→0x7c→0x70→0x74→0x78。
- C2 88b0（RET 4）：`ESI=[this+0x34]`→`6f3fac30(能力)` 主路；0→`6f322c30(ESI, "CAbility::
  GetMissileArt")` 回退→count=[表+0xec]==0→0；idx=min(idx,count−1)（CMOVC 无符号）→
  `[[表+0xf0]+idx*4]`。
- C3 3fa750（RET 4）：idx<0（JS）→0；[能力+0x54]==0→`6f68edf0([能力+0x34],0)` 存回；表空/
  [表+0x2c]==0/[表+0x50]<=idx（JBE）→0；`[[表+0x54]+idx*0x68]`。
- C4 66edb0（RET 4）：`6f66ed10(owner,&base)`→v={DAT_6fbb81d4,DAT_6fbb81d4,DAT_6fbb81d8}→owner
  `vt+0xb8()`→provider `vt+0x1c(&h)`→`6f8826f0(&t,&h,&v,1)`→`6f4df530(&v,&base,&t)` 返 12B 拷入
  基准→`6f669be0(owner,&v,1,-1,0)` 附件点→三分量 `6f0529d0` 软浮点加（基准+附件）写 out。
- C5 038ae0（裸 RET）：`EDX=[能力+0x10]、ECX=[能力+0xc]`→6f037350→对象 0 或 `[+0xc]≠0x2b61676c`
  →0（asm 的 `[EAX+0x30]` 未防护读按登记判读以返 0 承载）→`[+0x30]` 0→0→`[+0x20]!=0`→0→`[+0x54]`。
  6f037350：bit31 清→主表（界 [表+0x1c]、数组 [表+0xc]）；置→0x7fffffff 索引（界 [表+0x3c]、数组
  [表+0x2c]）；界外/条目≠−2→0；`[obj+0x18]==check`（CMOVZ）才返对象。
- C6 6f1b9690（伪码转录）：`*out=0`；`unit≠0 ∧ 6f02fbf0(unit->vt+0x1c(), 6f667470())≠0`→
  `unit[+4]+=1`、`*out=unit`。置换式旧值释放支在首句清 0 下不可达=死码不建模。

## 红线

- 体不在库被调（6f3fac30/6f322c30/6f68edf0/6f66ed10/6f8826f0/6f4df530/6f669be0/6f67ef60）以读数
  显式供给、按地址命名；DAT_6fbb81d4/81d8 运行期值显式；B′ 三坐标外部源读数显式；不写猜测回退。
- 0xa9/0xaa 域语义仍未证，不发明。

## 实现范围

- `crates/war3/src/world_runtime/attack_chain.rs`：新增 `AbilityRecordFace`/`record_entry_3fa750`/
  `MissileArtFace`/`missile_art_6f3f88b0`/`HandleSlot`/`HandleResolveFace`/`resolve_6f037350`/
  `OwnerFallbackObjFace`/`OwnerFallback038ae0`/`owner_fallback_038ae0`/`PublishCoordsInputs`/
  `coords_66edb0`/`effect_base_b_prime`；`EffectAssemblyCall` 增 `RecordEntry3fa750`/
  `LazyTable6f68edf0`、`TailF3f88b0` 加载荷；`EffectTailInputs` 改 `fallback_038ae0`/`missile_art`
  真算面（撤 `publish_string_edx`）；`EffectPublishOwner.coords` 真算面；`attack_due_launch`
  签名改 fallback 面；`EffectAssemblyUnsupported` 收窄至一项；陈旧注释改正。
- `crates/war3/src/world_runtime/attack_gate_hosts.rs`：`FN_UNIT_REF_ACQUIRE`+
  `unit_ref_acquire_6f1b9690`+查询体输入面/事件/报告中性命名（行为不变）。
- 测试：`attack_chain_e0257_e0247.rs`（r27_g7/g8/g9/g10/execute_wires 重导+r31 新六测=47 测）；
  `attack_gate_e0257.rs`（H 段重导=16 测）。
- oracle：`.local/r31-attack-assembly-20261125/x86emu_r31.py`+`gen_r31.py`（七 listing 并入+
  新指令+6f1b9690 语义钩；常量机械拼入）。

## 未决项

- 无体被调读数显式清单见台账 R31 沿留；6f1b9690 asm 归取证班；驻栈字↔param_3..6 对位余半
  （r1 已定谳不驻）；B′ 惰建缓存写回 `[能力+0x54]` 副作用以 journal 行承载（引擎域写不展开）。

## 验收（V1..V5）

- V1 定向四套件（隔离 HEAD 树）：attack_chain_e0257_e0247 47/47、attack_gate_e0257 16/16、
  melee_parity_e2e_b8 3/3、evidence_index_format 5/5。
- V2 oracle 回归：查询体随机流 4096 逐样本词数与 Rust 全等（69484）；FNV=0x3ec9b03b。
- V3 栈平衡直证：公共尾全程解释运行零断言（发布体清 5 参）。
- V4 行为不变面：6f1b9690 勘正仅命名/输入面（早退域四臂返回码/引用计数与 oracle 同构）。
- V5 全量 war3rs.ps1 test（隔离树，LNK1104 预热后）——结果见台账 R31。

## 实录（坑与解法）

1. **主树他窗在途红**：字体/菜单窗 8 文件（font/glue/menuflow/model/render）在途改动态挡 lib
   编译——隔离 HEAD 树（git archive+本窗五文件叠加+独立 target-dir）验证，不动他窗文件。
2. **位型次正规陷阱**：g9 期望一度写 (0x00,1)(0x04,2)——位型 1/2/3 是次正规，软加走「对侧直取」
   臂输出 0；改浮点位型后位等。
3. **heredoc `\\n` 降级**：bash heredoc 把 `\\n` 降为真换行两度咬坏生成器（断行 print）——改
   `print()` 空行+Write 工具直写；utf-8 stdout 须 `reconfigure`。
4. **隔离/主树 cwd 漂移**：一轮假红（ndc_z 报错行=主树在途文件）——绝对路径 cd 复跑即消。
5. **LCG 双系**：生成器首版自写 1103515245 系，Rust/r30 均为 1664525 系（`(next>>8)%k`、
   `>>16&1`）——逐样本词数对拍钉出（Rust 69484 vs oracle 65273→修后全等）。
6. **数组 repeat 语法**：`[a, b; 3]` 非法——块表达式先 `[default; 4]` 再赋 [0]。
