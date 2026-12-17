# DOTA-SPECEFF8-W 任务记录（2026-12-17）

**窗**：battle 线写码窗（ZCode 派工·GLM-5.3-Flash）·调度基点 48dfca7c（=fetch 后 HEAD=origin/main）。
**台账**：battle-parity-ledger.md 真身末节现读 R449（DOTA-KILLSETTLE-W d6b324b3）＝本窗取 **R450**。

## 目标

U-S20 效果体消费序列第八批：E-0310 增补七（BATTLE-TAIL442-EV·R442）沿留四体消费落码——
直线波核 `0x6f4efba0`（1060B/326 条）、AOsh/AUcs 薄壳 `0x6f4eda00`（20B/8 条·vt+0x418）与
目标点版 `0x6f4edac0`（80B/34 条·vt+0x424）、跳链核 `0x6f4c4d00`（659B/215 条）全转录承载。
纯消费零 REA job；落 `world_runtime::spell::effect::class_effects` 续段＋`effect.rs` 头注第八批
段＋新套件 `battle_spell_effectbody_e0310_tail3`。

## 证据 ID 与资源依赖

- **E-0310 增补七**（唯一权威档）：12 体 extent/sha/S 站序/Q13 caller 普查/Q14 vtable/Q15 常量。
- 摘要 `evidence/summaries/battle-tail442-ev.txt`（12,007B·sha256
  `46305c487719061557a01697f9cdb2ace3bc5704c3eaf402aab267084cc68350`·180/180 PASS）；
  探针源 `evidence/parsers/probe_battle_tail442_ev.py`（BODIES 12 体 extent 全值）。
- 逐指令文本 `.local/battle-tail440-ev/body_{6f4efba0,6f4eda00,6f4edac0,6f4c4d00}.txt`
  （留盘侦察件·本窗逐句读毕·站点随注；不入仓）。
- 基准身份：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
  （探针 S0 断言在档；本窗零启动零 attach）。
- 查库 join 单源（命中即引不重钉）：`effect_body::{FN_GET_DATA_B,FN_SOFT_MUL,STACKOBJ_VTABLE,
  FN_STACKOBJ_CTOR,FN_STACKOBJ_DTOR,KEY_MISC,KEY_ETHEREAL_HEAL_BONUS,FN_STR_KEY_VALUE,
  CORE_COOKIE_SLOT,DEATH_COIL_DIVISOR_BSS}`；`aoe_scan::{FN_GET_AREA,FN_GET_DATA_A,FN_HOST_FALLBACK}`
  （=owner 惰解 0x6f038ae0）；`terrain_sample::FN_TERRAIN_HEIGHT_SAMPLE`；本模块第七批常量
  （`FN_JUMP_CORE/CHAIN_COEF_BSS/CHAIN_JUMP_COUNT_OFF/CHAIN_COEF_CONTAINER_OFF/FN_SOFT_ADD` 等）；
  `flag_getters::{VT430_SLOT_TABLE,vt430_slot}`（AOsh=0x6f4ebaf0/AUcs=0x6f4a9210 槽值）。

## 证据契约（写码前钉死）

四体全部「 extent＋S 站序＋caller 普查 」在档闭合，消费只做转录级承载（显式输入纯函数）：
1. **薄壳 `0x6f4eda00`（vt+0x418·ret 8）**：`push 0; push [ebp+0xc]; push [ebp+8]; call 波核`
   （站 0x6f4eda03/05/08/0b）＝第三参恒 0 固定转发。模型 `shell_fixed_forward(a1,a2)→(a1,a2,0)`。
2. **目标点版 `0x6f4edac0`（vt+0x424·ret 4）**：null 守卫（test esi/je 0x6f4edb08 站
   0x6f4edacd/cf）→目标 `[vt+0xb8]`（站 0x6f4edad9）→`0x6f03b720` 位置提取（站 0x6f4edae1→
   [ebp-0x18..-0x10]）→12B 拷贝三站（-0x18→-0xc/-0x14→-0x8/-0x10→-0x4）→波核
   `(=&[ebp-0xc],=&[ebp-8],目标)`（站 0x6f4edb03）。模型 `shell_point_forward`。
3. **直线波核 `0x6f4efba0`（ret 0xc）**：SEH（scope 0x6f902f9e＋cookie 0x6fb6a774＝
   `effect_body::CORE_COOKIE_SLOT` join）→owner 惰解（[+0x30]∨`aoe_scan::FN_HOST_FALLBACK`）
   →owner `[vt+0xb8]`＋`0x6f03b720`→五列取值序 DataC→Area→DataB→DataA→DataD（站
   0x6f4efc0b/19/…/ff04/ff12/ff20·等级参 `[edi+0x50]`）→`[ebp+8]` 旗字变换
   （`[+0x4c]&0xffff0fff|0x10000`·站 0x6f4efedc/ee1·**复用写回 a1 槽**）→双 `comiss+cmovbe`
   选择链（站 0x6f4efd85..dd3·转录级选择语义不做 min/max 业务断言）→`0x6f6320b0(ecx=-1,
   edx=0,a1,a2,a3=1)` 双站（0x6f4efdf8/efec0·fstp 落架构对象）→int→float 惯式
   （movd `[0x6fa4a5d4]`(=0xfffe7961)＋cvtdq2ps·增补六两体共用值）→栈对象
   （vt `0x6f952f7c`＝`STACKOBJ_VTABLE` join·ctor `0x6f051310`·dtor `0x6f050a40`·init 六域）
   →SEH 状态字节 0→1→2→-1→`vt+0x42c` getter **12 栈参**（a1=&origin[ebp-0xe4]·a2=&mins
   [ebp-0x74]·a3=&datac[ebp-0x34]·a4=[ebp+0x10]·a5=旗字·a6=owner·a7..a10=&area/&datad/
   &dataa/&datab·a11/a12=`[vt+0x2d0]`/`0x6f3f6c10` 返值；站 0x6f4eff77）→`vt+0x430`
   **5 栈参**（a1..a5=&[ebp-0x2c/-0x1c/-0x34/-0x98/-0x20]·站 0x6f4eff98；AOsh/AUcs 槽值
   0x6f4ebaf0/0x6f4a9210＝`flag_getters::VT430_SLOT_TABLE` join·体级留沿留）。
4. **跳链核 `0x6f4c4d00`（ret 0xc）**：SEH（scope 0x6f8ff1c8＋同 cookie）→DataA/DataC 取值
   （站 0x6f4c4d31/d5d）→系数运算（`0x6f0528b0` 软减·edx=0x6fbb81d8＝`CHAIN_COEF_BSS` join·
   站 0x6f4c4d65/6e＝每跳递减承载）→系数容器 `[+0x128]`（=`CHAIN_COEF_CONTAINER_OFF` join）
   `call [esi]`（站 0x6f4c4d91）→**跳数 `[+0x124]` 读旧值**（=`CHAIN_JUMP_COUNT_OFF` join）→
   槽记录基址 `abil+12*count`（`lea eax,[eax+eax*2]; lea edi,[ebx+eax*4]`）→'lga+' 缺省键解析
   （`0x6f037350` 双表句柄→`cmp [x+0xc],0x2b61676c`→命中 `[edx+0x14]/[edx+0x18]` 写
   `[edi+0x134]/[edi+0x138]`，未命中 -1/-1；站 0x6f4c4daf/dba/dd2/ddb/ed/ed）→**计数自增站**
   `[+0x124]=旧+1`（0x6f4c4dfe·补丁之后）→挂 Buff 门（`vt+0x430` 返≠0 且对象≠0 且
   `[obj+0x158]>0`→'Misc'(`effect_body::KEY_MISC` join)＋`effect_body::FN_STR_KEY_VALUE` 串键
   取值（`KEY_ETHEREAL_HEAL_BONUS` 0x6f9c934c join·站 0x6f4c4e28/42/49/51））→
   `vt+0x42c` 双站（0x6f4c4e9a/4f02）：返≠0→累加值 `xor 0x80000000` 取负（站 0x6f4c4ea7）；
   返 0→BSS `0x6fbb81d8`／非 0→`0x6fbb81dc`（cmove 选择·`cmove ecx,eax`）→0.25f 常量
   （`[0x6fb593d4]`=0x3e800000·Q15 钉）→尾 8 栈参 `call [目标 vt+0xa4]`（站 0x6f4c4f53；
   `[vt+0x348]` 返值在参）→引用计数 dec/call [vt+0] 释放惯式三站（0x6f4c4e8d/f59/f76）。
   局部只写站 `[ebp-0x48]=0x400`（0x6f4c4ec2）转录级保留。

**未决（登记后退场）**：①`0x6f3f6cc0/0x6f3f6c10`/`0x6f10c3c0`/`0x6f76d960`/`0x6f6320b0`/
`0x6f03b720`/`0x6f1b9690`/`0x6f3fa4a0`/`0x6f3244a0`/`0x6f4a79b0`/`0x6f6338e0` 系新登记面体级
（波核/跳链核 callee 全部·增补七「新登记面」原样）；②波核外两站 `0x6f4eda61/0x6f4edab1`
归属体（邻体 `0x6f4eda20..0x6f4edac0` 未转录）；③跳链核外站 `0x6f4c5474` 归属（邻体
`0x6f4c53e0` AOcl 跳链回调·在库伪码·R442 沿留③原样）；④AOsh/AUcs `vt+0x430` 槽值体
`0x6f4ebaf0/0x6f4a9210` 体级（增补八沿留⑤原样）；⑤双 comiss 链业务语义（损伤/位移选择器）
＝转录级选择语义，值域业务含义待运行期/深链窗；⑥BSS 槽运行期值与全链执行向量＝运行期他机。

## 实现范围

- `class_effects.rs`：第八批续段（四体 extent 常量表＋S 站常量＋五模型纯函数）＋头注更新。
- `effect.rs`：头注第八批消费段。
- `tests/battle_spell_effectbody_e0310_tail3.rs`：新套件（S1 权威面 sha 钉＋S2 BODIES 12 体
  全在库对拍＋S3/S4 波核钉与模型＋S5 薄壳钉与模型＋S6/S7 跳链钉与模型）。

## 验证结果

聚焦口径（多窗口令·全量未跑；读数以 `.local/dota-speceff8-w/` 日志为准）：

- `cargo check -p war3` **EXIT=0**（check4.log·4 警告全在他窗在途件
  `game_hud/upper_button_draw.rs`·非本窗引入）。
- 新套件 `battle_spell_effectbody_e0310_tail3`：**7 passed / 0 failed**（rustfmt 后终态
  复跑 t_tail3_retry1 EXIT=0）。
- lib `spell::effect`：**38 passed / 0 failed**（1137 filtered·t_lib4 EXIT=0；第七批 33＋
  第八批内嵌 5 测新增）。
- 同域回归四件全 **EXIT=0**（t_regress2.log 终态复跑）：`..._tail` 8/0·`..._tail2` 8/0·
  `..._e0169` 10/0·`battle_spell_closure_e0310` 10/0。
- rustfmt --edition 2021 触及三件（class_effects.rs/effect.rs/tail3）--check CLEAN。
- 自检红 8 笔全自身缺陷逐笔修正＝钉值零改动：①`0x8000_0000` i32 字面量越界 ×5（产品
  模型 1＋套件 4·改 `u32 as i32` cast）②tests 模块 `super::effect_body` 错层
  （tests 的 super＝class_effects 非 effect·改 crate 全路径/导入）③旗字全 1 入参期望
  手算错（0xFFFF_0FFF bit16 已置位＝OR 无变化·误置 bit12）④`f32::from_bits` 收 i32
  类型错⑤5.0f 位型笔误（0x40800000＝4.0f→0x40a00000）。
- 班中他窗在途件（match_menu.rs/world_build.rs bin 面·menu/手开窗）两度瞬态破编译＝
  重试循环收敛后取终态读数，零代修零触碰零卷入。
