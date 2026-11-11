# EVIDENCE.md 拆分迁移附录（2026-11-11）

一次性迁移为「索引 + docs/evidence/ 条目详情」两级制时收口的存量缺陷与处置记录。原文以 git 历史为准（本提交父版本）。

## 一、字节级重复条目（整块冗余，第二份已删）

| ID | 第二份原行号 | 处置 |
|---|---|---|
| E-0072 | L1249..L1260 | 与首份字节级全同，删除 |
| E-0073 | L1261..L1274 | 与首份字节级全同，删除 |
| E-0080 | L1331..L1341 | 与首份字节级全同，删除 |

## 二、过期尾区块（正文与首份全同，仅尾部认领注记有差；第二份已删，差异行归档）

### E-0074（首份 L1178，第二份 L1237）

首份独有（保留在详情档内，此处备查）：
> **认领（2026-11-10 22:03，第十窗续三/零桥写码线；22:16 让号重登：原拟 E-0069，提交窗 a4b37cf（关键字串全集枚举+带名属性全表）已占用该号，E-0070/E-0071/E-0072 亦被他窗认领在案，顺延取 E-0073，刀面内容不变并吸收其 事实③④ 为互证锚）：E-0073 FDF 属性派发静态注册表产品化——170 条表 × 每型行布局 × 活档互证 + E-0016/E-0019/E-0030 终哨界址勘误消费**——消费已登记证据落 Rust 静态表：E-0066（属性环 FUN_6f0785b0 每型哈希+全局兜底、建表器 FUN_6f07ac70 惰性初始化、静态表 0x6f956ff0×170 条×0x14B 全量 {bit,token,fnA,valB,valC}、每型行 0x430B 布局、`test mask,1<<(bit&31)` 过滤语义）、E-0069（带名映射 170/170 得名、0x189=ID、bit↔型注册序同一性——缺 3=BUTTON/26=SIMPLETOP 两守卫尾派发槽）、E-0062（Frame 语句处理器=属性环宿主）、E-0016/E-0019/E-0030 勘误（0x6f956ff0=属性注册表首条 {0,0x189,默认工厂} 非类型注册表终哨；类型注册表实止 0x6f956fe8）。刀面：`crates/war3/src/framedef.rs`（追加属性派发面：`ATTR_TABLE_VA`/`ATTR_ENTRIES[170]`/每型行布局常量/`attr_entries_for_mask` 掩码过滤查询）+ `crates/war3/tests/framedef_e0073.rs`（新）+ `docs/matrix.md` 帧类型注册表行终哨勘误 + 本条登记；lib.rs 文档行一词更新。不触 `src/fdf`、`src/frametype.rs`、`src/blp`、`src/glue`，不投共享桥（零桥），不触他窗在途（E-0070 family_overrides、E-0071 lexer_runtime、E-0072 输入链）。验收输入/预期：① ATTR_ENTRIES 与活档 0x6f956ff0 起 170×5 u32 逐值互证（bit@+0/token@+4/fnA@+8/valB@+0xc/valC@+0x10，步进 0x14，转录错位即红）；② 首条锚 {bit=0, token=0x189, fnA==framedef::DEFAULT_FACTORY_VA}——默认工厂兼任 0x189(ID) 属性处理器（E-0066/E-0069 勘误消费）；③ 域断言全活档复核：fnA 170/170 落 .text 非零、bit≤31×164 与 bit==32×6、valB∈{0,1}（=1 计数 19）、valC 恒 0、token∈[0x101,0x1e9]、(bit,token) 对 170 全唯一、去重 token=154（与 E-0069 事实②「枚举∩字典 154/154」合）、**bit 域={0..=32}\{3,26} 且 FACTORIES[3]=BUTTON/FACTORIES[26]=SIMPLETOP**（E-0069 事实④ 跨表互证）；④ fnA 直方图：E-0066 摘要 top20 逐对相等 + 完整 ≥2 普查 35 名单（摘要漏列 15 个×2 活档复核登记）、去重 106；⑤ 每型行布局常量自洽（0x430 算术、cap 0x40、链步 0xc、node +0/+0x18）；⑥ `attr_entries_for_mask` 镜像建表器别名语义（位 0 命中含 bit==32 六条、缺位 3/26 恒空）；⑦ 未决留开：全局兜底表 DAT_6fbb906c/9074 填充方、数组2/3 消费方与语义（valB 疑块内语句位沿 E-0069 未决②）、bit==32 别名注册语义（沿 E-0066 未决③）、FUN_6f078700/FUN_6f07b040 体、Frame 语句处理器栈副本（0x101 dword）消费方、170 处理器逐体语义与名映射产品化（E-0069 名单在案未入产品）。
第二份独有（随删块归档）：

### E-0075（首份 L1216，第二份 L1289）

首份独有（保留在详情档内，此处备查）：
> **认领（2026-11-10 22:30，第十三窗写码线/零桥；22:33 让号重登：原拟 E-0071，登记时 E-0071 已被词法器线注册成条目、E-0072/E-0073（FDF 属性表产品化，framedef 窗续）/E-0074 均在案，顺延取 E-0075）：E-0075 fdf::apply——INHERITS 施加 AST 级产品化（E-0041 未决①收口）**——消费已登记证据：E-0053（33 施加体：守卫=模板非空且≠目标、层级 base-first 施加序、WC 子克隆链 T+0x34 门控+按名查 def+工厂派发建新帧）、E-0024（WC 仅 Frame 宿主 388/1278、同类零跨类、链深 1×40+2×1）、E-0027（施加入口 FUN_6f07aae0 在宿主块属性**之前**施加→同名属性宿主胜；按名查模板 FUN_6f06aef0 全局注册表+父链兜底→嵌套 INHERITS 查顶层）、E-0023（AST）、E-0041（registry 结构层）。实现：`crates/war3/src/fdf/apply.rs`（新模块：Applier/Resolved/合并规则——模板链自根折叠、Property 同名就地覆盖/异名追加、子元素 WC 克隆追加、嵌套元素/帧 INHERITS 递归解析）+ `crates/war3/tests/fdf_apply_e0053.rs`（合成语义单测 + 66 档语料锚：305 名全可解析、1278/388 引用计数复现、确定性双跑）+ `lib.rs` 无需改（fdf mod 内声明）+ 本条登记。不触 `src/framedef.rs`（在途）、`src/fdf/registry.rs`、`src/frametype.rs`、他窗任何文件；零桥不投 REA。验收：`cargo check -p war3` + 本文件测试 + `./war3rs.ps1 test` 实际输出（他窗在途致红时冻结 worktree 取数并记档）。
第二份独有（随删块归档）：
> **认领（2026-11-10 22:07，第十窗写码线续/framedef 面）：E-0079 FDF 属性名映射产品化——E-0073 未决「名映射产品化」收口**——消费已登记证据：E-0069（154 名名单：DFA trie 枚举 ∩ E-0057 字典 154/154 回环、170 行全得名无名者零、语料高频抽查锚）、E-0057（.rdata 字典 0x6f958634 78×24B {名1@+0, T@+4, 名2@+8}，存值 T=名2 的 token、名1=T−1——E-0011 口径勘误；78 条含 1 条标签行）、E-0011（表布局 24B/条、token 每条 +3）。实现：`crates/war3/src/framedef.rs`（追加 ATTR_TOKEN_NAMES[154] 按 token 序 + attr_token_name 二分查询）+ `crates/war3/tests/framedef_e0079.rs`（字典活档直读互证 154/154 + 双射/句法域断言 + E-0069 抽查锚 + E-0057 六槽示例订正锚消费 + INHERITS/WITHCHILDREN token 裁决锚）+ docs/matrix.md 行 21 未决收口 + lib.rs 文档行；不触他窗任何文件（第十三窗 fdf::apply 认领明言不触 framedef.rs）；零桥不投 REA。验收：`./war3rs.ps1 test` 实际输出全绿。

### E-0076（首份 L1206，第二份 L1275）

首份独有（保留在详情档内，此处备查）：
第二份独有（随删块归档）：
> **认领（2026-11-10 22:38，第十四窗/共享桥线）：E-0077 字体装载链——E-0040 三轮静态锚的消费侧收口（渲染 ADR G3 卡点）**——① 投 E-0040 备好未投的 `job-e40-font-xrefs.json`（37 串址 xref：FRIZQT__.TTF/fonts\/Fonts/MasterFont/FontTexture/IGxuFontGlyph.cpp 等）；② 本地零桥补扫 war3skins 配置消费侧串与字体名表；③ xref 命中点归属函数批量反编译——目标闭合：字体搜索/装载序、硬编码 FRIZQT__ 串 vs war3skins.txt→dfst-m3u.ttf 的优先级与回退、IGxuFontGlyph 函数族入口。刀面：`probe_e0077_font_consumers.py` + `e0077-font-*.txt` + jobs/raw/summaries e77*/e40-xrefs + 本条登记 + matrix 字体相关行；不触 `src/`、不触他窗在途（framedef/apply/E-0074/E-0076 面）。验收：① xref 37/37 得结果或显式空；② 每装载链函数定界伪码或失败原因；③ 摘要双跑同哈希；④ FRIZQT__/dfst-m3u 张力按字节证据裁决或如实登记为未决。
> **认领（2026-11-10 22:34，第十一窗转写码线/零桥）：E-0078 窗口创建契约层产品化——本窗取证线（E-0056/0061/0068/0072）+ E-0012/E-0018 消费落地**（编号避让 E-0069~0077 七窗竞速段）——注册类契约（"Warcraft III" RegisterClassExA：style 0x20/图标 WAR3_ICO 表/光标 "BlizzardCursor.cur" 失败回退 0x7f00；"BlizPlay" RegisterClassA）、创建双分支（窗口化 ex 0x40000/style 0x6cf0000/CW_USEDEFAULT×4 vs 全屏 ex 0x40100/style 0x87000000/尺寸取参数结构 +8/+0xc）、BlizPlay 窗（ex 8/"Blizzard Player"/style 0x82000000/尺寸 DAT_6fbc56b4/56b8）、样式位按公开 SDK 值分解（同 E-0056 GL 常量口径）。刀面：`crates/war3/src/window/`（contract+backend trait+记录后端+win32 feature 门）+ `crates/war3/tests/window_e0078.rs` + Cargo.toml 可选依赖（windows-sys，feature="win32" 默认关）+ 本条登记；**写码窗纪律：零 REA 投递**，证据空洞（窗口标题串等）登记未决不猜。验收：记录后端断言调用序列/参数与证据锚逐项相等；样式分解对照公开 SDK 值表；`./war3rs.ps1 test` 默认档全绿（win32 门内编译检查另跑 --features）。

## 三、撞号让号映射（让号惯例：先认领/先提交者保号，后到者顺延）

| 保号条目 | 后到条目 | 新号 | 依据 |
|---|---|---|---|
| E-0057 BLP1 调色板 | FrameDef 词法器 DFA | E-0086 | 提交序 e2ceb66(21:08) 早于 4801ead(21:30)；DFA 条未决自记「由后到刀勘误」，其命名注记「本条先提交占位」系读共享树时序误判 |
| E-0061 构造基族残余 | 引擎消息分发链 | E-0087 | 提交序 37be707(21:22) 早于 dd22e68(21:33)；认领亦先（21:17 vs 21:20） |
| E-0075 构造区普查（2e60c7a 先提交） | fdf::apply | E-0088 | E-0083 勘误注在案 |

E-0085 留给在途窗（evidence/jobs/job-e85a/b/c）。旧号散引用（代码锚注释与条目详情档内）已全量改指新号；历史性记叙（认领注记、命名注记、刀面清单）保留原文不改。
