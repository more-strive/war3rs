# FDF 列表项三内嵌测试修复窗（2026-12-07）

## 目标

修复 `crates/war3/src/fdf/fields/listboxitem_apply.rs` 内嵌测试段三条失败
（`pack_chain_and_shift_map`／`apply23_body_order`／`predicate_short_circuit`）。
失败清单来源＝`.zcode/plans/refactor-arch-20261207.md`「刀 5·全量收口」4 挂之 3
（R1–R4 收口批定性「断言与自身输入不自洽、产品实现与函数文档语义一致」）。
交付范围＝测试样本＋断言＋本任务记录；**只修测试、零行为码**。

## 开工核对

- `HEAD = 01be5493`（branch main）；sentinel `SENTINEL: clean (index == HEAD tree)`。
- 基准身份核符：`War3.exe` sha256 `487622df…ee5e0f2`、`Game.dll` sha256
  `e04d1716…d0c3a`（`testdata/WarcraftIIIFrozenThrone/`，sha256sum 实测）。
- 纪律：零新 REA job、零原版启动、零 attach、零运行期探针、零视觉/OCR/截图推断。

## 证据链（查库先行，全部命中既有证据，零新取证）

- **E-0334**（菜单文字面五问，契约闭合）增补段「MENU-EV3：Q6 小件四项
  （2026-12-06）」三则定谳＋「消费注记三（2026-12-06 M-MISC-W2，菜单台账第 120 轮）」
  落码段——`docs/evidence/e0334.md:286–302`。
- 摘要 `evidence/summaries/e0334c-menu-ev3-misc.txt` §X2–X4（25/25 PASS，双跑同哈希）；
  探针 `evidence/parsers/probe_e0334c_menu_ev3_misc.py`（本窗回读的原始字节钉：
  X2.gate240 `f6861c02000001`@0x6f093f07＝`test byte [esi+0x21c],1`；X2.gate244
  `f6861c02000002`@0x6f093f8b＝`test byte [esi+0x21c],2`；X2.chan244 四条
  `f30f1086{0c,10,14,18}02 00 00`＝movss [esi+0x20c/210/214/218]→0x6f093ff1
  `mov [edi+0x244],eax`；X2.dirty `8b07ff9008010000`＝`mov eax,[edi];call
  [vt+0x108]` 两站；X3.a23_writes `898614020000`@0x6f094809＝`mov [esi+0x214],eax`、
  `89860c020000`@0x6f094825＝`mov [esi+0x20c],eax`；X4.keysel
  `837d0800 b9aa000000 b8a8000000`@0x6f0e2ad8＝`cmp [ebp+8],0; mov ecx,0xaa;
  mov eax,0xa8`＋cmovne；X4.pred `8b4e5433d2e8`@0x6f0e2af5＝
  `mov ecx,[esi+0x54]; xor edx,edx; call FUN_6f7c3a10`）。
- 归属面：apply[15]/[23]/谓词三纯核归 FDF 归属窗（消费注记三），本窗只消费。

## 三用例：输入、独立推导的预期、适用范围（修测试前落盘）

### ① `pack_chain_and_shift_map`

- **原样本缺陷**：`chans=[1.0, 0.0, 0.0, 1.0]` 只有两个量化值 255，分别落通道 0/3；
  `map_a{24,16,8,0}` 得 `255<<24|255<<0`＝`0xFF0000FF`，`map_b{0,8,16,24}`（镜像）
  得 `255<<0|255<<24`＝同一 `0xFF0000FF`——样本对两种映射不可区分；旧断言对
  map_b 期望 `0x0000ffff` 与输入不自洽（通道 1/2 恒 0，`8/16` 位不可能非零）。
- **新样本**：`chans=[1.0, 0.5, 0.25, 0.75]`（四通道值互异的非对称样本，且三个
  非整值顺带行使 `cvttss2si` 截断面）。逐通道量化（×255.0f→截断→u8 钳）：
  `1.0→255=0xFF`；`0.5→127.5→127=0x7F`；`0.25→63.75→63=0x3F`；`0.75→191.25→191=0xBF`。
- **独立推导**（按 §X2 钉形：逐通道打包后 shl 累或）：
  - `map_a{24,16,8,0}`＝`0xFF<<24 | 0x7F<<16 | 0x3F<<8 | 0xBF<<0`
    ＝`0xFF000000|0x007F0000|0x00003F00|0x000000BF`＝**`0xFF7F3FBF`**；
  - `map_b{0,8,16,24}`＝`0xFF<<0 | 0x7F<<8 | 0x3F<<16 | 0xBF<<24`
    ＝`0x000000FF|0x00007F00|0x003F0000|0xBF000000`＝**`0xBF3F7FFF`**。
  四量化值互异 ⇒ 任何换位映射结果互异 ⇒ 两断言可区分两映射（且各通道错位即红）。
- **保留覆盖**：u8 钳与字节提取两断言原样保留——`pack_channel(1.2,0)`：
  `1.2×255=306→(int)306→&0xff=50`；`pack_channel(0.99,8)`：`0.99×255=252.45→252→252<<8`。
- **适用范围**：两映射都是产品显式测试输入；apply[15]「通道→字节位」shl 映射
  探针/摘要未钉到指令级（§X2 只钉四通道**读取序**＋`shl 8 累或`链形）＝
  **档内未决状态继续沿用**——MENU/EditBox 族 `A<<24|R<<16|G<<8|B`（E-0334 事实④
  末条）与 TEXT 族 `R<<24|G<<16|B<<8|A`（E-0275④）两先例并存，apply[15]
  （LISTBOXITEM 体）归属未取证；登记齐备即接（所需输入＝0x6f093f75/0x6f093ff1
  两站前逐通道 shl imm8 序列，消费注记三原句）。

### ② `apply23_body_order`

- **原断言缺陷**：`gate=6`＝`0b110`＝bit1+bit2 同置；§X3.a23_writes 两门各自独立
  ——bit1→写站 1 `[arg+0x214]=[this+0x1b0]`（站 0x6f094809）、bit2→写站 2
  `[arg+0x20c]=[this+0x1b4]`（站 0x6f094825），两门同开＝**两站都写**；旧断言
  `writes.len()==1` 且只取 WRITE2，与证据不符。
- **修正后断言**（双门用例，四钉＝顺序＋站点＋字段＋值）：
  `writes == [(APPLY23_WRITE1_STATION(0x6f094809), 0x214, 0x11),
              (APPLY23_WRITE2_STATION(0x6f094825), 0x20c, 0x22)]`
  ——体序＝两写站站址序（0x6f094809 < 0x6f094825），基 apply 先行与子对象透传
  断言不动（`fwd==[0x1a8, 0x1ac]`）。
- **保留覆盖**：单门（`gate=2` 只 WRITE1）与双门皆关（`gate=0` 空表）断言原样保留。
- **适用范围**：apply[23] 体序纯核（§X3.a23/a23_writes）；apply 表 idx＝FDF 解析
  域运行期值、运行期进入点未取证（不接调用方维持，消费注记三）。

### ③ `predicate_short_circuit`

- **原断言缺陷**：§X4.keysel 字节钉＝arg≠0→键 `0xaa`、arg==0→键 `0xa8`（cmovne）。
  旧用例 `exists` 只认 `0xa8`（注释「键 0xa8 已在场」）却传 `arg=1`——实选键为
  `0xaa`，`exists(0xaa)=0` 不短路，走尾调用返 1；断言期望 0，与键选择不自洽。
  产品实现与 §X4 一致（无实现↔字节冲突）。
- **修正后设计**：
  - 键在场用例：查询闭包匹配实际所选键——`arg=1` ⇒ `exists` 对 `0xaa` 返 1
    ⇒ 短路返 0；调用序 `["mgr","exists"]`（不进尾调用）；
  - 键值钉：新增记录通道，逐次断言传入键＝`[0xaa]`（短路组）、全序列
    `[0xaa, 0xaa, 0xa8]`（键不存在组 `arg=1`→0xaa、零入参组 `arg=0`→0xa8）——
    两向键选择都被断言钉住；
  - 保留覆盖：管理器缺席（`mgr()==0`→返 0 且不进键选择，exists/tail 用 panic
    闭包）；键不存在走尾调用（`tail(0)=0`→布尔 0、`tail(0)+1≠0`→布尔 1，
    `≠0⇒1`）；闭包调用序全序列断言。
- **适用范围**：`FUN_6f0e2ac0` 谓词体四步短路序纯核（§X4.mgr/keysel/exist/pred）；
  三被调体（FUN_6f7c1980/FUN_6f7c2350/FUN_6f7c3a10）闭包注入承载维持。

## 产品实现与原始字节核对（本窗独立复核）

三纯核逐条对 §X2–X4 摘要与探针字节：①打包链 `×255.0f→as i32→&0xff→shl 累或`
＝cvttss2si→movzx byte 钳→shl 累或（越域分歧已按值域 0.0..=1.0 承载在模块注记，
登记形维持）；②两支门 bit0/bit1 独立判＋每执行支一脏站＝X2.gate240/244/dirty；
③apply[23] 体序 bit1→write1(0x214)→bit2→write2(0x20c)＋各随 FUN_6f0b4df0＝
X3.a23_writes 站址序；④谓词四步（mgr 门→cmovne 键选择→exists 短路→tail(0)
neg/sbb/inc 布尔）＝X4 四行。**未发现产品实现与原始字节冲突，无移交 FDF 归属窗事项。**

## 实现范围

- `crates/war3/src/fdf/fields/listboxitem_apply.rs` 的 `#[cfg(test)] mod tests`
  内三测试函数：样本、断言与闭包注入改动；第 ④ 枚 `apply15_gates_independent`
  与三纯核产品体零改动。文件其余段落零改动。
- 新增独立任务记录＝本文件。零 EVIDENCE/TRACKS/台账行改动（无新证据、无行为面）。

## 验证结果（回填）

- **修复前 HEAD 复现**（`cargo test -p war3 --lib fdf::fields::listboxitem_apply`，
  日志 `.local/fdf-lbitem-testfix-20261207/repro-before.log`，EXIT=101）：
  **3 FAILED / 1 passed**，与 refactor-arch 刀5 清单逐条吻合——
  ①`pack_chain_and_shift_map`：`left: 4278190335(0xFF0000FF) / right: 65535(0xFFFF)`
  （map_b 期望不自洽）；②`apply23_body_order`：`left: 2 / right: 1`（gate=6 两写站
  都执行）；③`predicate_short_circuit`：`left: 1 / right: 0`（arg=1 实选 0xaa 走尾
  返 1）；④`apply15_gates_independent` 通过。
- **修复后（最终字节，含两处 rustfmt 折行）**（日志
  `.local/fdf-lbitem-testfix-20261207/verify2.log`）：
  - `cargo test -p war3 --lib fdf::fields::listboxitem_apply`：**4 passed / 0 failed**
    （LIB_EXIT=0）；
  - `cargo test -p war3 --test menu_misc_ev3_consume2`（交叉验证）：**11 passed /
    0 failed**（CONSUME2_EXIT=0）；
  - `cargo check -p war3`：EXIT=0；
  - `rustfmt --edition 2021 --check` 本文件：EXIT=0（首轮检查报两条 assert_eq!
    超行折行——本窗新增行，已按 rustfmt 形折行后复跑全绿）。
- **行尾**：全文件 CRLF 358 行、裸 LF 0（python 字节计数，两轮编辑后各核一次）。
- **全量未跑（多窗口令）**：本窗只跑定向套件（lib 定向过滤＋`menu_misc_ev3_consume2`）
  ＋触及面 `cargo check`。首轮验证（verify.log，折行前字节）语义面同绿（lib 4/0、
  consume2 11/0、check 0），折行属空白改动；最终字节复跑为上列 verify2.log 读数。
- 交叉套件核对：`menu_misc_ev3_consume2` c03 本就以 gate=2|4 断言 `writes[0]`/
  `writes[1]` 两站（与修正后语义一致）、c02/c04 样本自洽——未因本刀改动，其 11/11
  即是「产品实现与消费窗理解一致」的旁证。

## 未决项

1. apply[15] 两支 shl 位数映射归属（MENU/EditBox 形 vs TEXT 形）＝档内既有未决，
   归属 FDF 取证窗；所需输入见消费注记三「登记齐备即接」句。本窗不扩证。
2. apply 表 idx 写方（FDF 解析域）与 apply[15]/[23] 运行期进入点＝既有未决
   （不接调用方维持），归 FDF 归属窗。
3. `FUN_6f0e2b10`（相邻体）未动（消费注记三沿留句维持）。
