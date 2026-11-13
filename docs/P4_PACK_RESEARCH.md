# P4 打包入口（pack 面）预研报告

- 性质：**设计预研档**，只写设计文字，不改任何行为（`war3rs.ps1` 三入口现状只读；package 分支仍为 throw，见 §7）。验收仍以 `docs/EVIDENCE.md` 证据契约为准，冲突以 `docs/PROJECT.md` 为准。
- 立项依据：PROJECT.md P4「测试、编译、打包三个工程入口生成可复现成品」+「成品资产策略（方案 A）」四条款；本窗认领见 `docs/evidence/e0037.md` 尾认领块（2026-11-12，线四·工程与打包基线窗，基 1bfeeae 核定）。
- 铁律遵从：每节结论挂证据 ID；不确定写未决，不编口径；未证分支不进入实现设计（AGENTS「REA 与解析数据不闭合则标阻塞」）。
- 消费证据 ID：E-0037（主）、E-0034、E-0039、E-0003、E-0006、E-0038、E-0032、E-0036、E-0044、E-0093、E-0098、E-0130、E-0132、E-0001、E-0033、E-0042、E-0028、E-0107、E-0113。逐条事实与出处见各节。

---

## 1. pack 面在 P4 中的位置与边界

PROJECT.md P4 定义成品=「独立可启动的游戏程序，无工具子命令」，三工程入口（test/build/package）生成可复现成品。方案 A 条款（PROJECT.md §成品资产策略，2026-11-10 定案）：

1. 成品只含重建程序，原版二进制与游戏资产不随包分发；
2. 运行时按原版装载行为定位安装根（注册表/相对路径），校验基准身份（见 EVIDENCE）后直接按 MPQ 覆盖序读取资源；**安装缺失或身份不符时走原版对应错误面，不静默降级**；
3. 开发与测试使用本机 `testdata/` 基准语料，不入库、不随包分发；
4. 打包产物不含原版资产，不提供资产下载/整理类子命令；Game.dll 的功能仍须按证据重建，**不是成品的运行时依赖**。

pack 面（本报告）= 把「重建程序 + 用户自有的原版安装」装配成可运行状态的**打包入口设计**：入口校验序、失败文案面、产物清单。**不含**运行期安装根定位/身份校验/MPQ 读取的运行期实现（那是游戏入口的运行时面，属后续写码刀；本报告只交其设计与证据落点）。

现状锚：`war3rs.ps1` package 分支为 `throw '尚无经 REA 与资源解析重新验收的独立游戏入口，不能生成游戏成品包。见 docs/PROJECT.md P4.'`（实测读取，2026-11-12）；test/build 两分支分别 `cargo test --workspace` / `cargo build --workspace --release`。ps1 头注记（E-0028 工具注记，2026-11-10 报备）：PowerShell 5.1 会把 cargo 写往 stderr 的进度行包成 ErrorRecord，故只在原生调用期间降 `$ErrorActionPreference='Continue'`，成败一律由 `$LASTEXITCODE` 判定——**pack 分支填充设计必须延续该纪律**（§7）。

---

## 2. 基准身份锚（身份校验的比对基准）

身份校验的唯一基准=「固定本地安装版本」的文件身份（PROJECT §唯一基准；EVIDENCE.md 基准身份表，2026-11-10 本地计算）：

| 文件 | SHA-256 | 出处 |
|---|---|---|
| War3.exe | `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（514,536B） | E-0001 / E-0034 / EVIDENCE 基准表 |
| Game.dll | `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（13,187,048B） | E-0033 / EVIDENCE 基准表 |
| Storm.dll | `f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb`（334,312B，image_base `0x15000000`） | E-0038 / E-0044 |
| War3Patch.mpq | `873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f`（55,646,795B） | E-0130 面一清单 |
| War3xLocal.mpq | `973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e`（100,480,115B） | E-0130 面一清单 |
| War3x.mpq | `511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da`（356,761,476B） | E-0130 面一清单 |
| war3.mpq | `0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c`（451,831,950B） | E-0130 面一清单 |

补充事实（身份面的语言/覆盖维）：

- E-0130 面一定案：四档 existing 条目 locale_platform 字全部 `0x0`（语料=en-US 中性）；生效链=War3Patch(key 8)→War3xLocal(3)→War3x(1)→war3(0)；teen 分支死（磁盘无 t.mpq/tx.mpq，与 E-0132 双面互证）。union=17493 名、胜出=14630（Patch 770/Local 998/X 5507/war3 7355）、exact=17493 grace=0、抽取错误 2863 全部 MULTI_METHOD_CHAIN（0x41/0x81 立体声/单声 WAV 族，产品面显式报错）。
- 上述四档哈希+生效集计数已在库内被 `crates/war3/tests/mpq_effective_e0130.rs`（产品面抽取，双跑同哈希清单 `evidence/summaries/e0130-mpq-effective.txt`）与 `crates/war3/tests/baseline_corpus_audit.rs`（本班刀②新增语料基线锁）双面钉住——**身份校验实现的锚值以这两处+本表为准，不另立数字**。

未决：
- ① EVIDENCE 基准表「版本/语言和资源覆盖尚待本轮完整核验」的注记仍开——四档 locale 全 0 定案（E-0130）已收语言维，但**非零 locale 查询面**（E-0130 未决②面）与嵌套档运行期挂载（E-0130 未决④）未证；身份校验按「四档哈希全等」口径，不据此推断其他语言版安装的校验结果。
- ② mpq_effective_e0130 的 bnserver 锚勘误（E-0130 未决①：E-0025/E-0095 注册 sha 为修复前值+相对路径静默跳过）处置归后续写码窗，本报告不代改。

---

## 3. 安装根定位设计（消费 E-0037 已落码写入链语义）

### 3.1 原版写入面（已证，产品代码已落）

E-0037（已验证：安装根写入链静态面；产品化落码 `crates/war3/src/loader.rs` 追加段「安装根自注册（E-0037）」+ `tests/loader_e0037.rs` 5 项，收口注记见 e0037.md）：

- 函数 `0x2150`（RVA，两分支）：`0x30c0` 包装= `GetModuleFileNameA(NULL, buf, 0x618)` 取完整模块路径 → `strcpy_s` 复制到目录缓冲 → 首字节为 0 即返不写 → `Storm!#570`（`ecx=buf`、`dl=0x5c`）找最后反斜杠，空返 0 → `mov byte [eax+1],0` 保留尾反斜杠截断文件名 → 连续两次 `Storm!#425`（压栈序：数据指针、`0x4`、值名、键 `"Warcraft III"`）：**`InstallPath` ← 截断目录、`GamePath` ← 完整模块路径**；两分支以 `__security_check_cookie` 收尾。
- 写入先于 Game.dll 装载：唯一调用点 `0x22a2` 在 E-0034 装载桩 `0x2280` 内、先于 `LoadLibraryA("Game.dll")`@`0x2383`（E-0037/E-0034 对合；产品面 `tests/loader_e0037.rs::installroot_write_precedes_game_load_e0034` 已钉）。
- 产品面常量（loader.rs，与证据一字对齐）：`INSTALL_VALUE="InstallPath"` / `GAME_VALUE="GamePath"` / `REG_KEY="Warcraft III"` / `PATH_BUFFER_SIZE=0x618` / `DIR_SEPARATOR=0x5c` / `INSTALLROOT_RVA=0x2150` 等；`observe_installroot(&PeImage)` 任一环不符即 `LoadError`，不降级。

### 3.2 注册表读面（已证形状；读取回落路线有未决）

E-0038（已验证：Storm 注册表配置面，产品化落码 `crates/war3/src/storm.rs` `pub mod registry`）：

- 根前缀：`Software\Blizzard Entertainment\`（`0x15043e7c`，flags bit1=0 时）与 `Software\Battle.net\`（`0x15043e64`，bit1=1 时）两串归 Storm；War3.exe 内两根均 0 处、`InstallPath`/`GamePath` 串在 Game.dll/Storm.dll 双零（E-0037 字符串归属+E-0038 负证据）。
- 读助手 `0x35e20`：HKCU `0x80000001` 优先，读失败按 bit0 回落 HKLM `0x80000002`（默认错误 `0x3f3`）；Game.dll 全部 `#423` 调用常量 flags=0 → **HKCU 主、失败回落 HKLM、前缀 Blizzard Entertainment**。
- `#423` 读形状：REG_SZ→strtoul / REG_DWORD 原样；`#425` 写串形状：strlen+1、type 1。
- 偏好读取的产品注入面：`crates/war3/src/prefs.rs` `trait RegistryStore`（read_int/read_text/write_int/write_text，键=`"Warcraft III"+子键`、值名=表项名；E-0032/E-0036 契约）——**pack/运行时的注册表访问必须经同一注入面，不为 pack 新开注册表直连**（hive/根前缀未在 RegistryStore trait 内取证固化，由调用方注入，见 trait 文档注记）。

张力与未决（不裁决，如实登记）：
- E-0037 记录壳的两次 `#425` 第三实参=`0x4`；E-0038 flags 位表读法 bit2=`0x4`→HKLM 优先。两档证据在该点上**未逐参互证**（E-0037 未决②），本报告不据此判定壳写入落 HKLM 还是 HKCU——定位序设计（§3.4）因此把「读注册表」的 hive 序按 E-0038 读助手默认形状（HKCU 主+HKLM 回落）记述，并标注：**该形状对 `InstallPath`/`GamePath` 两值的读取路线本身未被运行期证据覆盖**（E-0037 未决③）。
- `GetModuleFileNameA` 失败/截断与路径规范化面未证（E-0037 未决④）——定位设计不含该分支。

### 3.3 Game.dll 消费面（已证调用序；缺省回落未决）

E-0039（已验证）归档闸 `0x20e20` + E-0003（装载序）：

1. `Storm!#423("Warcraft III","Allow Local Files")` 读开关 → `0x21080(bool)` → `Storm!#263(mode)` 写 mode 全局（E-0044 收口注记/E-0093：`[0x1504c44c]` 唯一写方=#263；`#288` 读方含 mode==0 时 bit0 兜底）；
2. 允许则取 `0x475b0(4)`=`-datadir` 值（Storm!474 取值包装，内置缓冲 `0x6fbb8328` cap 0x104）交 `Storm!270`（E-0006 序号语义=设 base path）；
3. 开档表循环：第一表 `0x6fb59000`=[War3.mpq, War3X.mpq] → `#266(name, idx 0/1, flags 2, &slot)`；第二表 `0x6fb59008`=[NULL, War3XLocal.mpq] → 实开 idx 3（E-0044 勘误：idx2 槽 NULL 直接跳过）；`War3Patch.mpq` idx=8、flags=6；**仅第一表 idx=0 失败致命**（`0x277c0(3)`），其余静默；
4. `#267("(teen)")` 命中 → `#253` 关闭 → t.mpq/tx.mpq 以 idx 0x12/0x13、flags 6 走 `#293` 重开（E-0044/E-0039；语料实测 teen 分支死=E-0130/E-0132）；
5. 查档/查文件：链表按键值降序=查找优先序（E-0044 `0x20af0` 插入序）；`0x1f850` 编排逐节点：skip 旗 → 前缀拼 → **本地盘门（mode&3 非零先于 MPQ 探查，命中 ret 2）** → `0x20940` 严格/宽限探查 → block 门（`0x3ee` 整链终止）→ 命中 ret 1（E-0093；产品面 `mpq::lookup`）；本地盘 basename/绝对形两分支与 gamedir=宿主 exe 目录截名+`'\'`（Storm 懒建缓存 `0x1504c330`）见 E-0093。

**未决（定位序的最大空洞）**：`-datadir` 缺省时 `Storm!474(4)` 如何回落到安装根（注册表 InstallPath？相对路径？）**无任何证据档闭合**——E-0037 未决③、E-0039 未决⑥同指，E-0044 未决⑥（Storm#474 序号语义未命名）相关。按铁律：**该回落分支在证据闭合前不得实现**，详见 §3.4 的「取证前置」标注。

### 3.4 重建 pack/运行入口的定位序设计（文字设计，未实现）

按方案 A「运行时按原版装载行为定位安装根」分解为已证可消费步 + 取证前置步：

| 步 | 内容 | 证据基础 | 状态 |
|---|---|---|---|
| L1 | 读注册表键 `"Warcraft III"`（前缀 `Software\Blizzard Entertainment\`、HKCU 主+HKLM 回落）的 `InstallPath` 值（截断目录，带尾反斜杠） | 写入面 E-0037（含产品常量面 loader.rs）；读形状 E-0038（`#423`/读助手 flags=0 形） | **可设计**；对 InstallPath 值的实际读取路线未运行期证实（E-0037 未决③）——实现前须补证或按「消费原版写入值」口径如实登记 |
| L2 | `InstallPath` 缺失/读取失败 → **安装缺失错误面**（§4 映射：归档闸码 3 面） | E-0039 闸1 首档失败致命码 3；E-0132 行 3 文案 | 可设计（错误面映射已证；「缺失即走该面」是重建侧策略映射，非原版实测行为，登记为设计决策） |
| L3 | 相对路径回落（exe 同目录四档直开） | Storm gamedir=宿主 exe 目录（E-0093 懒建缓存）为本地盘门已证面；**MPQ 开档链的 base path 缺省来源未证**（E-0037 未决③/E-0039 未决⑥） | **取证前置**：先投 REA/零桥 job 闭合回落路线，再回本设计补分支；不写猜测回退 |
| L4 | 定位成功 → 身份校验（§4）→ 按 MPQ 覆盖序读取（§5） | E-0044/E-0093/E-0006 | 可设计 |

- 定位序产出=「安装根目录 + 四档路径 + mode 门初值（Allow Local Files 读数，E-0038/E-0093）」；mode 门语义=E-0093 本地盘门（先于档探查、命中覆盖）。
- pack 入口本身（构建期）不做定位——定位属游戏入口运行时面；pack 只把「成品不含资产、运行时自定位」的契约固化进产物清单与校验序（§7）。
- 注册表访问经 `prefs::RegistryStore` 注入面（E-0032/E-0036）；pack/运行入口的 win32 注册表后端实现落点属后续写码刀，本报告不指定文件。

未决汇总（§3）：R1 `InstallPath`/`GamePath` 缺省回落读取路线（E-0037③/E-0039⑥/E-0044⑥ 同指，唯一大空洞，取证前置）；R2 壳 `#425` 第三参 `0x4` 语义（E-0037②，与 E-0038 位表张力不裁决）；R3 `GetModuleFileNameA` 失败/截断面（E-0037④）；R4 非 en-US 安装的身份校验口径（EVIDENCE 基准表注记+E-0130 非零 locale 面未证）。

---

## 4. 身份校验设计（基准身份=War3.exe/Game.dll SHA-256 锚）

### 4.1 校验序设计

定位成功后（§3.4 L4）对安装根执行逐文件 SHA-256 比对，锚=§2 表：

1. War3.exe、Game.dll、Storm.dll、War3Patch.mpq、War3xLocal.mpq、War3x.mpq、war3.mpq 七件逐一在档性 + SHA-256 全等；
2. 顺序建议按「先廉价判定缺失、后昂贵哈希」：在档性检查（stat）→ 逐文件流式哈希比对（四档合计约 965MB，流式实现参照 `tests/mpq_effective_e0130.rs` 内置 FIPS 180-4 自校验哈希器先例，crate 主依赖保持零 sha2）；
3. 结构级静态校验（`loader::observe`/`observe_installroot`/`boot::observe` 等，E-0034/E-0037/E-0039 产品面）**不进入运行时校验序**：哈希全等 ⇒ 结构必然全等（同一字节），结构校验已在测试面钉住（loader_e0037/loader_e0034/boot_e0039/boot_chain_e0113）。运行时只做哈希，避免重复证据面。

### 4.2 失败映射（「走原版对应错误面，不静默降级」的落点）

原版自己的失败面（全部已证）：

| 失败情形 | 原版对应错误面 | 证据 |
|---|---|---|
| 安装缺失（四档缺/首档开不了） | 归档闸致命码 3 → `0x277c0(3)` → `ui\startupstrings.txt`（War3Patch 份生效，zlib 321→577B、UTF-8 BOM、恰 6 行）按退出码行显示：行 3=「不能打开 War3.mpq」→ MessageBoxA 面 | E-0039 闸1（`0x277c0(3)`）；E-0132 失败显示全链（Ordinal_279 开档/`Ordinal_504` 按码取行/空则回退常量 "Warcraft III was unable to initialize."/uType {0,1,4,3} 映射） |
| 身份不符（非基准版本） | 版本闸致命码 `0x104` → 同上 startupstrings 显示链（code≥6 读满 6 行留末行） | E-0039 闸2（`0x277c0(0xff+5=0x104)`）；E-0132 闸序字节级（`FUN_6f029960` 双旗标归并→`0x277c0(0x104)` 消费点落地） |
| 语言不符 | 末闸码 5 → 行 5=「需特定语言版 Windows」 | E-0039 闸4（`GetSystemDefaultUILanguage()` ∉ {0x0804,0x1004,0x0c04} → `0x277c0(5)`）；E-0132 行表 |
| Game.dll 打不开/损坏 | `MessageBoxA(NULL,"Couldn't open Game.dll."/"Game.dll is corrupt.","Error",0x10)` | E-0034 两失败分支 |

设计决策与边界：

- 方案 A 下重建程序**不装载 Game.dll**（PROJECT：Game.dll 功能按证据重建，不是成品运行时依赖），故 E-0034 两文案对重建程序的运行时**无对应分支**；它们作为壳错误面的价值是：若重建入口选择复刻壳结构（装载链观察面已落码 loader.rs），其校验失败的文案面候选即这两条——本报告**不决策**是否复刻，留游戏入口刀按其证据契约定。
- 重建侧「身份不符」映射到版本闸 `0x104` 面是**设计决策**（原版版本闸比对的是版本旗标而非全量哈希，E-0132 闸序），如实登记：哈希不等≠原版会走 0x104，而是「重建程序拒绝非基准安装」的策略落点借用了原版已有的失败显示链，不发明新文案。
- 不静默降级的反面=**不新增任何「尽力而为」分支**：四档任一哈希不等即失败，不尝试「用匹配的部分档继续」。

未决：R5 startupstrings.txt 六行的**行级文案实体**（War3Patch 份 577B 已抽取入档 E-0132，但逐行文本未在本报告引用面内展开——实现错误面前须从 `evidence/` 登记产物取原文，不得手打）；R6 E-0006 未决加密族（war3.mpq 份 startupstrings flags 0x80030200 含 0x10000 扇区密钥族不可直取）不影响生效面（Patch 份优先级 8 覆盖），但若四档哈希校验通过则该面永不触及，登记即可。

---

## 5. MPQ 覆盖序读取入口设计（消费 mpq 模块公共 API）

### 5.1 两层产品面（全部已落码、已有证据档）

- **链生命周期层 `mpq::chain`**（E-0098/E-0044 产品面）：`ArchiveChain`（`open_archive(path,key,flags)`=Storm#266 形状、`chain_insert` 按键降序插入=查找优先序、`switch_counter`/`set_mode_global`=#263 mode 全局、`derive_reopen_mode`、`reopen_archive`=#293 重开、`nested_archive_from_mount`=#268 嵌套挂载、`alias_archive`=0x23070 别名开档、`read_file_rec`=查档+抽取）。开档参数契约（E-0044）：War3(war3.mpq) key 0 flags 2 / War3X key 1 flags 2 / War3XLocal key 3 flags 2 / War3Patch key 8 flags 6；仅 key 0 失败致命；teen 分支（t/tx key 0x12/0x13）语料实测死（E-0130/E-0132），产品链是否保留该分支=按 E-0044 契约实现、语料门控制，**不在 pack 面决策**。
- **查询/编排层 `mpq::lookup`**（E-0093 产品面）：`lookup`（0x1f850 编排：skip→前缀→本地盘门→探查→block 门）、`probe`/`probe_hashes`（0x20940 严格/宽限环，`LocaleKey` 显式传参）、`resolve_local`/`local_basename_path`（本地盘双分支）、`Outcome/Node/Volume`。
- **抽取层 `mpq::Archive::read_file`**（E-0006/E-0007/E-0043 转录；E-0130 面一与真实消费同一代码）：zlib(0x02)/explode(0x08)/stored/单块单元/扇区 CRC/密钥族；显式不支持面（多法链式 0x41|0x01、0x81|0x01 及单法 0x01/0x40/0x80）镜像为逐文件错误**不猜实现**——E-0130 实测生效集 2863 名属该族（全 WAV），三槽解码器转录是前置缺口（E-0130 未决②）。

### 5.2 运行时读取序设计（文字）

1. mode 门初值：读注册表 `Allow Local Files`（E-0038 `#423` 形状，值经 `RegistryStore` 注入）→ `#263` 语义写 mode 全局（`chain::set_mode_global`）；mode==0 时 `#288` bit0 兜底面（E-0093/E-0172 注记）随 lookup 产品面语义走。
2. 开档序：按 §3.3 第 3 步契约走 `chain::open_archive` 四次（key 0/1/3/8，flags 2/2/2/6），key 0 失败→致命码 3 面（§4.2）；其余档缺失静默（E-0044 实测语义，非设计新增）。
3. 查询：一律 `lookup`（严格/宽限+本地盘门+block 门全序），单档内操作用 `probe`；**locale 口径=E-0130 定案的 `LocaleKey::NEUTRAL`**（四档 existing 全 0x0；非零 locale 查询面未证=未决，不开放给调用方自选）。
4. 抽取：`Archive::read_file`；命中 MULTI_METHOD_CHAIN/NO_DECODER 族时按 E-0130 口径显式报错上浮（该 2863 名族是已知缺口，静默替代=违反「不静默降级」）。

未决：R7 三槽/多法解码器（E-0130 未决②，E-0043「无单法样本可验」结论维持，多法需求已立档）——音频类资产读取的前置；R8 嵌套档运行期挂载（E-0130 未决④：A.mpq…Y.mpq 实体在档与 268/293 运行期是否实际挂载未证；产品面 `nested_archive_from_mount` 已有契约，何时触发未证）；R9 本地盘门运行态开关实测（E-0130 未决⑦）。

---

## 6. 「成品只含重建程序、不含原版资产」策略落点

方案 A 四条款逐条映射到 pack 面：

| 条款 | pack 面落点 |
|---|---|
| 成品只含重建程序 | 产物清单（§7）白名单=重建可执行（+重建侧版本/身份清单文件）；黑名单=War3.exe/Game.dll/Storm.dll/四 MPQ/任何贴图模型音频地图（含 testdata 语料——不入库不随包，PROJECT 方案 A 第 3 条） |
| 运行时定位+校验+按覆盖序读取 | §3/§4/§5 设计；运行时实现归游戏入口刀 |
| 安装缺失/身份不符走原版错误面 | §4.2 映射表 |
| 不提供资产下载/整理类子命令 | ps1 三入口不扩；任何资产准备脚本不入 `war3rs.ps1`（现状三入口即全部，实测 §1）；`war3-recorder` 为原版侧动态验证 recorder，Cargo.toml 注记明示「不入成品包」（E-0107，实测读取 crates/war3-recorder/Cargo.toml）——**不进 pack 产物清单** |

---

## 7. war3rs.ps1 package 分支填充设计（**不改 ps1 行为，只写设计**）

前置事实：package 分支现为 throw（§1 实测）；throw 文案本身=「尚无经 REA 与资源解析重新验收的独立游戏入口」——即分支填充的**解锁条件**已被现状文案声明：独立游戏入口存在且经 REA 与资源解析重新验收。以下为该条件满足后的填充设计文字（本窗不实现）：

1. **入口校验序**（顺序即行为）：
   1. `cargo build --workspace --release`（复用 build 分支语义，`$LASTEXITCODE` 判定，沿用 E-0028 stderr 纪律）；
   2. 产物存在性+身份记录：对重建可执行计算 SHA-256 并写入重建侧身份清单（成品自述文件，非原版资产）；**校验序不含任何原版文件**——原版资产不是打包输入（方案 A），pack 面不读 testdata；
   3. 产物清单断言：清单内逐项路径断言不在原版资产黑名单族（*.mpq/War3.exe/Game.dll/Storm.dll/贴图模型音频后缀族）——违反即失败退出，不静默剔除。
2. **失败文案面**：三段各自失败即 `exit $LASTEXITCODE`（或显式 `exit 1`），文案面为「步骤名+失败文件/原因」，与 test/build 分支「不吞错、不改退出码、不跳过任何失败」同纪律；不引入原版错误文案（§4.2 的 startupstrings 面是**游戏运行时**错误面，不是打包入口错误面——打包入口是工程工具，其失败文案属工程面）。
3. **产物清单**：重建可执行 + 重建侧身份清单（含：重建可执行 SHA-256、构建 profile、来源 commit）；**不含**：原版二进制、MPQ、语料、地图/影音/贴图/模型/音频、war3-recorder（E-0107「不入成品包」注记）。
4. **可复现性**：同 commit 同工具链下两次 package 产物哈希一致为通过口径（PROJECT「可复现成品」；实测手段=双跑哈希比对，属实现刀验收项，本报告不预写结果）。

---

## 8. 未决项汇总（本报告全量）

| 编号 | 内容 | 同指证据 | 处置 |
|---|---|---|---|
| R1 | `-datadir` 缺省时安装根回落读取路线（`Storm!474(4)` 默认值来源） | E-0037 未决③ / E-0039 未决⑥ / E-0044 未决⑥ | **取证前置**：定位序 L3 分支实现被它阻塞；补证走「查库→投 job→登记」循环 |
| R2 | 壳 `#425` 第三实参 `0x4` 的类型/标志语义（E-0038 位表读法=HKLM 优先候选，未逐参证） | E-0037 未决② | 张力如实登记不裁决；影响 §3.4 L1 的 hive 序描述精度 |
| R3 | `GetModuleFileNameA` 失败/截断与路径规范化面 | E-0037 未决④ | 定位设计不含该分支 |
| R4 | 非 en-US 安装（非零 locale 档）的身份校验与查询口径 | E-0130（locale 全 0 定案限本语料）/ EVIDENCE 基准表注记 | 基准外安装一律按 §4.2 身份不符面 |
| R5 | startupstrings.txt 六行行级文案实体（Patch 份 577B 在档，逐行未引用） | E-0132 | 错误面实现前从登记产物取原文 |
| R6 | war3.mpq 份 startupstrings 0x10000 扇区密钥族不可直取（生效面被 Patch 份覆盖，不触） | E-0132/E-0006 未决 | 登记 |
| R7 | 三槽/多法（0x41/0x81 等）解码器——生效集 2863 名内容不可读 | E-0130 未决② / E-0043 | 音频资产读取前置缺口 |
| R8 | 嵌套档（A.mpq…Y.mpq）运行期是否实际挂载 | E-0130 未决④ / E-0098 | 链面契约已落码，触发面未证 |
| R9 | 本地盘门运行态开关（Allow Local Files 注册表运行值）与散文件覆盖实测 | E-0130 未决⑦ / E-0093 | 运行期验证归动态面 |
| R10 | mpq_e0025 bnserver 锚勘误+相对路径静默跳过修正 | E-0130 未决① | 归后续写码窗，本报告不代改 |

## 9. 本报告消费证据 ID 索引

E-0001（War3.exe 身份/静态面）、E-0003（归档装载序）、E-0006（Storm 序号语义/双表解密）、E-0007（文件密钥/扇区加密）、E-0032（偏好读写契约）、E-0033（Game.dll 身份/导出）、E-0034（装载桩/两错误文案）、E-0036（偏好运行时/注入面）、E-0037（安装根写入链，主消费）、E-0038（Storm 注册表面/HKCU-HKLM/前缀）、E-0039（GameMain 门控/四闸/命令行族）、E-0042（presence 119 基线）、E-0043（压缩槽/扇区 CRC）、E-0044（开档面/插入序/致命语义）、E-0093（查档编排/本地盘门）、E-0098（档案链生命周期/嵌套）、E-0107（recorder 不入成品包注记）、E-0113（启动链整合测试先例）、E-0130（生效文件集清单/四档哈希/locale 定案）、E-0132（版本门失败面/startupstrings 六行/teen 死）、E-0028（PS stderr 纪律，经 war3rs.ps1 头注记引用）。

——本档为预研设计记录：不含任何「已实现/已完成」声明；实现刀开工前须按 AGENTS 先查库后取证，R1 闭合前 L3 分支不写码。

## 消费注记（2026-11-13，写码班·刀A——`package-milestone` 落地与双跑验收；只追加不改上文）

1. **§7 设计已由 `package-milestone` 分支落地**（4007fca，早于本刀）：入口校验序=release 构建（`--features "render fontraster" --bin menu_preview`）→产物存在性+SHA-256→黑名单断言（§7③ 后缀族+三二进制名，违反即失败退出）→`dist/menu-preview/` 产物（exe+manifest.txt 自述清单：name/scope=「主菜单预览·非成品」/artifact/sha256/build-profile/features/source-commit）；可复现双跑（§7④）=manifest 先读上一跑哈希再落新产物，双跑不等即失败退出。`package` 成品分支仍为 throw（§1 现状不变，本刀未触）。
2. **本刀双跑实测**（冻结树 wt-a，基 c8f2d2e）：`war3rs.ps1 -Command package-milestone` 两跑 `REPRO previous=ea44daa0…b03 current=ea44daa0…b03 result=match`（同 commit 同工具链产物哈希一致，§7④ 通过口径）。**发现（如实登记，未定因不猜）**：同源同工具链下「热增量构建」与「cargo clean 后全新构建」产物哈希不同（另一对双跑 `d63d38c9…a909` match 于增量路径、clean 重建后变 `ea44daa0…b03`）——增量编译分区/链接会话工件（release 带 debuginfo 的 PDB 面）嫌疑，未逐项定因；§7④ 口径（连续两跑一致）两组均过，**跨构建路径的字节级可复现未成立**，归后续打包刀定案（如需跨机可复现须固定构建路径或剥离 debuginfo）。
3. **产物程序装配面收口**（bin 单写者文件 `crates/war3/src/bin/menu_preview.rs`，消费既有证据零新取证）：①在窗呈现面自「offscreen 光栅→整帧 CPU 回读重传→全屏 blit」三段切换为 `GpuUiRenderer::render_list_to_view` 直绘单 pass（clear→内容两 pass＝shell `ContentHook` 同形；逐位等价由 `render_direct_e0216.rs` 承载）＝e0216.md 消费注记三·沿留①收口；②支持域收口零静默：`SCREENSET supported=` 自陈旧硬编码 13 改为 screenmgr `SUPPORTED_SCREENS.len()`（21a4061 后=14），支持域外 10 屏（`UNSUPPORTED_SCREENS` 常量消费）装配期逐屏 `UNSUPPORTED-SCREEN` 显式行；③headless 实跑验收新增 `tests/preview_pack_e0216.rs`（`[[test]]` 门=render+fontraster 双开与 bin 同门）：14 屏支持域全装配（Title=NO-DRAW 显式行+13 屏 SCREEN-BUILT）、`FONT ok`+`TEXT-EMIT` 真图集出字行在案（至少一屏 glyph-quads>0；按钮标签布局机未证面由 skipped 计数承载＝0984e29 工程沿留）、零 BLOCKED、同输入双跑 stdout 逐字节相等（REPRO 输出维，与 ps1 产物哈希维互补不代替）。
4. **沿留**：§8 R2–R10 原样（R1 已由 E-0218 闭合）；成品 `package` 入口解锁条件（独立游戏入口经 REA 与资源解析重新验收）不变；bin 呈现面 surface 合成语义（呈现 alpha）未取证沿留（旧 blit「alpha 置 1」工程选择随三段路径退役，背景 alpha 随 `CLEAR_COLOR`＝与离屏路径同源）。
