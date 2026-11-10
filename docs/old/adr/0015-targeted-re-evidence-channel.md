# ADR-0015：假设档定点逆向通道（REA × Game.dll）

日期：2026-11-07 ｜ 状态：通道运行中——首案 Q1 已结（2026-11-07），
Q1b 与 UI 布局续探（2026-11-08/09）；工具侧 Ghidra 12.1.4 已配，探针统一
走 `D:\tools\rea-snapshots\rea-job.mjs`（常驻 spool 会话，
成本与复用纪律见文末节）

## 问题

项目大量结论按「数据实证（MPQ/语料）× 社区逆向资料」定案，但存在一类
**假设档**——文档没写清、语料推不出、只能先钉假设值等验证（固定圆影 34、
Misc 护甲参数、EVTS 触发时机、24 队色通路、动画插值规则等）。用户已在
本机安装 [REA](https://github.com/morluto/rea)（agent 驱动的逆向桥：MCP/CLI
接 Ghidra/IDA/Hopper/Kuna，回伪代码+汇编+证据），并提供了真实完整安装
——**定点逆向成为可委托的新证据源**。

## 决策

遇到假设档类问题时，**优先走定点逆向通道定案**，与语料锁交叉后落刀：

1. 从假设档清单挑问题 → 写成「定点问题」（问引擎某行为的数据源/换算，
   要求伪代码+字段名+证据地址）
2. REA 窗口对目标跑分析，结论**必须带回证据**（函数地址/伪代码片段）
3. 本仓库侧与既有语料锁/分布数据交叉验证（防单源误读）
4. 记 docs 勘察/定案 → 落实现刀；结论标注证据来源

## 证据通道边界（三岔口，2026-11-07 补）

「需要 OCR/量图」类需求先按此分流，**不默认走截图测量**：

| 需求类型 | 首选通道 | 理由 |
|---|---|---|
| 尺寸/坐标/布局常量、换算公式、渲染模式（Stretch/混合/UV） | REA 定点逆向 | 引擎真值（代码常量/公式），免量图的缩放/DPI/信箱化歧义。教训：281 刀 0.511 纵向压缩靠 fdf 实测拟合苦测，走 REA 一轮可直接拿引擎 mount 数学 |
| 最终渲染像素（合成颜色/抗锯齿文字/实况画面内容） | 实拍/截图 + 像素分析 | GPU 运行时产物 + 游戏状态依赖，静态逆向给不了；Tile01/03 映射、小地图方位判定维持原通道 |
| 素材本体像素（贴图/字体源数据） | MPQ/BLP 直解 | 资源文件即真值；REA 只答「引擎怎么用它」（281 刀 y276-512 直拼即两头交接的发现） |

成本纪律：REA 一案 = 一轮「定点问题→分析→语料交叉」，高于量一张截图——
琐碎测量直接量图，**REA 是假设档推不动时的定案权威，不是第一跳**。

## 目标与版本纪律

- **主目标：`E:\MigratedData\WorkCode\CodeGame\Warcraft III Frozen Throne\Game.dll`**
  （13,187,048 B，FileVersion `1.27.0.5224` = 1.27a，引擎主体）；
  `War3.exe`（514KB）是 1.27 形态的启动壳，基本不看。
- 目录内 `dz_w3_plugin.dll`/`version.dll` 系国内平台客户端注入件——
  **只分析 Game.dll 本体**，不碰第三方 dll。
- 模拟基线是 **1.26 语义**（ADR-0007 PRNG、语料录像均 1.26）。1.27 无
  平衡改动，一般结论可直接用；**精度敏感处（随机数/时序类）须与 1.26
  差分核对后才能当 parity 依据**（PRNG 先例）。
- 完整安装目录**不进 testdata**（语料分发面有边界，ADR-0014）。

## 前置（工具侧）

- Node ≥22.23.4（本机曾 22.20.0，需升）；原生深度分析需 Ghidra/IDA/
  Hopper/Kuna 之一（免费路线 Ghidra，Windows 支持实验性——不稳走 WSL）。

## 首批问题队列（高价值 × 有语料交叉锚）

| # | 问题 | 交叉锚 |
|---|---|---|
| ~~1~~ | ✅ **已定案（2026-11-07 首案，见下节）**：圆影=UnitUI 数据列全定案；选择圈 scale 因子钉死、base 强候选 collision 待函数级一锤（#1b 残余已列） | `w3render/tests/shadow_radius_corpus.rs` 409 模型分布 |
| 1b | 选择圈 base 与 `collision × scale` 乘法的函数级证据（引擎函数入口已在首案记档：schema ctor `FUN_6f693130`、影 decal 簇 `FUN_6f74d500`/`FUN_6f74e420` 邻域、meta 偏移 +0x3f8/+0x410 联读）＋影 quad 是否乘 modelScale（ngna 0.9 唯一样本） | 同上 + 最终像素归实拍通道 |
| 2 | 攻击命中（attack point）触发 art/音效的时机语义——EVTS 事件点 | `w3assets/mdx/event.rs` fires_between |
| 3 | 护甲公式参数的引擎侧用法（Misc 常量） | w3sim 减免公式现行常量 |
| 4 | 玩家槽→TeamColor00-23 的染色通路 | 归档贴图全在 |
| 5 | 动画序列过渡/子帧插值规则 | R3.2 动作码映射 |
| ~~6~~ | ✅ **主体定案（2026-11-09 → [ADR-0018](0018-camera-wheel-perspective.md)）**：滚轮=透视相机距离场运动（消息链 delta÷120 格 → 焦点视图虚调用；native 三件套/字段分发/min-max 钳制/默认值 304°-1650-70°-90° 全钉）；OnWheel 步长/限值/AoA 联动一项残留，推荐真机 JASS 观测续探 | `w3render/src/camera.rs` zoom_at（现行正交缩放） |

## 首案定案：Q1 选择圈/圆影半径（2026-11-07，1.26 Game.dll e04d1716…）

**目标**：`D:\tools\rea-demo\Game126.dll`（无空格副本，Ghidra 12.1.4，
分析快照 `game126.snapshot` 已热——后续探针直接复用，免 9 分钟导入）。

### 圆影（blob shadow）——数据源全定案：逐单位数据列，非任何模型量推导

**数据源 = `Units\unitUI.slk` 五列**：`unitShadow`（纹理名）/ `shadowW` / `shadowH`
/ `shadowX` / `shadowY`（世界单位几何）/ `shadowOnWater`；建筑另走 `buildingShadow`。

引擎证据（1.26 Game.dll，伪代码与绑定在 `D:\tools\rea-demo\func-*.json`）：

1. **schema 绑定** `FUN_6f693130`（0x6f693130，单位 profile 构造器——列名→结构体
   偏移逐条 `FUN_6f689500` 绑定）：`scale`→+0x410、`modelScale`→+0x4d0、
   `unitShadow`→+0x50c、`shadowW`→+0x524、`shadowH`→+0x530、`shadowX`→+0x53c、
   `shadowY`→+0x548、`shadowOnWater`→+0x554、`selCircOnWater`→+0x560、
   `collision`→+0x3f8。
2. **纹理装载** `FUN_6f713b20`（0x6f713b20）＝`"ReplaceableTextures\Shadows\"`
   （0x6fa5919c）+ `unitShadow` 值拼路径→缓存查找/装载；`FUN_6f73ca20`
   （0x6f73ca20）＝类型缓存层；`FUN_6f74e420`（0x6f74e420）＝逐单位影
   开关（贴图挂单位对象 +0xc，显隐走生命周期钩子 ×6 调用者）。
3. **纹理集**（MPQ 实证）：`ReplaceableTextures\Shadows\{Shadow,ShadowFlyer,
   BuildingShadowSmall/Med/Large/XLarge}.blp`；`unitShadow` 分布
   Shadow×278 / ShadowFlyer×39 / `_`×138（建筑）。

语料事实（unitUI.slk 466 行）：`shadowW/H` 325 行有值、`shadowX==shadowY`
恒成立（325/325）；锚行 footman 140/140/50/50、knight 190/190/75/75、
paladin 170/170/65/65、ghoul 120/120/60/60、peon 120/120/50/50、
gnollArcher 100/100/45/45。

**判定**：影是**逐单位手调美术参数**——paladin 影 170 < 视觉 bbox 336、
footman 影 140 > bbox 130，比例无常数关系；R5.9 的「跟碰撞体积走」假设
与固定 34 同判退役。实现路线＝objdata 扩五列访问器直读，影 quad 语义
＝W×H 世界单位（是否再乘 modelScale 残余给 #1b：ngna 0.9 唯一非 1 样本，
差异 ±10%）。

### 选择圈——缩放因子钉死，base 强候选 collision

**缩放因子 = unitUI.slk `scale` 列**，三重独立证据：
① SLK 内嵌引擎作者列注释明文 **"selection circle scaling factor"**（Gilson）；
② `UnitMetaData.slk` 该列 meta id＝**`ussc`（"unit selection scale"）**，
minVal 0.1 / maxVal 20；③ 引擎 schema +0x410 `"scale"`。

**base 强候选 = `collision`**（meta `ucol`，表归属 `UnitData.slk` X28，
schema +0x3f8）：footman 31 / ghoul 31 / paladin 32 / knight 32 / 苦工系 16
/ 箭楼 144。`collision × scale` 与游戏内圈径排序吻合（knight 44.8 >
paladin 40 > ghoul 34.1 ≈ footman 31 > peon 16）——现行固定 34 恰是
近战 31/32 的巧合量级，当年「观感一样大」观察即来源于此。

**排除模型头**：MDX MODL 块 v1000 实布局（引擎 handler `FUN_6f8227b0`
伪代码定案流序，固定 0x174 大小校验）：name[0x50] → unknown[0x104] →
**+0x154 BoundsRadius f32** → +0x158 MinExtent[3] → +0x164 MaxExtent[3] →
+0x170 尾 u32（六锚恒 150，语义待考；SEQS chunk 独立在后，非序列计数）。
六锚 BoundsRadius **全 0**（单位模型不带模型级半径）→ 圈径不来自模型头，
w3assets 现行 MODL 跳读不损（实现刀可顺带补全头部字段）。

**残余（#1b）**：`collision × scale` 乘法缺函数级伪代码——读 +0x410 的
渲染函数未定位（struct 偏移无法直接 xref，入口已记档）；最终像素归
实拍通道（三岔口：圈内径/椭圆纵横比/高空 selZ 偏移）。

### #1b 探针进展二（2026-11-08 第二次定点，热快照复用全程 CLI）

**新定案证据（地址+伪代码全文在 D:\tools\rea-demo\q1_*.out）**：

1. **选圈 decal 创建器 = FUN_6f74da00**（伪代码全文已录）：W = 管理器
   虚调用（`(*(manager_vt+0xf0))(unit)`——this 是 decal manager 非
   单位对象），**H = W × 0.5（2:1 椭圆——等距投影纵横比，渲染侧
   新引擎事实：选圈非正圆而是 2:1 扁椭圆）**；材质名
   `FUN_6f701d50("ColorFriend", 0)`；decal 句柄存 `unit+0x8c`；
   `FUN_6f713250(buf, &W, &H, unit+0xc, 1)`。
2. **选圈纹理 = 每玩家色变体族**：FUN_6f335e90（皮肤装载器）以
   `"%s%02u"`（元素名+玩家序号 00-23，24 变体）批量装载两套纹理数组
   （DAT_6fbe6188/61a0）+ ColorFriend/ColorNeutral/ColorEnemy 三材质
   分组（DAT_6fbe61a4/a8/ac）——选圈是皮肤系统元素
   （"SelectionCircle" 串在 CSkinManager 名表 0x6f989524，CGameUI
   assert 串同域），非单贴图染色。
3. **虚表坐标**：CSelectable vtable 0x6fa4a118（80 项；槽60=+0xf0
   基桩 `return 0`）；CUnit vtable 0x6fa4a704（118 项；槽60=
   0x6f66e550→0x6f66ea60=标志谓词非圈宽——manager 才是圈宽虚表宿主）。
4. **死路记档**：FUN_6f74da00/6f74d290/6f74d500/6f74e420 在 1.26
   Game.dll **零 E8/E9 直调、零立即数引用、零数据指针**——指针表驱动
   或 1.26 内路径旁路；immediate 偏移扫描的 +0x410 站点两簇均假阳性
   （簇A=CGameUI.cpp 面板字段〔assert 串直接点名〕、簇B=类型
   post-init〔scale+modelScale 但零 collision 联读〕）——**偏移不可
   xref 结论二次复现，且立即数扫描会引入无关结构假阳性，勿再走**。

**#1b 下一跳（入口已锁）**：① FUN_6f74d500 直调 Caller 窗
（0x6f74d2a3 包装函数 → 其上游 = decal manager 实例化链，顺藤摸
vtable+0xf0 实体）；② FUN_6f713250（decal create）全 Caller 集的
W/H 实参源。公式本体（collision×scale 或其缓存副本）与建筑族分支
仍未闭——**307 建筑让位维持**，#1b 闭合前不动实现。

### #1b 探针进展三（2026-11-08 第三次定点，同日续）

1. **decal 原语签名定案**：`FUN_6f713250(out_handle, &W, &H,
   unit_record+0xc, layer_type)`——层号区分贴花种类（死代码 da00 用
   1，活创建器 de40 用 4）。
2. **FUN_6f74d500 = 单位 decal 组初始化器**（全伪代码已录）：掩码
   `param_5` 位驱动六个创建槽——bit1→FUN_6f74e120、bit2→
   FUN_6f74e420+FUN_6f74db30、bit4→FUN_6f74de40、另有 FUN_6f74d730/
   FUN_6f74dc70/FUN_6f750bc0 无条件槽；单位记录 0x62 dword，克隆
   构造 = FUN_6f750bc0（**勘误：进展二把 da00 定为"选圈创建器"——
   本轮实锤 da00 全文件零引用＝死代码，该归属作废**）。
3. **FUN_6f74de40（活创建器，8 个直调 Caller）**：W 源 = manager+0x94
   指针表项 +0x1d0 处的**字节列**经 FUN_6f6e5b20/FUN_6f6df050 两级
   变换；decal 尺寸 (W×2, W)——**2:1 纵横比在活路径二次复现**（进展
   二 da00 的 (W, W×0.5) 同比）；句柄存记录 +0x90。
4. **材质选择器 FUN_6f322cb0**（全伪代码已录）：同盟位图判定
   Friend/Neutral/Enemy 三材质（DAT_6fbe61a4/a8/ac）——按关系选
   材质、几何在创建侧。
5. **+0x8c 全仓写站点扫描**：唯一 decal 族命中在死代码 da00 内——
   活创建器经寄存器计算偏移或另槽存储，偏移法到顶。

**#1b 下一跳（第三次锁定）**：六创建槽函数体（e120/e420/db30/d730/
dc70）各含其 decal 的 W/H 公式——逐个反编译即得选圈本体；de40 的
manager+0x94 指针表 +0x1d0 字节列身份待认（疑 ShadowImageHash 哈希
表项或类型结构 0x1d0 列）。公式本体与建筑族分支仍未闭——307 建筑让
位维持。

## 成本与复用纪律（2026-11-09 实测）

**结论：冷启动只按「REA 进程」付，不按「问题」付；而每个新窗口会新起一个
进程。** 所以新窗口直连 MCP = 每次等约 10 分钟，这是工具形态而非分析难度。

实测数据（本机 2026-11-09，`Game.dll` 13,187,048 B，Ghidra 12.1.4 / JDK 21）：

| 环节 | 耗时 | 说明 |
|---|---|---|
| Headless 启动 | 2.4 s | `ghidra.log` |
| 导入 + 全量自动分析 | **554 s** | 函数清除 185s / 栈 80s / 常量引用 65s / RTTI 41s / 其余 183s |
| 桥就绪后的单个探针 | **0.02–1.5 s** | `batch_decompile`、`xrefs`、`search_strings`、`procedure_references` |

当日 13 个探针任务合计约 5 秒；唯一的 9 分 34 秒是 `job-main`（含 `open_binary`）。

**为什么无法靠工程缓存省掉（代码层证据）**：`GhidraClient` 每次启动都调
`PrivateRuntimeRoot.create({prefix: "rea-ghidra-"})`，Windows 上走
`WindowsPrivateRuntime.create()` 分配**随机后缀的私有运行目录**，`close()`
再 `rm -rf` 该目录；只有 `REA_GHIDRA_STARTUP_TIMEOUT_MS` 这类超时项，
**没有任何「复用已有工程」的开关**。正常退出即删目录，异常退出才留下
`D:\Temp\rea-ghidra-<随机>` 残迹（不可复用）。

**快照不是分析缓存**：`*.snapshot` 是证据/血缘档（`binding` / `entries` /
`evidence_bundle` / `workflow_entries`）。反证：`game127.snapshot` 11:11 已存在，
11:18 的 `open_binary` 仍导入 554 秒。快照的用途是复现与追溯，不是省时间。

**规定动作**：探针一律走 `D:\tools\rea-snapshots\rea-job.mjs`
（进程外常驻驱动 + spool 队列，跨窗口共享同一个热桥）：

```
node rea-job.mjs --status              # 驱动/桥是否热
node rea-job.mjs --warm                # 冷启动（后台，约 9–10 分钟）
node rea-job.mjs job.json              # 投任务，打印摘要+落盘路径
node rea-job.mjs --calls='[{"tool":"xrefs","args":{"address":"0x6f381bf0"}}]'
```

跨窗口实测：新窗口对 11:18 起的会话投 `search_strings`，往返 **0.32 s**，
证明会话复用与窗口无关；**别杀驱动进程**，杀了就重新付 554 秒。

**配套纪律**：① 一个 job 里打包 `batch_decompile + xrefs + search_strings`，
省往返；② 大输出落 `spool/out-*.json` 用 grep 定点读——单次 `ui-dimensions`
输出曾达 695 KB，塞进上下文比分析本身更慢；③ 定点问题先写清（候选地址/
字段/期望），#1b 三轮未闭的两轮是死路（偏移立即数扫描假阳性、把死代码
`da00` 误判为活创建器），不是通道慢。
