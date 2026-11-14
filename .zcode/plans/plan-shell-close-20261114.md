# 启动壳/GameMain 证据面收口班台账 2026-11-14（E-0232）

任务书（用户直派）：收口 P0 启动壳与 GameMain 的剩余证据面。范围=War3.exe CRT
启动体/装载桩/GameMain 返回·退出链；version.dll 搜索序与第三方代理链；
dz_w3_plugin.dll 装载主体边界；GameMain 初始化表/Storm 注册/.pre·预加载时序；
安装根/命令行/单实例/失败出口。红线=只处理启动壳面，不改 render/glue/game_session；
本机禁启 War3.exe（AGENTS 2026-11-13 令现行），全程纯静态；测试只验证启动模型、
路径和失败分支，不宣称完整客户端启动完成。

## 目标身份（动前复核 2026-11-14）

| 文件 | SHA-256 | 结论 |
|---|---|---|
| War3.exe | 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2 | =EVIDENCE 基准 |
| Game.dll | e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a | =EVIDENCE 基准 |

共享桥：driver pid 18420 热、队列 0、当前目标 Game.dll e04d1716…（最近产出
out-20261114083148 subject 核对）——**不切目标**；War3.exe/Storm.dll/msvcr120.dll
面一律零桥本地探针。

## 查库面（先查库后取证；13 档全读+关键词 grep）

E-0001/0034/0035/0037/0039/0049/0171/0180/0201/0202/0208/0221/0227 详情档全读；
另核 E-0038/0048/0132/0138/0154/0190/0204/0218/0228 相关节与 matrix 行 12/13/14、
P0_EVIDENCE_GAPS §48。

### 查库即闭合（既有证据已覆盖、原档未回写——零新取证，仅登记交叉引用）

- E-0037 未决① Storm#570 API 身份 → **E-0048 已定**（导出锚 `#570=0x3a610 strrchr`）。
- E-0037 未决② #425 第三实参 `0x4` → **E-0038 已定**（425=`ret 0x10`/4 参/写串
  `strlen+1` type 1；第 3 实参=flags，`0x4`=bit2「HKLM 优先」）+ **E-0204 运行期互证**
  （InstallPath/GamePath 每启重写落 HKLM\WOW6432Node）。
- E-0037 未决③ / E-0039 未决⑥ `-datadir` 缺省回落 → **E-0180 事实⑨+E-0218 已定**。
- E-0180 未决② 空基路径启动默认 → **E-0218（gamedir 三体 L3）+E-0227 事实⑥（12 站归型）已定**。
- E-0180 未决③ FUN_6f156cc0 载体 → **E-0227 事实⑦ 已定**（GetFileTime 时间戳读取器）。
- E-0039 未决①②④⑤ → **E-0180 事实④⑦⑤⑥ 已定**（索引行「待编排回填」未落各原档）。

### 真空洞（本班取证）

**面A——War3.exe 壳尾部（零桥，目标 War3.exe RVA）**

| # | 来源未决 | 目标地址 | 待答问题 |
|---|---|---|---|
| A1 | E-0049② | 写站 0x44e8（`mov [0x46c218],eax`）/0x4646（`mov [0x46c210],esi`）；读站 0x46df/0x4738/0x4748 | 两标志写方宿主与语义；War3.exe 自身 PE 头下静态取值→退出走 exit/_exit/_cexit 哪支 |
| A2 | E-0049④ | 0x4769（`mov eax,0x5a4d; cmp [0x400000],ax`） | 体全解+调用方全集 |
| A3 | E-0049③ | 桩栈常量 [ebp-0x18..] 尾 4 字节 | h4 第二比较点负证据机械化 |
| A4 | E-0171④ | 0x404e3a（0x4559 经 0x4469 注册的目标） | 体全解 |
| A5 | E-0171⑤ | _initterm 表2 `0x45c7fc..0x45c95c` 中不含 `call 0x4469` 的 5 项 | 逐体语义 |
| A6 | E-0034 增补 | 桩 0x22a7..0x237e（Storm!279 返回处置） | blizzard.ax 读失败/摘要不等的降级支全流 |
| A7 | E-0171③ | 0x31040/0x311f0（CheckRevision/ExtraWork 装载宿主）+ 0x30a80 | 直接调用方+函数指针引用根集；与启动根（EP 0x45ab/两 initterm 表/桩 0x2280）可达性 |

**面B——Game.dll 闸门记录源（共享桥 job `job-e0232a-recordsrc.json`，目标 Game.dll VA）**

| # | 来源未决 | 目标地址 | 待答问题 |
|---|---|---|---|
| B1 | E-0180①/E-0208①/E-0190 | 0x6f3134d0（汇编+callees+outgoing refs） | `Ordinal_279` 实参（名字来源）——伪码丢寄存器参 |
| B2 | 同上 | 0x6f313340（汇编）、0x6f314e50（汇编） | `srand(0x150b)`+rand 填充缓冲的长度与去向（文件名 or 密钥流） |
| B3 | 同上 | 0x6f313310（汇编+伪码+callers）、0x6f3135e0（伪码） | 读后处理与记录追加 |
| B4 | E-0132 事实C④ | 0x6f029960（汇编） | 版本 holder「阈值 2 vs 布尔」帧混叠张力 |
| B5 | E-0180④ | 0x6f0545c0（汇编）、0x6f30e610（伪码） | 三路输出语义与 0x13 业务名线索 |

**面C——Storm.dll（零桥）**

| # | 来源未决 | 目标 | 待答问题 |
|---|---|---|---|
| C1 | E-0049① | Storm 导出序号 279 体 | 调用约定与「按名读文件入内存块」契约；与 blizzard.ax 桩用法、Game.dll FDF/记录源用法对合 |

## 三类登记口径（要求 4）

- **静态可证**：面A/B/C 本班闭合项+查库即闭合项。
- **运行期已证（观测级，引用不重证）**：E-0201（搜索序：app 目录代理胜+System32 并存双载）/
  E-0202（dz_w3_plugin 裸启即载，装载主体=第三方 version.dll 代理链）/E-0203/E-0204
  （InstallPath/GamePath 每启重写落 HKLM WOW6432Node；HKCU 偏好零写）/E-0208（句柄面=四 MPQ）/
  E-0228（单实例互斥定谳、boot 布防 FUN_6f057210(0x6f027700,1,3) 运行期观测）。
- **仍未决**：运行期类（blizzard.ax 缺失/篡改实跑、代理双载生命周期、GMFA 截断边角——
  归他机）；第三方内容类（version.dll 代理件→dz_w3_plugin 调用点、War3Plugin 控制台
  创建方——须用户裁决）；深层静态类（面B 之外的折叠校验算法位精确、Storm!287、
  CPreloadManager 方法族——归消费窗/他轨）。

## 实现范围（写码面，取证落库后）

- `crates/war3/src/loader/` 新子模块（壳尾部静态读取：CRT 退出门控/初始化器表/
  降级支）+ `crates/war3/tests/` 新测试档；loader.rs 仅加一行 `pub mod`。
- 不触：render/**、glue/**、game_session*、lib.rs、他窗在途文件（objdb.rs/
  render/mod.rs/script_runtime/**/objdb_e0229.rs 等）。

## 验证结果

（收班回填）
