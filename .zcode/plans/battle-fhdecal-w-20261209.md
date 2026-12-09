# FHDECAL-W 对局线纯消费写码窗（对局台账 R213）

开窗 HEAD：任务书示基 `1530da20`，开工实读已前移 `3b2f62f9`（FHDRV-EV6 落库，取走 R212）→ 班中 `2ba847be`（audio/plat/menu-e0165 三取证窗先落，对局台账未动）。任务书令「顺延取号、先落保号」：开工实读 **HEAD** 台账末节=R212、R213 全库零认领 ⇒ 认领 **R213**（盘面对局台账为陈旧基删除形〔少 R207–R212 共 55 行〕，一律以 `git show HEAD:` 为准；提交前重读 HEAD 末节核定）。目标二进制双匹配：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（`testdata\WarcraftIIIFrozenThrone` sha256 实跑核）。

任务书前提勘正（以证据与实读为准）：任务书写「e0313.md 现为在途取证窗 FHDRV-EV6 的 M 件」——开工实读 FHDRV-EV6 已提交（`3b2f62f9`），`docs/evidence/e0313.md` 盘面相对 HEAD 零他窗增量（i/lf w/crlf 检出形），本窗对该档仍只做纯增量追加。

## 目标

纯消费 `docs/evidence/e0313.md` 增补（FXENV-EV3，R121）D 节＋F 节契约表 **E13**——贴花复用表 `[coll+0x14]` 四链：

- ① create LIFO 尾弹（`[coll+0x18]≠0 ⇒ eax=[array+(count−1)×4]`、count−1 回写 0x6f713d30..7c）
- ② 装填失败回推（`FUN_6f7290b0` 返 0 ⇒ 槽号回推表尾 0x6f713ddc..e1d＋`or eax,-1` 返 −1）
- ③ destroy 无条件压尾（`FUN_6f736910`：h==−1 直返／`cmp h,[coll+8] jae` 无操作／释放后索引无条件压表尾 0x6f73695d..6d＝双销别名怪癖字节站）
- ④ 完结压下标（`FUN_6f7426d0` 压当前记录下标 0x6f74275a..69）

表语义＝存槽号非指针；空表路径＝新槽 `idx=[coll+8]++`（记录数组经 `FUN_6f733c10` 对齐增长、0x50B 记录 ctor `FUN_6f70cb70`）。入口链：CreateUbersplat native `0x6f1dee80→FUN_6f76d800`（SLK 行解析双失返 −1，不触表）→`FUN_6f713ca0`（9 栈参）；DestroyUbersplat native `0x6f1df7f0→FUN_6f76f020→FUN_6f736910`。

## 证据 ID 与依赖

- 主证：E-0313 增补（FXENV-EV3）D／F 节（e0313.md L308–313／L328）＋`evidence/summaries/e0313c-fxenv-ev3-static.txt` §7 八钉（76/76；LF 归一 sha256 `283b08dbadb8a28295f579e3cbd4b87518e784179f5bf9b038d22cbe76a42d38`）。
- 行为向量（真字节）：E-0313 原班 emu D2（`evidence/summaries/e0313-fx-env-emu.txt` L212–220；90/90；sha256 `1483ba5a8c2e05aa883f151534a1256e58c7f417b6445ef817652ab574a5aa1b`）＋探针 `evidence/parsers/probe_e0313_fx_env_emu.py::section_d_ubr`（d2_create_fail／d2_slot_reuse_no_cap／d2_destroy_alias 三检）。
- 查库命中即引（零重复取证）：
  - E-0300 增补十五（SPLAT-EV2）§A.1：`FUN_6f7426d0(mgr, dt)`**逆序 count−1..0 遍历**、完结下标压空闲栈 `[mgr+0x14..+0x20]`；建站 `FUN_6f7290b0` 全式。
  - E-0300 增补十六（SPLAT-HOST-EV）C8：`evidence/summaries/e0300-splat-host-ev-static.txt`「[mgr+8] 计数逆序 × [mgr+0xc] 数组 → 6f73ec80；返 0→[mgr+0x14] 空闲栈压尾，尾数 [+4]++ / 容量按 2 幂 0x40」（67/67；sha256 `b1b8ca3e96b0161c94697f6d2f68a063a7f5e8acc8cd742275401f8f2f281a86`）；C5：`FUN_6f736750` 八调用站含 `0x6f732bae`。
  - 在库 raw：`evidence/raw/out-20261117142610-job-w3f8.json`（`FUN_6f713ca0`／`FUN_6f713250` Ghidra 伪码）＋`out-20261117091705-e0264-i-corpse-shadow-kv8g.json`（`FUN_6f76f020`）。
  - 渲染侧同引擎体既有消费：`crates/war3/src/render/ubersplat_mgr.rs`（SPLAT-W5；`CTerrainUberSplats::advance` 已逆序、`UberSplatRecord::init` 已带旧槽释放）。
- 开工定谳（在档探针复跑，零新取证）：EV3 static `--check` 76/76 EXIT=0；EV3 emu `--check` 37/37 EXIT=0；原班 emu 裸跑 90/90 sha256 `1483ba5a…`＝在档。日志 `.local/fhdecal-w/p_*.log`。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR。

## 文件面

- `crates/war3/src/world_runtime/fx_env/image_splat.rs`（贴花域承载；四链对齐）
- 新套件 `crates/war3/tests/battle_fx_env_e0313e.rs`
- 既有套件按证翻面：`crates/war3/tests/battle_fx_env_e0313b.rs`（e8 宿主链注记「按记录序遍历」）
- 共享档：`docs/evidence/e0313.md`（认领块＋消费注记十四）＋`docs/EVIDENCE.md`（E-0313 行开发/增补列 token）＋`docs/TRACKS.md`（TR-BATTLE 链头 R213 段＋台账末节索引行）＋`.zcode/plans/battle-parity-ledger.md`（R213 节）——四件 BLOBFILE 自提交时 HEAD 字节构造（e0313／台账＝纯 LF blob；EVIDENCE／TRACKS＝纯 CRLF blob，CR 守恒＋单锚唯一预验）；增量先落 `.local/fhdecal-w/` 独立件再机械拼装。

## 他窗在途件（零触碰零卷入）

`crates/war3/src/glue/{evtrt/timers,lansession,maplist,teamsetup,textarea}.rs`、`glue/textarea/{anchors,geometry,layout}.rs`、`menuflow/lan/**`、`menuflow/runtime.rs`、`tests/menu_chat_hist_e0325.rs`、`tests/menu_lan_e0325.rs`、`docs/evidence/{e0278,e0325,e0336}.md`、menu 台账、`.zcode/plans/menu-*`。

## 查库定谳（产品 vs 证据，逐链）

| 链 | 引擎（证据） | 产品 `fx_env/image_splat.rs`（开窗实读） | 裁定 |
|---|---|---|---|
| ① create 弹尾 | `edi=[coll+0x18]`；≠0 ⇒ `idx=arr[count−1]`（0x6f713d37 `8b00`）、count−1 回写（0x6f713d7c）；=0 ⇒ 新槽 `idx=[coll+8]++`＋ctor | `ubersplat_free.pop()`＝Vec 尾弹；空则 `len` 新槽 | **对合** |
| ①′ 弹槽重装 | `FUN_6f7290b0` 入口 `call FUN_6f732ba0`（0x6f7290bd）：记录已有旧图像槽 ⇒ 先 DestroyImage 并置 −1（本窗只读直读所见；**证据库未成文登记**，仅 C5 站址＋渲染侧产品注释） | `create_ubersplat` 整记录覆写，**不释旧图像槽** | **不符但证据未成文→登记未决 U-E13-1，不写**（别名流第二次 create 可达：引擎重得同一图像槽，产品泄漏旧槽另起新槽） |
| ② 失败回推 | `FUN_6f7290b0` 返 0 ⇒ `arr[count]=idx; count++`（0x6f713e1d `890491`）＋`or eax,-1` | `ubersplat_free.push(slot); return -1` | **对合** |
| ③ destroy 压尾 | `FUN_6f76f020` `cmp ecx,-1; je ret`；`FUN_6f736910` `cmp ebx,[esi+8]; jae ret`；`FUN_6f736350` 后 `arr[count]=ebx; count++`（0x6f73696d `891a`）无条件 | `handle<0‖>=len` 早退；有图像则释放置 −1；无条件 `push` | **对合** |
| ④ 完结压下标 | `ebx=count; dec ebx; …; call FUN_6f73ec80; test eax,eax; jne skip; arr[count]=ebx; count++（0x6f742769 `891c91`）; test ebx,ebx; jne loop`＝**逆序 count−1..0**（E-0300 增补十五 §A.1＋增补十六 C8 在库；本窗只读直读复核一致） | `for idx in 0..len`＝**正向下标序** | **不符→修**（同帧多条完结的压尾序相反 → 后续 create 句柄序相反） |
| 推进核（E8 面，非 E13） | `FUN_6f73ec80`：单次加 ticks 后同帧顺序复判三态（E-0300 增补十五 §A＋执行台 E3b 在库）；`jmp 0x6f73ecf5` 跳过的是暂停冻结写、非 decay 判断 | `advance_ubersplat` 按入口相位 `match` 不级联 | **不符、证据在库闭合，但属 E8／S-EV2-1 面非本窗契约→登记 U-E13-3，不写** |

④ 任务书写「E8 已接、核对其形与 D 节一致即可、已落面不改」；核对结果＝压下标一事一致、**遍历方向与在库证据（E-0300 增补十五 §A.1＋SPLAT-HOST-EV C8）不一致**——证据档优先于任务书（公共纪律「冲突时以证据档为准并在任务记录注明」），按证修正并以此窗新套件钉死。①′ 与推进核两处同属「核对中发现的不符」，分别因「证据未成文」与「非本窗契约」登记不写。

## 证据契约与验收向量（写码前定稿；期望值来源＝EV3 D 节／static §7／D2 emu／C8，非实现输出）

产品承载＝`ImageSplatManager`：`ubersplats: Vec<UbersplatRecord>`（＝`[coll+8]` 计数／`[coll+0xc]` 记录数组，下标即槽号）＋`ubersplat_free: Vec<usize>`（＝复用表 `[coll+0x14]` {容量,计数,数组}，元素＝槽号）。四链与引擎体逐站对位：

- ① `create_ubersplat`：`ubersplat_free.pop()`＝`eax=[array+(count−1)×4]`（0x6f713d37 `8b00`）＋count−1（0x6f713d7c `897b18`）；空则 `len` 新槽＝`idx=[coll+8]++`。行缺失（SLK 双失）在触表之前返 −1（`FUN_6f76d800` 0x6f76d82d）。
- ② 装填（内建图像创建）失败 ⇒ `ubersplat_free.push(slot)`＝0x6f713e1d `890491`，返 −1＝`or eax,-1`。
- ③ `destroy_ubersplat`：`h<0 ‖ h>=len` 早退＝`cmp ecx,-1; je`（0x6f76f020）＋`cmp ebx,[esi+8]; jae`（0x6f73691a `3b5e08`）；有图像则释放置 −1＝`FUN_6f736350`；其后无条件 `push(idx)`＝0x6f73696d `891a`。
- ④ `advance_ubersplats`：**逆序** `count−1..0`（C8；环 0x6f7426db `mov ebx,[esi+8]`／0x6f7426ea `dec ebx`／0x6f74276e `jne`）逐记录推进，返 0 ⇒ 压当前下标＝0x6f742769 `891c91`。

| 向量 | 输入 | 预期 | 来源 |
|---|---|---|---|
| V-E13-1 | 新管理器连建 4 | 句柄 0,1,2,3；free 空；len=4 | D 节空表路径；D2「否则追加新记录」 |
| V-E13-2 | 销 0、2、1 后连建 4 | free=[0,2,1]；句柄 1,2,0,4 | D 节「LIFO 尾弹／最近释放槽最先复用」 |
| V-E13-3 | 建 0..4 后建 BADX、建 NOPE、再建 | −1／−1／5；BADX 后 len=6、free=[5]；NOPE 不触表（[count,free]=[6,1]）；rec5.image_slot=5 | D2 d2_create_fail＋d2_slot_reuse_no_cap(a) |
| V-E13-4 | 再连建 130 | 句柄 6..135；len=136 | D2 d2_slot_reuse_no_cap(b)「无固定上限」 |
| V-E13-5 | Destroy(135) | rec135.image_slot=−1；image(135).flags=0xA；tex_release_count +1；free=[135] | D2 d2_destroy_alias(a) |
| V-E13-6 | 再 Destroy(135) | free=[135,135]；tex_release_count 不变 | D2 d2_destroy_alias(b) 双销怪癖 |
| V-E13-7 | Destroy(500)、Destroy(−1) | free 仍 [135,135] | D2 d2_destroy_alias(c)＋0x6f76f020 |
| V-E13-8 | 连建两次 | 句柄 135、135；free 空；rec135.start_color=pack(5,6,7,8) | D2 d2_destroy_alias(d) 别名 |
| V-E13-9 | 句柄边界 | ubersplat(−1)=None、ubersplat(len)=None、ubersplat(0)=Some；未知名返 −1 | D2「句柄=槽号，−1=空」 |
| V-E13-10 | 单条完结 | free=[该下标] | EV2 E8／E-0300 E3b 同形 |
| V-E13-11 | 下标 1、3、4 同帧完结（count=6） | free=[4,3,1]；其后连建得 1、3、4 | E-0300 增补十五 A.1＋C8「逆序」（**静态源，无 emu 多条向量**） |
| V-E13-12 | native 桥 | CreateUbersplat 返槽号；DestroyUbersplat(−1) 空操作 | 入口链 native 0x6f1dee80／0x6f1df7f0 |

站钉（字节站对拍）＝static §7 八行机械解析对 Game.dll（sha256 身份钉）；④ 方向另以 C8 摘要行文字＋环三站字节为机械锚。

## 未决项

- **U-E13-1（弹槽重装的旧槽释放未在证据库成文）**：`FUN_6f7290b0` 入口 `0x6f7290bd call 0x6f732ba0`（体 0x6f732ba0..0x6f732bbb：`[rec+0x2c]!=-1 ⇒ push [rec+0x2c]; ecx=[rec]; call FUN_6f736750; [rec+0x2c]=-1`）＝弹出的槽若仍持旧图像槽先释放再重装；在库只有 C5 的调用站址 `0x6f732bae`（无宿主归属）与渲染侧产品注释（`render/ubersplat_mgr.rs` `init`），无成文登记。可达路径＝双销别名流第二次 create（V-E13-8 的 h9）：引擎释旧后 `FUN_6f713250` 首空扫描重得同一图像槽，产品 `fx_env` 侧整记录覆写不释旧槽（泄漏一枚 0xa0 槽＋纹理引用）。按「证据空洞登记未决、不写」处理：本窗不改 `create_ubersplat`，V-E13-8 对 h9 的图像槽号不作断言。补录面＝`0x6f7290bd`／`FUN_6f732ba0` 体（零桥 2 站即可闭）。
- **U-E13-2（装填失败出口的记录态）**：引擎失败出口前已写 `+4=0`、`+0x4c`、`+0x48`、两段色差、`+0`（0x6f7290d8..0x6f7291b8，E-0300 增补十五 §A 建站体序），色与 tick 不写；产品失败路径记录原样。该态只在图像槽=−1 期间存在（不进推进、无有效句柄；别名流下的陈旧句柄经 Reset/Finish 只改写该死记录自身字段、不外溢）＝不可经 native 观察，本窗不改，登记。
- **U-E13-3（fx_env 推进核无同帧级联）＋勘误候选（E-0313 EV2 C 节，归归属窗）**：写 V-E13-10 时直读 `FUN_6f73ec80` 定谳——`jmp 0x6f73ecfd`（0x6f73ecf5）目标**即** decay 判断（0x6f73ecfd `cmp [esi+0x4c],2`），跳过的只是其后的暂停冻结写（0x6f73ecf7..fa）；即单次加 ticks 后同帧顺序复判三态（与 E-0300 增补十五 §A「同帧级联穿透」及执行台 E3b〔dt=3.5s、birth 256／pause 512／decay 128 一帧销毁〕一致）。EV2 C「相位切换后 jmp 跳过 decay 判断＝切换帧不连推 decay」与 T2.v3 注释＝机理误归（可观测量「+4=768 停」仍成立：tick 已在首态消耗；T2 十四向量与级联读法全相容）。产品 `advance_ubersplat` 按入口相位 `match` 不级联＝与引擎及渲染侧 `UberSplatRecord::advance` 不一致（帧宿主第一站 dt=5.0f 定步、或相位时长短于帧 dt 时完结帧不同）。属 E8／S-EV2-1 面非 E13：本窗不改，V-E13-10 以 decay 态完结记录承载（两模型结论一致）；补正走 EV2 C 勘误登记→消费窗（证据在库闭合，零新取证）。
- 复用表容量增长（C8「容量按 2 幂 0x40」）＝`Vec` 容量实现细节，无观察差，不建模。
- 对局台账末节索引行（`docs/TRACKS.md`「台账末节索引」表）盘面停在 R125＝既有陈旧面（R126 起对局线各窗沿先例只改 TR-BATTLE 概览行链头），本窗不动，归文档账目窗。
- 查库工具坑（已入收尾记忆候选）：本机 `grep` 是 ugrep 包装函数，对 `docs/evidence/*.md` 多文件返回假阴性零命中；库检索一律 `command grep`。

## 实现范围（定稿）

- `crates/war3/src/world_runtime/fx_env/image_splat.rs`（唯一行为改动一处）：
  - ④ `advance_ubersplats`：`for idx in (0..self.ubersplats.len()).rev()`＋文档注记重写（环站 0x6f7426db／0x6f7426ea／0x6f74276e、压站 0x6f742769、E-0300 增补十五 §A.1／C8 权威）。
  - ①②③ 行为零改动：`ubersplat_free` 字段文档（复用表＝`[coll+0x14]`、存槽号非指针）＋`create_ubersplat`（E13 ①②站址）／`destroy_ubersplat`（E13 ③站址）文档注记。
- 新套件 `crates/war3/tests/battle_fx_env_e0313e.rs`（rustfmt 后 801 行，七测）：`e13_evidence_identity`（三摘要 LF sha256＋尾行计数＋D2／C8 钉行）／`e13_station_pins_static_s1_s7`（详情档 E13 契约行与 D 节四站段在档＋§1 五函数首指令字节门＋§7 八行机械解析对 Game.dll＋两处 `e8` call 目标）／`e13_c1_create_lifo_tail_pop`（V-E13-1／2）／`e13_c2_fill_fail_pushback_returns_neg1`（V-E13-3）／`e13_c3_destroy_unconditional_push_alias_quirk`（V-E13-4..9）／`e13_c4_completion_pushes_index_reverse`（V-E13-10／11＋环站字节锚）／`e13_entry_chain_natives`（V-E13-12）。
- `crates/war3/tests/battle_fx_env_e0313b.rs`：e8 宿主链测试的文档注记按证翻面（「按记录序遍历」→「逆序 count-1..0」），断言零改动。
- 共享档四件 BLOBFILE（增量先落 `.local/fhdecal-w/`，`build_blobs.py <base>` 自提交时 HEAD 现取构造，锚唯一＋行尾形守恒＋字节增量算术三断言）。

## 验证结果（实际输出；全量未跑——多窗口令 2026-12-05）

- **正式读数＝完整隔离树**（`git -c core.autocrlf=false archive HEAD=063c7af4`＋本窗文件叠加、独立 CARGO_TARGET_DIR、testdata Junction、冷编 2m15s／96 单元、零 LNK1104；`.local/fhdecal-w/iso-full-test.log`）：
  - `cargo test --workspace` 12 套件 **151 passed / 0 failed / EXIT=0**＝battle_fx_env_e0313 8／b 8／c 6／d 12／**e 7（新套件）**＋world_entry_fxhost_e0231_e0313 27＋render_splat_gpu_e0300 5／render_splat_w_e0300 21／render_frame3d 13／battle_upres_e0264 24／native_coverage_audit_e0211 15＋evidence_index_format 5（`iso-full-summary.out`）。
  - `cargo check -p war3 --all-targets` EXIT=0（1m27s、零 error、触及面零新告警；`iso-full-check.log`）。隔离树跑完已按配方拆树（先删 Junction 再扫 reparse point＝0 后删目录，主 testdata 完好）。
- **主目录共享 target 定向实跑（参考数——含他窗 FHHOST-W 在途态）**：新套件首跑 **7/7**（编译红一自纠＝测试件漏 `use NativeBridge`；`test-e-r2.log`）＋同域 11 套件 **146/0**（`test-regress-r3.log`，首跑 LNK1104〔e0313e exe〕一轮 `--no-run` 收敛）＋check EXIT=0（`check-war3-all-targets.log`）。
- **变异自证**：`advance_ubersplats` 临时改回正向遍历 ⇒ `e13_c4_completion_pushes_index_reverse` 红（`[0,1,3,4]`≠`[0,4,3,1]`，`test-e-mutant-forward.log`），恢复后绿（字节级还原核验）。
- rustfmt：触及三件 `--edition 2021 --check` 全过（`image_splat.rs`／`e0313b.rs` CRLF 检出件 CR 守恒、新套件纯 LF）。
- **开工定谳**：EV3 static `--check` 76/76、EV3 emu `--check` 37/37、原班 emu 裸跑 90/90 sha256 `1483ba5a…`＝在档（`p_*.log`）。
- lib 单测：ubersplat／fx_env 面无 in-file 测试（`image_splat.rs`／`fx_env/mod.rs` 零 `#[cfg(test)]`），未另跑 `--lib`。

## 号位与班中竞速（实记）

班中 HEAD 前移链：`3b2f62f9`（开工）→ `2ba847be`→`063c7af4`（audio／plat／menu-e0165／CHAT-HIST2，均他轨）→ `356cb31a`（**FHHOST-W**，22:35 起在途改 `world_entry/**`、00:59 落库）。FHHOST-W 读到本窗在途认领（任务记录自述 R213／注记十四）后**顺延实取 R214／消费注记十五**（先落保号、后到让号；其台账节 R214 与 e0313.md 认领块均明文登记「FHDECAL-W 自述认领 R213＝本窗顺延实取 R214」）＝本窗 **R213／注记十四** 号位成立，且其提交把共享档基点前移——本窗四 blob 按新 HEAD（`356cb31a`）**按号位插入**重造：台账 R213 节插于 R212／R214 两节之间、注记十四插于其注记十五之前、认领块插于 FHDRV-EV6 与 FHHOST-W 两条之间、TR-BATTLE 链头 R213 段插于 FHHOST-W 段与 ⓪R212 段之间（`build_blobs.py` 锚唯一＋行尾形守恒＋字节增量算术断言；`verify_blobs.py` 行级 difflib 复核＝各恰一处 replace/insert、CR 守恒）。另：FHHOST-W 的提交带走了本窗盘面上未提交的 e0313.md 认领块直列编辑（工作树被其提交重写）——本窗增量自始落 `.local/fhdecal-w/` 独立件（FHDRV-W3 先例），blob 自 HEAD 现取构造＝零损失。
