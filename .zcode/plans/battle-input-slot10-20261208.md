# INPUT-W4（2026-12-08 对局线纯消费写码窗，battle R186）

目标：消费 CWorldFrameWar3 slot10＝FUN_6f3683f0 站级契约（世界拾取单次分派），
落 `game_input/worldframe.rs` 单次分派入口＋定向测试。纯消费：零新 REA job、
零 War3.exe 启动/attach、零运行期探针、零视觉推断/OCR。

## 1. 开工核对

- HEAD＝`3768c1bf`（2026-12-08 本地 main，菜单台账末节 R126）。基准基点
  `3768c1bf` 与任务书一致。
- `testdata/WarcraftIIIFrozenThrone/War3.exe` sha256
  `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、
  `Game.dll` sha256
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`——
  与 `docs/EVIDENCE.md` 基准身份行一致。
- 查库命中（零重取）：E-0335 Q3／E-0244 事实⑤（FUN_6f0bd460）／E-0297 事实㉓
  （S5：`frame+0x108`＝`[+0xb4]+0x54` 有效标志）／E-0313 增补（FHDRV-EV3）§A
  ＋增补（FHDRV-EV2）§3 指令窗口。原始结果：
  `evidence/summaries/e0313g-fhdrv-ev2-static.txt`（sha256 `8d44addf…7424`）
  行 433–481＝slot10 全体窗；`evidence/summaries/e0313h-fhdrv-ev3-static.txt`
  （sha256 `558d23f5…0d10`）§1 L1–L5 读法。

## 2. 证据契约（逐句→产品面）

窗口原字节（e0313g §3，行 433–481）与读法：

| 站 | 字节 | 语义 | 产品承载 |
|---|---|---|---|
| 0x6f3683f7 | `8b5d08` | `ebx=[ebp+8]`＝事件对象 | 入参 `WorldPickupPoint` |
| 0x6f368401/40b | `f30f104324`/`f30f104328` | `u=[ebx+0x24]`、`v=[ebx+0x28]` | 入参坐标（域锚 `0x24/0x28`） |
| 0x6f368410/416/41c | `8d8eb4000000`/`50`/`e83f50d5ff` | `lea ecx,[esi+0xb4]`→`push &pt`→`call FUN_6f0bd460` | L2 矩形查询＝`WorldPickupRectGate::hit` |
| 0x6f368421 | `83bec401000000` | `cmp [esi+0x1c4],0` | `world_pickup_gate` 支一 |
| 0x6f36842c/434/43b | `f30f108690030000`/`0f2f05fcdf986f`/`7221` | `movss [esi+0x390]`；`comiss xmm0,[0x6f98dffc]`；`jb`→跳过 | 支二（`>=0.12` 放行；NaN 无序 CF=1⇒`jb` 跳过） |
| 0x6f36843d..457 | …/`e8e4670000` | 坐标重取＋`call FUN_6f36ec40` | 显式回调（拾取内层深体不归本窗） |
| 0x6f36845c | `8bf8` | `mov edi,eax` | **覆盖**（非 OR）→`edi_after_pickup` |
| 0x6f36845e..461 | `53`/`8bce`/`e84a9ed3ff` | `push ebx`；`mov ecx,esi`；`call FUN_6f0a22b0` | 尾矩形自测（恒调用） |
| 0x6f368466..46d | `85c0`/`b901000000`/`0f45f9` | `test eax,eax`；`mov ecx,1`；`cmovne edi,ecx` | 尾非零⇒EDI=1 |
| 0x6f368470/478 | `8bc7`/`c20400` | `mov eax,edi`；`ret 4` | 返回值 |

**返回值顺序（钉住）**：①首个矩形查询结果进 EDI（`mov edi,eax`@0x6f368428）；
②节流门放行后 `FUN_6f36ec40` 返值**覆盖** EDI（0x6f36845c `mov edi,eax`）；
③末段 `FUN_6f0a22b0` 非零时 EDI 置 1（0x6f36846d `cmovne edi,ecx`，ecx=1）。

**勘误（对 E-0313 §A 与 EV3 摘要 §1「三查询 OR」概述）**：字节面无任何 OR 写回
——0x6f36845c 是整寄存器覆盖，0x6f36846d 仅在尾查询非零时强制置 1。三者成
「OR 观感」只因 L2 与 L4 判同一矩形谓词（同为 `[wf+0xb4]`＋同点），故
L4 非零 ⇔ L2 非零；净效果＝`pickup≠0 ∨ rect_hit`，但中间态
（门开放且拾取返 0 时 EDI 被覆盖为 0）是真实路径，产品以
`edi_after_pickup` 显式保留。

## 3. 实现范围（本窗）

- `game_input/layout_anchors.rs`：新增 `FN_CFRAME_SLOT10_RECT_SELFTEST`
  （0x6f0a22b0）、`WF_LAYOUT_RECT_OFF`（0xb4）、`WF_LAYOUT_RECT_VALID_OFF`
  （0x54）、`MOUSE_EVT_X_OFF`（0x24）、`MOUSE_EVT_Y_OFF`（0x28）。
- `game_input/worldframe.rs`：
  - `WorldPickupPoint`（事件坐标）、`WorldPickupRectGate{valid, rect}`（复用
    `glue::mousehit::HitRect`＋`rect_contains` 闭区间单源）；
  - `cframe_slot10_rect_self_test`（尾查询已证形状：同点同矩形再判）；
  - `WorldPickupStep`／`WorldPickupOutcome`（站序＋EDI 中间态＋最终值）；
  - `world_pickup_dispatch`＝单次分派入口（坐标＋矩形门＋三查询序；拾取内层与
    尾壳为显式回调）。
- `game_input.rs`：re-export 扩面。
- `tests/battle_input_e0335.rs`：S9 段增测（窗口字节锚＋行为面八面）。

## 4. 验收输入/预期（定向套件）

1. `f1c4=1` 强制放行（`throttle_acc=0.0` 仍调用拾取）。
2. 0.12f 上下与等值：0.1199…（f32 下邻）跳过；恰 `0.12f` 放行；0.13 放行。
3. NaN 无序：`throttle_acc=NaN` → `comiss` 无序 CF=1 ⇒ `jb` 跳过（不调拾取）。
4. 门未开：拾取回调零调用、站序不含 `Pickup`、`edi_after_pickup == rect_hit`。
5. 矩形闭区间：四边与四角点命中；越界（含 1 ULP）不命中；`valid=false` 全不命中。
6. 拾取返 0 覆盖首项：rect 命中 1＋门开＋pickup=0 ⇒ `edi_after_pickup==0`、
   尾查询非零 ⇒ `result==1`（覆盖路径保留）。
7. 尾部矩形非零强制 1：rect 命中但 pickup=0、尾返 7 ⇒ `result==1`；
   尾返 0 且 pickup=0 ⇒ `result==0`。
8. 调用次数/次序/坐标：站序＝`LayoutRect→ThrottleGate[→Pickup]→TailRect`；
   两回调各恰 1 次（门开时）、收到的 `u/v` 与入参逐位相等。

## 5. 未决/边界（不建模）

- `FUN_6f36ec40` 深体（世界拾取内层，含 `[wf+0x1c4]` 第三写站 0x6f36ef68）
  ＝显式回调；缓存坐标第二臂（0x6f36f210，`movq [0x6fbb9e04]`）不接。
- `FUN_6f0a22b0` 深体其余门位（`[+0x108]` 之外）未转录 ⇒ 尾查询以回调承载，
  默认实现只承载已证的「同点同矩形再判」。
- CGameUI 注入链、选圈贴地、world_entry 帧走查分别归其归属窗，本窗零触碰。
- 帧树递归分发站 0x6f0996e0 不造（仍由产品帧宿主门内直入，沿 R185 口径）。

## 6. 验证口径

定向：`cargo test -p war3 --test battle_input_e0335 --test battle_input_e0335b
--test battle_input_e0335c`＋`cargo check -p war3 --lib`。全量未跑（多窗口令
2026-12-05）。验收结论限定到本次 slot10 分派契约。

## 7. 实跑结果（收刀）

- `cargo test -p war3 --test battle_input_e0335 --test battle_input_e0335b
  --test battle_input_e0335c`：16/16、9/9、10/10（S9 五测：窗口字节与返回序／
  强放行·0.12f 上下等值·NaN／门关跳过拾取／闭区间与 +0x54／覆盖回填与尾强制 1；
  另 `game_input::worldframe` 模块内 2 测随 lib 运行）。
- `cargo check -p war3 --lib`：EXIT=0，21 warning（全为他窗在途件既有面，
  game_input 零新警告）。
- `cargo test -p war3 --test evidence_index_format`：5/5（改索引后加跑）。
- `rustfmt --edition 2021 --check` 触及四件：EXIT=0；worldframe.rs／
  layout_anchors.rs／battle_input_e0335.rs 纯 LF 保持（编辑期曾翻 CRLF，
  收刀前按字节还原），game_input.rs 既有 CRLF 未动。
- **全量未跑（多窗口令 2026-12-05）**。验收结论限定到本次 slot10 分派契约。

## 8. 账目

- `docs/evidence/e0313.md` 消费注记十（勘误＋返回值顺序＋显式界限＋验收）。
- `docs/evidence/e0335.md` 消费注记五（交叉引用 E-0313 注记十）。
- `docs/EVIDENCE.md` E-0313／E-0335 两行开发/增补 token（CR 守恒 1=1）。
- `docs/TRACKS.md` TR-BATTLE 行 ⓪ R186 段（行头插式，CR 守恒 1=1）。
- `.zcode/plans/battle-parity-ledger.md` R186 节（纯 LF）。
