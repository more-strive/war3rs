# W3ELEG-W mapload 线 w3e 旧版 tile 消费窗（2026-12-10）

## 目标

消费 E-0300 增补十九 §A/§F 的落码契约 **SD-EV-1**（SPLAT-DEFER-EV，w44 第51轮，2026-12-09）——`mapload` 旧版 W3E tile（v3..v10）独立解码入口。`mapload/w3e.rs::parse_w3e_terrain` 现状＝头全版本可读、正文只解码 v11；本窗按 `FUN_6f7438d0` 转录旧版专用 tile 读法并建模主循环（`FUN_6f733490`）已证独立步骤（线性 idx 打包、tileset 钳制）。世界渲染台账占号第 56 轮（55=PRE2DT-W 已落库；提交前重读台账末节核定）。安装档 SLK 接线、旧图原点、GPU、对局宿主与 SD-EV-2/3 留对应窗口；`render` 侧旧图进对局门控（`TileLayout`/`build_terrain_mesh`/`from_w3e` 的 v<11 拒绝）零触碰。

## 证据 ID 与资源依赖（查库先行，零重复取证）

- 权威面＝`docs/evidence/e0300.md` 增补十九 §A（`FUN_6f7438d0` 逐版本流步长定谳＋执行台四档）＋§C（`[terrain+0xf0]`＝地面 tileset 条目计数——钳制上界语义）＋§F SD-EV-1。
- 摘要＝`evidence/summaries/e0300-splat-defer-ev.txt` sha256（LF 归一）`eae15f954e78bb3fdad416ed1f7a04b516e71af052e29e923883639c51661805`，136/136 PASS——B1 体级钉 143 条＋10 关键钉／B2 步长六档／B3 四版本档装载面／B4 钳制上界保持／B5 四版本档 28B 记录逐字段零不符／B6 nibble 全谱钳制／B7 v10 word12 直读位保真／B8 v11 BootyBay tile0 真式对照。
- 原始伪码（第一通道复核）＝`evidence/raw/out-20261113023843-e0212d15d-w3e-tilefields-rj0d.json`（E-0212 刀15；`FUN_6f7438d0`/`FUN_6f72b110` 模板/`FUN_6f04d490`/`FUN_6f7712e0`/`FUN_6f04d520`）与 `evidence/raw/out-20261113022611-e0212d15c-w3e-readers-lni3.json`（`FUN_6f733490` 主循环：宽高读→w−1/h−1→逐 tile 模板+读体+idx 打包+钳制→28B 存储步长 0x1c）。
- 执行台（向量机械源）＝`evidence/parsers/probe_e0300_splat_defer_ev.py`（`make_w3e_old`/`make_tile_old`/`model_tile_old`；与执行台互独立、120/120 双跑同哈希）＋在档台架 `e0300_shev2_rig.py`（真 `FUN_6f733490` 字节执行；本窗零改动复用口径）＋`e0300_shev2_models.py`（28B 记录模板 f32 0/0/1.0@0x10/14/18）。
- 交叉锚＝`docs/evidence/e0212.md` 刀15（w3e 引擎读序/v11 7B/`W3eTerrain` 头语义）＋ `mapload/w3e.rs`/`mapload/fmt.rs`（`FmtCursor`/`MapFmtError` 单源）＋ `crates/war3/tests/mapload_e0212.rs`（六图 v11 走查＝B8 v11 等价门）＋ `render/terrain_e0212`（v<11 拒绝门回归）。
- 目标身份（开工实核一致）＝`War3.exe` sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、`Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata\WarcraftIIIFrozenThrone）。
- 旧版真图语料：**无**（六图恒 v11；E-0212 刀15「旧版 stride 语料未取」）——本窗验收全部走台架同源合成流，如实登记。
- 纯消费：零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 证据契约（SD-EV-1 全量；钉值机械引用）

1. **版本门与步长**（增补十九 §A 定谳表）：v3=23B／v4=27B／v5=v6=v7=31B／v8=v9=21B／v10=13B（摘要 B2 六档 + §A 表八档）。分支构成＝flag（v<10 读 u32 低字节、v≥10 u8）＋byte9 混入源（同版型）＋rec[0]（v<8：3×f32 打包；v≥8：u32 直写＋u16 符号扩展 <<18 写 rec[1]）＋byte10 三字节（lo/hi/b9hi）＋word12（v4..v9：u32 槽取低 word；v10：word 直读；v3 不读）＋行号 f32（仅 v5..7）。
2. **byte8 真式**（§A＋ERRATA-W）：模板 0xEF，`byte8 ^= (byte8 ^ flag_byte) & 0xF`（xor 自逆）⇒ `0xE0|(flag&0xF)`。
3. **byte9 真式**：模板 0，`byte9 = ((0 ^ b9src) & 0x1F) | ((b9hi << 5) & 0xFF)`（0x6f743935 `and al,0x1f`／0x6f743939 xor／0x6f743a1f `mov [edi+9],cl`）。
4. **byte10**：`(hi<<4)|(lo&0xF)` 直写 rec[0xa]（0x6f743a10）；模板 0xF0 被覆盖。
5. **v<8 rec[0] 三浮点打包**：`(((trunc((f1+32768)·(1/128)) << 9 | trunc((f2+32768)·(1/128))) << 14) | trunc((f3+2048)·4))`（u32 回绕；常量钉 0x6fa5954c/0x6f952108/0x6fa59544/0x6f9618b0；每步单精度＝执行台模型验证口径，伪码 in_XMM0=SSE 域）。**注意**：Ghidra 伪码折叠未显示常量施加站，以 §A 公式＋执行台 B5（120/120 真字节）为准。
6. **v≥8 rec[0]/rec[1]**：rec[0]=流 u32 直写（0x6f7439d7）；rec[1]=(i16 符号扩展) <<18（u32 回绕）。
7. **float→int 原语**＝`FUN_6f7712e0`：非有限/超 ±2^63 域 → 低双字 0x80000000；域内 → 向零截断取低双字（与 crate 单源 `cvtt::cvttss2si_i32` 的 32 位 cvt 语义在 [2^31,2^63) 带不同——本窗逐 FUN_ 转录不合并，CONVENTIONS §4.1 同例）。
8. **word12/byte13**：v4..v9 `FUN_6f04d490` 读 4B 取低 word 写 rec[0xc]（流值全保留含 byte13）；v10 `FUN_6f04d420` word 直读（位 0 可为 1——B7）；v3 模板 0。byte13=word12 高字节。
9. **主循环两步**（`FUN_6f733490`）：①线性 idx 打包全版本＝`rec[1] = (rec[1] & 0xFFFC0000) | idx`（0x6f733573..82）；②钳制＝`n_ts ≤ (byte8&0xF)` → `byte8 &= 0xF0`（0x6f73362c..40）。v11 的 rec[0] 浮点重打包不适用 v<11。
10. **28B 记录模板**（`FUN_6f72b110`）：rec0=0x80402000／rec1=0x80000000／rec[8]=0xEF／rec[9]=0／rec[10]=0xF0／rec[11]=0／rec[12..14]=0／rec[16]=rec[20]=0.0f／rec[24]=1.0f(0x3F800000)；记录数组步长 0x1c（1C）。byte14/15：模板未写（Ghidra 伪码级）＋执行台观测 0（unicorn 零初始化栈页）——产品取 0 并登记 UNPROVEN 注记，消费面禁读。
11. **钳制上界语义**（§C）：`[terrain+0xf0]`＝地面 tileset 条目计数（自定义图=流 id 数、字母图=Terrain.slk 该字母行数）——本窗以**显式输入** `tileset_count` 承载，不落 SLK 接线（SD-EV-3 归渲染窗）。
12. **v11 等价**（B8 面）：v≥0xb 引擎走 `FUN_6f743820`/v11 径——旧版入口拒 v≥11；v11 字节行为以既有 `mapload_e0212` 六图走查为回归门，零改动。

## 验收输入/预期（禁止取自本实现输出）

- **输入**＝探针 `make_w3e_old`/`make_tile_old` 机械转录的合成流（ver∈{3,5,8,10} 四档 2×2 与 16×1；B6 nibble 全谱 0..15×n_ts=6；B7 v10 word12∈{0x0000,0x0001,0xFFFF,0x8040}；步长补齐向量 v4/v6/v7/v9；截断面）。
- **预期**＝测试文件内独立 Rust 模型（转录 `model_tile_old`＋探针 B5 对拍逻辑），与产品输出对拍零不符；摘要钉值行（B5 四行「不符 []」、B6、B7 got 列表、B8）逐行复读＋LF sha256 钉。

## 实现范围

`crates/war3/src/mapload/w3e/legacy.rs`（w3e.rs 子模块；头四段式）＋`w3e.rs` 一行 `pub mod legacy;`＋`mapload.rs` 导出一行。承载：步长表 `legacy_tile_stride`／记录模板与 `W3eTileLegacy`（28B 字段+accessors+`record_bytes`）／主循环两步公开函数 `pack_linear_index`/`clamp_tile_nibble`／`FUN_6f7438d0` 读体转录／`parse_w3e_terrain_legacy(buf, tileset_count)`（头语义单源复用 `parse_w3e_terrain`；v<11 门＝`W3eLegacyError::NotLegacyVersion`；tile 截断＝`TileTruncated` 严格面沿 v11 例）。现有调用方公开契约/v11 字节行为/旧图对局门控零触碰。

## 未决项（登记不写猜测）

- U-LG1 byte14/15 真机栈值：模板未写＋执行台观测 0（零初始化栈页）；真机不确定，产品取 0，消费面禁读（证据面无读站）。
- U-LG2 `FUN_6f7712e0` 的 [2^31,2^63) 带低双字行为：伪码级 i64 低双字读法；该带无执行台向量，逐 FUN_ 转录沿伪码承载。
- U-LG3 v<8 三浮点打包舍入点（单精度每步 vs x87 扩展）：执行台向量域内两式同值；按模型单精度口径承载（伪码 in_XMM0=SSE 域旁证）。
- U-LG4 v6/v9 步长（31/21）：§A 定谳表分支构成推出；摘要 B2 未单列（探针只跑 3/4/5/7/8/10）。
- 旧版真图语料缺席（六图恒 v11）——运行期真图对拍归他机窗口。
- 沿留（增补十九 §E）：FUN_6f368e00 面、[+0x9c4] 运行期分配方、真机装载时序（§C④⑥ 他机）原样；SD-EV-2/3 归渲染窗。

## 验证结果

工具链＝主目录共享 target 不可用（lib 编译被并行 textarea 在途编辑破坏：`glue/textarea.rs`+`glue/textarea/rows.rs`+`menuflow/lan/chat_area.rs`+`tests/menu_chat_hist_e0325.rs` 非本窗面，零触碰不救编译）——**全部验证走隔离树** `.local/iso/w3eleg-20261210`（`git archive HEAD`＋本窗文件覆盖＋testdata 只读 Junction＋独立 `CARGO_TARGET_DIR`；项目记忆隔离树配方码面扩用；树内 HEAD 态=他窗在途件回 HEAD 形，编译闭合）。**全量未跑（多窗口令 2026-12-05）**。

- `cargo check -p war3 --lib` → **Finished，EXIT=0**（隔离树实跑，rustfmt 后提交态复跑同绿）。
- 新套件 `mapload_w3e_legacy_e0300` → **11 passed / 0 failed**：
  - T0 摘要身份钉（LF sha256 `eae15f95…61805`＋`PASS=136 FAIL=0`＋Game.dll 身份行＋B1 143 条＋B2 六档＋B5 四档「不符 []」＋B6 四档钳制行＋B7 got 列表＋B8 对照行逐条复读）；
  - B2 步长表八版本（3..10 → 23/27/31/31/31/21/21/13；v6/v9=§A 分支构成，U-LG4）＋界外 None；
  - B5 四版本档（v3/v5/v8/v10，2×2 探针形）＋补齐档（v4/v6/v7/v9）——28B 记录逐字段 `record_bytes()` == 独立 Rust 模型（探针 `make_w3e_old`/`make_tile_old`/`model_tile_old`＋B5 对拍逻辑逐句转录；期望全自证据，非实现输出）；
  - B6 nibble 全谱（16×1，n_ts=6）＝`0xE0|(nib<6?nib:0)` 逐记录；
  - 主循环两步单元向量（idx 打包高 14 位基底保留＋`<=` 钳制极性；B6 同式交叉）；
  - B7 v10 word12 位保真 `{0x0000,0x0001,0xFFFF,0x8040}`＋byte13 高字节＋v8 槽取低 word；
  - B8 v11 等价门（合成 v11 流→`NotLegacyVersion{got:11}`；`parse_w3e_terrain` 原样读 tile0=BootyBay 走查锚 0x2000/0x6000/0x84/0xC9/0x16）；
  - 八版本连续记录（16×1＋2×2）：rec[1] 低 18 位==流序线性 idx＋流恰读完＋尺寸等式；
  - 截断面：八版本 tile 簇逐字节截断→`TileTruncated{need∈[1,4],at≥簇起,len=截后}`；头段截断→`Header(UnexpectedEof)`；魔法不符→`Header(W3eMagicMismatch)`。
- 同域回归：`mapload_e0212` → **11 passed / 0 failed**（六图 v11 走查＋校验和族＝B8 v11 等价门，隔离树 testdata Junction 实跑）；`render_terrain_e0212` → **5 passed / 0 failed**（v<11 拒绝门回归）。
- rustfmt：触及四件（`mapload.rs`/`w3e.rs`/`w3e/legacy.rs`/`mapload_w3e_legacy_e0300.rs`）`--edition 2021` 落盘＋`--check` 全绿；行尾复核＝mapload.rs 纯 CRLF→rustfmt 归一纯 LF（=i/lf blob 同形零混尾），其余纯 LF。
- 班中偏差四处（均为测试侧期望值/断言手写错，产品零改）：tiles_offset 与探针 w_off 差宽高 8B（探针台架 body 自 width 字段起、产品头段单源消费宽高）两处＋`pack_linear_index` 期望值手算（0x1237_FFFF）＋钳制单元向量极性（nib<上界保留）。
- 收尾账目（班中 HEAD 漂移实况）：本窗按通道 B 备料 EVIDENCE/TRACKS 两 blob（「HEAD 字节＋仅本窗增量」，排除当时在途的他窗 E-0288 行与菜单台账行）后，CHATWRAP-W（R163）先落 main（HEAD=`2f4380e6`），其 TRACKS/EVIDENCE 提交内容将本窗四处共享档 token **逐字卷入入库**（实核：EVIDENCE E-0212/E-0300 两 token＋TRACKS 渲染行 token＋台账行第56轮 cell 与本窗书面增量逐字一致；其提交信息未记录本窗刀面＝非规范代提交，属半卷入）——按 COLLABORATION 卷入处置＝共享 token 已在库且内容一致，核毕不 revert 不重提；本窗成品（码/套件/e0300 注记二十/e0212 注记三/台账第56轮节/任务记录）由本窗尾批直列提交。EVIDENCE 工作树残余 diff＝他窗 E-0183/E-0215/E-0265 三行在途增量（非本窗，排除在外）。
