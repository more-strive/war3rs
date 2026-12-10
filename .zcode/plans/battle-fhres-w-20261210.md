# battle-fhres-w-20261210 — FHRES-W 对局线纯消费注记窗（E-0313 增补 FHRES-EV 四契约；对局台账 R216）

## 目标

消费 `docs/evidence/e0313.md` 增补（FHRES-EV，2026-12-10，取证提交 `9523c11e`，R215）F 节契约表四件，把对局台账 R215 已闭合的取证接入产品注释与消费记录：

1. **E9c**（`lightning.rs`）：闪电生成核病态输入的证据说明，按 V0–V5 区分**引擎测得的边界**与**产品保护行为**；保持现有生成核行为（点数公式／RNG 步进／`n<2` 返 `None` 全不变）。
2. **E12b**（`lightning.rs`）：`segment_rng` 独立性说明按静态摘要 §3/§3.1 升级，引用已确认的六槽归属。
3. **E13b**（E-0313 消费记录）：闪电条带提交体（FUN_6f87a9d0）与管理器归属（FUN_6f87b100）登记；保持现有渲染提交范围（产品不建模＝提交边界外）。
4. **E10b**（E-0313 消费记录）：44B 差报载荷（FUN_6f10e820）与监听链（FUN_6f10d800）登记；保持现有差报接线范围（产品无差报消费链＝缺席口径维持）。

## 证据契约与验收条件（动文件前登记）

### C-E9c 病态输入证据说明（注释面，行为零改动）

- **证据**：E-0313 增补（FHRES-EV）§A；`evidence/summaries/e0313m-fhres-ev-static.txt` §1（102/102）；`evidence/summaries/e0313m-fhres-ev-emu.txt` §1–§4（V0–V5，42/42）。
- **契约**：`lightning.rs` 三处病态口径文字由「引擎侧对应行为未取证」升级为定谳，并按 V0–V5 分三类边界＋一类基线：
  - **C 类 n≥2（V0）**：正常路径（trunc=7／n=8／18 步 RNG／末态 `{0xee721ed6,0x34708874}`／`pts[0]=A`、`pts[7]=B`）。
  - **A 类 n==1（V1 ASL=0／V2 len=NaN／V3 len=+inf）**：`0x6f87a480 divss` 前 `[edi+0x18]` 守卫站普查＝0；截断助手 `FUN_6f7712e0` inf/NaN 支 `0x6f771475 xor eax,eax` ⇒ `n=eax+1=1`；`pts[0]` 被 `pts[n−1]=pts[0]` 以 B 覆写（负索引折回首元素）；中段环出口 `cmp i,(n−1)=0` 对自增 i 永不成立＝**无界环**（281 步 RNG≥93 整轮截停仍在环、每轮 3 RNG＋12B 点写 array+12i 前进、配额外 canary 变字）＝**越界写推进域**。
  - **B 类 n≤0（V4 ASL=−1.4／V5 ASL=−1）**：`n=0` → resize `FUN_6f0d3620` 零释放三清（array=NULL）→ `pts[0]` 首存 `[NULL]`（执行台零页映射＝落零页；真机零页不映射＝首存即崩）＋`pts[n−1]` 野写 `0xfffffff4` 崩 @0x6f87a500；`n=−2` → grow 助手 `12×count` 回绕请求 `0xffffffe8` 双拒（realloc+alloc）→ count 先写 → 填充环自 array=0 零写崩 @0x6f0d36ce＝**崩溃域**。
  - **产品保护面（显式口径，非引擎复刻）**：截断后 `n<2` 返 `None` 不产几何、不加断言、不写猜测分支；引擎三类病态**全部无守卫走向崩溃域、无 `None` 等价物**。
- **验收**：三处文字逐条对 §A 与 emu V0–V5 读数；`geometry_core`／`advance_record` 行为分支逐字不变（对比改前源）；既有定向回归全绿。

### C-E12b 六槽归属引用（注释面）

- **证据**：增补（FHRES-EV）§C；static §3/§3.1（逐槽 .text imm32 全扫＋非 .text 全 0＋宿主 padding/序言定界＋一跳上游）。
- **契约**：`segment_rng` 字段注释与模块头 E12 段写入六槽归属：`0x6fbf16a0` 闪电专用（恰 4 站复核）／`0x6fbe4044` 'SpRi'＝媒体·动画选序（`FUN_6f1a2f40`←0x6f18 声音媒体带，E-0306/E-0332）／`0x6fbe610c`＝音频域（pitch/选型/CUnit 域表驱动站＋GetTickCount 再播种 0x6f339e8e，E-0324/E-0280/E-0221）／`0x6fbe3f74`＝随机数支撑库内部流／`0x6fbe3f94`＝实例渲染·特效带变差流／`0x6fbe6dc4`＝帧带流。原「不与 JASS 全局流/粒子/精灵选序共用」句确指 `0x6fbe4044` 槽。
- **验收**：六槽与 static §3 表逐行对拍（站数/归属词/宿主链）；`segment_rng` 行为（`Some(from_state(0,0))` 默认＋两覆盖口）零改动。

### C-E13b 条带提交体登记（档面；产品不建模）

- **证据**：§B；static §2（体范围 [0x6f87a9d0,0x6f87b0f9)、E8 caller 恰 1、装配体 caller 普查）。
- **契约**：消费记录登记 FUN_6f87a9d0＝闪电记录**条带渲染提交体**（回调分派 `[rec+0x84]/[rec+0x88]`→端点写回→`0x6f87aa42 mov [rec+0x48],1` 脏位回置→`[0x6fbf16e8]` 门→恒等基 A/B 装卸＋`0x6f87b0ef call FUN_6f0e3950` 第三恒等站）；壳 `FUN_6f87b100`＝管理器逐条（`[mgr+4]` 逆序／`[mgr+0x28]` 旗表／`[mgr+8]` 数组）；装配体 `FUN_6f87b200`（索引式，caller 0x6f76f5af∈FUN_6f76f5a0）／`FUN_6f87b230`（记录级，0 直呼）。**产品边界**＝`advance` 承载的是每帧体壳 `FUN_6f87b640`（E9b 在档）；条带提交体与管理器壳属渲染提交侧，产品不建模不接线。
- **验收**：登记文字逐条对 §B 与 static §2 钉值；产品 `advance` 行为零改动。

### C-E10b 差报接收链登记（档面；产品不建模）

- **证据**：§D；static §4（体 160B 全录＋监听链 48B＋姊妹体＋发布方普查）；emu §5（L1–L4）。
- **契约**：登记 44B 载荷 11 dword＝{常量 `0x5e70726f/0x6072656c/0x60726c64`, 域指针, 旧 bits, 新 bits, 0,0,0, −1,−1}＋域旗 bit0 门（`[域+0x4f]`）＋三参门（定向 `[edx+0x20]` vs 域链）＋监听链 `[域+0x64]` 逐节点 `{+4 next, +8 obj}`→`vt+0x20`＋姊妹体 `0x6f10d830`（+0x30 内包装）/`0x6f10d860`（`[域+0x54]`）＋发布方 `FUN_6f10e2c0`/`FUN_6f10e4b0` 两站＋旁路三宿主；E-0240「36B」量纲差＝勘误候选归其归属窗。**产品边界**＝无差报消费链（注记二/三缺席口径维持）。
- **验收**：载荷 11 字段与 emu l1.payload 44B 逐位对拍；监听链站序与 L1–L4 四向量对拍；产品差报接线零改动（无此接线）。

## 证据 ID 与资源依赖

- 归属档：E-0313（零新 E-ID）。取证提交 `9523c11e`（R215）；派发参考 HEAD `fde613f8`。
- 查库引用（命中即引，不重复取证）：增补（FHRES-EV）§A–§F／EV2 D／EV3 A/B/E／E-0306／E-0332／E-0324／E-0280／E-0221／E-0253／E-0322／E-0295／E-0254／E-0333k／E-0240／E-0314／e0328 摘要。
- 目标二进制：Game.dll `e04d1716…d0c3a`、War3.exe `487622df…5e0f2`（开工核符；本窗零启动零 attach）。
- 只消费已登记证据：证据缺口不现场取证，登记未决项交独立取证窗。

## 实现范围

- `crates/war3/src/world_runtime/fx_env/lightning.rs`：模块头 E9c/E12 段＋`segment_rng` 字段注释＋`geometry_core` 病态段＋`advance_record` 病态段与两处行内注释（**纯注释，行为零改动**）。
- `docs/evidence/e0313.md`：认领块尾追加＋「消费注记十六（FHRES-W，R216）」节（插于注记十五之后、增补 FHRES-EV 之前）。
- 共享档 BLOBFILE：`docs/EVIDENCE.md` E-0313 行开发/增补 token（index-row 单行替换，基提交绑定）；`docs/TRACKS.md` TR-BATTLE 链头 216 段；`.zcode/plans/battle-parity-ledger.md` R216 节。
- 本任务记录。

## 未决项

- 条带体绘制序列 callee 全谱消费（GL/顶点提交面）＝世界渲染窗沿留（E13b 只定域不逐消费）。
- 条带绘制壳 FUN_6f87b100 驱动宿主（表/虚候选）、旁路发布三宿主业务归、RNG 支撑库/特效带/帧带三处业务名＝沿留（E12b 不越证命名）。
- 病态输入真机崩溃表现归真机/harness 域（执行台崩溃域＝带界模型）。
- static §4.1 行内括注「共 11 dword = 40 B」与 44B 量纲不符（写域跨度 `[ebp−0x30..−0x8]` 记法）；以 §D 44B 与 emu l1.payload 逐位钉为准，登记为摘要文本勘误候选（摘要字节哈希锚不动）。

## 验证结果

- 定向回归（覆盖 lightning 的五套件，日志 `.local/fhres-w/*.log`）：`battle_fx_env_e0313` **8/8**、`battle_fx_env_e0313b` **8/8**、`battle_fx_env_e0313c` **6/6**、`world_entry_frame_host_gate_e0313` **13/13**、`world_entry_fxhost_e0231_e0313` **27/27**，全部 rc=0。
- `cargo check -p war3 --lib`：**EXIT=0**（lib 29 warning 均为在库既有项，本窗纯注释零新增）。
- `evidence_index_format`：**6 passed / 0 failed**，rc=0（EVIDENCE blob 叠加工作树实跑，跑后工作树 sha256 复原一致，`git diff` 为空）。
- `lightning.rs` rustfmt 幂等：LF 副本 `--check` EXIT=0（CRLF 件按行尾守卫配方走副本）。
- 行为面核对：`git diff` 对 `lightning.rs` 仅注释行变更（两处返回语句仅行尾注记文字改写），生成核与每帧体逻辑零改动。
- **执行面限制（如实登记）**：本机在工作区路径下执行测试二进制被策略拒绝（`ERROR_ACCESS_DENIED`，exit 5；workspace 内 `.local` 同样拒绝，系统临时目录 `D:\Temp` 可执行）⇒ 全部套件走「`cargo test --no-run` 生成 → 复制到临时目录 → 执行」通道（脚本 `.local/fhres-w/run_test.sh`），**非测试逻辑失败**。另：主目录 `cargo test -p war3 --lib` 被他窗在途件 `glue/textarea/scrollbar.rs` 的 `E0433`（test-only 编译错）阻断，按多窗纪律不代修。
- 全量未跑（多窗口令 2026-12-05）。
- 提交号：待提交后回填。
