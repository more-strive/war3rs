# 任务记录：PLATFORM-EV TGA-ALPHA 装载域取证窗（2026-12-15）

## 五轮（WATCHER 续棒·常驻 5 窗令）：TGA-CTX 渲染消费链语境全图（沿留②闭合＋①照录转窗）

- **FUN_6f197f80＝CTgaTexture 装载回调＝纯函数指针形**：零 E8/E9＋imm32 恰 2 {0x6f193e3e∈FUN_6f193d20（e0252 伪码第 4 参 push 站 join）, 0x6f197a87}
- **FUN_6f195b50＝回调链 TGA 装载驱动**（恰 2 站）；**FUN_6f195900＝驱动内后处理**（恰 1 站）
- **FUN_6f195ce0＝0x6f195 带平行头解析装载驱动**（恰 2 站＋体内 0x6f195d4c 头解析复用）
- **语境全图＝0x6f19 带渲染纹理装载成员四体**（回调→驱动→后处理＋平行驱动；上游分型/TGA 路在库）；业务名精确化沿留（在库 join 命名不深取纪律）
- **沿留①照录转消费窗登记**：中间跳逐体五件＝e0223③域所有权（零转录零重复取证）
- **本域（tga.cpp 图像装载上下文域）静态铺面六轮收束＝轮空**

探针 evidence/parsers/probe_tga_loader_render_ctx.py 7/7 ALL-GREEN 双跑逐字节同哈希 95a9aaf0c90db62787a9af26bc69ad23370a8e5d09194126eaf6d683c7264465（摘要 evidence/summaries/tga-loader-render-ctx-20261215.txt）；自纠 4 笔全自身缺陷（占位垃圾行/ins 未定义残留/32 字节窗截断 E8）。

**沿留（六轮起·本域轮空清单）**：①业务名精确化（RTTI/串锚深取·按需）②渲染消费链中间跳逐体（e0223③·消费窗按需）③Storm!253/265/267/269/271 Storm 侧语义（桥冷挂起照录）④arg3≠0 死支候选运行期（他机）⑤e0046 沿留原样（war3.mpq 319 名直取/双后缀消费面）。

验证：7/7 双跑同哈希；纯取证零码零 cargo 面；全量未跑（多窗口令）。

## 四轮（WATCHER 续棒·常驻 5 窗令）：TGA-TAIL 复位延伸＋分发器终点（沿留①③闭合）

- **FUN_6f055600（14 条全形）＝id 段块复位体**（FUN_6f054aa0 内部延伸）：free id 块 @tga.cpp:0x1ad→[esi+8]/[esi+0x1C] 清零；e0231-timerev2 名册 join（[reg+0x1c] 写站宿主 136 枚含 FUN_6f055090/055600）
- **0x6f05504f＝码 4..8 共同失败臂＝报错 0xf720007b**；分发器 FUN_6f054f60 终点＝0x6f05505d（其后＝跳转表数据区＋int3 填充）
- **码 3 黑白语义机械链闭合**：RLE 码 11 解出→码 3→二次装载走码 3 臂报错 0xf720007a
- **FUN_6f193d20 语境查库闭合（沿留②）＝e0223/e0252 双档在库**（HTEXTURE 注册链＋CTgaTexture 池域；中间跳逐体沿留在先＝域所有权归渲染消费链，本窗语境定位即闭合）
- **域报错码族全谱 14 码**（0xf7200077..0084＋0x8720012d/e）登记

探针 evidence/parsers/probe_tga_loader_tail_arms.py 17/17 ALL-GREEN 双跑逐字节同哈希 8afe3e06a89480ea2ffc8d096f2327c6b8b3dcaa0c22b07e0d842e40c8a4fe8a（摘要 evidence/summaries/tga-loader-tail-arms-20261215.txt）；自纠 8 笔全自身钉值错（imm32 大端模板坑×6＝小端 pack 修正、16 字节窗截断 ret 4、0x6f0550C3 笔误站删除）。

**沿留（五轮起）**：①渲染消费链余体（FUN_6f193690/6f194270/6f194830/6f197f80/6f197450·e0223 沿留在先）②FUN_6f195b50/195900 业务名③Storm!253/265/267/269/271 Storm 侧语义（桥冷挂起照录）④arg3≠0 死支候选运行期（他机）⑤e0046 沿留原样（war3.mpq 319 名直取/双后缀消费面）。

验证：17/17 双跑同哈希；纯取证零码零 cargo 面；全量未跑（多窗口令）。

## 三轮（WATCHER 重发续棒令接续）：TGA-HEAD 头解析宿主铺面（沿留①域写入方）

一轮沿留六项已由二轮消费（WATCHER 注记引一轮快照，简报澄清后续跑）。查库先行：FUN_6f055090 仅 e0252 引用（上游语境 join）、FUN_6f054ed0 零专节。落定谳三件：

- **FUN_6f055090（123 条全形）＝头解析宿主＝[this+8] 起 TGA 头 18 字节直通镜像**（域映射 +8 id 长/+9 色映射类型/+0xA imgtype/+0xB 首索引/+0xD 表长/+0xF 项深/+0x14 w/+0x16 h/+0x18 bpp/+0x19 desc＝一二轮域全对合）；id 段跳过（[this+0x1C]）；色映射类型门（>1 报错 0xf7200080）＋**色映射表装载站闭合**（@tga.cpp:0x51→[this+0x40]）；尾段「bpp==24∧α==8」矛盾头归一（报错 0x8720012e·与 055540 0x8720012d 对偶族）
- **FUN_6f054ed0（13 条全形）＝像素 buffer getter＝bpp==0x20 自证门**（0xf720007d 码复用注记；e0046-loader 拷贝环真身）
- **FUN_6f054aa0（30 条全形）＝上下文复位体**（free buffer/流句柄 Storm!253 新观察序号/FUN_6f055600 延伸沿留/色映射表）
- caller 全谱：FUN_6f055090 恰 5 站（含 e0252 FUN_6f193d20「TGA 路→CTgaTexture」join）；FUN_6f054ed0 恰 4 站（0x6f02fa5a 拷贝环前取指针）
- **二轮勘正笔**：FUN_6f0551e0 语义精化＝像素数据段文件偏移计算器（头 18＋id＋色映射段；[this+0xD]/[0xF]=表长/项深非宽/维度）

探针 evidence/parsers/probe_tga_loader_head_parse.py 27/27 ALL-GREEN 双跑逐字节同哈希 8e43c8be7f1aca4c24857bcf50dcdca2f8cdb827537d2f70ddaa473f13698dd6（摘要 evidence/summaries/tga-loader-head-parse-20261215.txt）；自纠 3 笔全自身钉值错（prologue 8B D9 钉反 8B CB/5 字节窗钉 6 字节串/Storm!280 猜测钉改实测 Storm!253）。

fetch 两度 TLS 断开（代理与直连均连不上）＝网络瞬态，本地作业不受影响；push 待补。

**沿留（四轮起）**：①FUN_6f055600（复位延伸）与 FUN_6f054aa0 余面②FUN_6f195b50/195900/FUN_6f193d20 语境（CTgaTexture 池对象域）③码 3 黑白/码 4..8 臂 0x6f05504f 落点语义④Storm!253/265/267/269/271 Storm 侧语义（需切桥）⑤arg3≠0 死支候选运行期（他机）⑥e0046 沿留原样（war3.mpq 319 名直取/双后缀消费面）。

验证：27/27 双跑同哈希；纯取证零码零 cargo 面；全量未跑（多窗口令）。

## 二轮（调度注记续棒）：TGA-ARMS 分发臂六体铺面（沿留①＋②③换证）

按沿留序①铺面。查库先行：七体（FUN_6f055410/0x6f05504f/FUN_6f0552e0/FUN_6f055a20/FUN_6f0551e0/FUN_6f054ed0/FUN_6f055090）均无体级转录在库（仅一轮引用）。落定谳六件：

- **FUN_6f055410（110 条全形）＝码 10/11 压缩装载臂** @tga.cpp:0xf8/0xfe/0x109：扩容旗→分配→Storm!265（thunk 0x6f12071e）tell−FUN_6f0551e0 尺寸==−1 门→Storm!269 读块→FUN_6f055220 展开→free→α 扩展
- **FUN_6f055220（80 条全形）＝TGA 标准 RLE 解码核＝RLE 真身**：符号位分派游程 (bl&0x7F)+1/字面 bl+1；溢出报错 0xf7200077；完成尾 [this+0xA]−=8＝**格式码与 TGA imgtype 直通（10→2/11→3）**
- **FUN_6f0552e0（38 条全形）＝码 1/9 二级分发**（<9→码 2 臂/≥9→RLE 臂；位 1∧码 1→FUN_6f054c60）
- **FUN_6f055a20（17 条全形）＝bpp−α深度==0x18 自证门**＝16bpp 拒绝报错码 0xf720007c 实证
- **FUN_6f0551e0（25 条全形）＝源流尺寸计算器**（0x12=18 头偏移；0x55555556=÷3）
- **FUN_6f054c60（117 条全形）＝色映射→真彩展开核＝色映射真身**（[this+0x40] 表＋[this+0xB] origin 查表；尾段 [this+9]:=0x200；返 0 被丢弃）
- **换证定谳**：e0046「RLE·色映射·16bpp 零证据」→**引擎三路径全有实现，产品结构化拒绝＝产品选择非引擎缺席**；格式码直通 TGA imgtype（1/2/3/9/10/11）
- **FUN_6f195b50 旗 3 站（0x6f195ba8）＝位 0 扩容真身调用者**（一轮 ebx=1 悬案闭合）；旗语义＝位 0 扩容/位 1 色映射后处理；α 存在性出参（sete desc 低4位==0）；caller 恰 2 站 {0x6f195d66, 0x6f197fed}（业务名沿留）
- 0x6f771a66=FF 25 thunk→MSVCR120!memcpy；分发器 FUN_6f054f60 恰 4 站 imm32 零

探针 evidence/parsers/probe_tga_loader_dispatch_arms.py 53/53 ALL-GREEN 双跑逐字节同哈希 3c37bf4c70379cd1fb994286cf9f286b9bdd061f35fbf9d3d773fa7cbf763fe8（摘要 evidence/summaries/tga-loader-dispatch-arms-20261215.txt）；自纠 2 笔全探针钉值错（prologue 第 4 字节 F6、尾站 0x6f0552a8）。

**沿留（三轮起）**：①FUN_6f055090/FUN_6f054ed0/头解析上游（[this+0x8/0x9/0xB/0xD/0xF/0x40] 域写入方）②FUN_6f195b50/195900 业务名 ③码 3 黑白解出后语义/码 4..8 臂 0x6f05504f 落点语义 ④Storm!265/269/271 Storm 侧语义（需切桥）⑤arg3≠0 死支候选运行期（他机）⑥e0046 沿留原样（war3.mpq 319 名直取/双后缀消费面）。

验证：53/53 双跑同哈希；纯取证零码零 cargo 面；全量未跑（多窗口令）。

## 目标

平台线（启动链·平台·资源装载）复活轮纯取证窗。本线无台账（四本台账不覆盖 tr-shell/tr-storm 轨，tr-storm 前沿行原文存证），按 INDEX-platform.md 索引未竟面＋查库空洞选题：**e0046.md 消费注记沿留①「FUN_6f0549c0 转换体逐字节（α 承载声明非转录）」**（TGA 装载域＝资源装载线管辖，零桥可做，小批快刀）。选题依据登记：INDEX-platform.md 资源装载节 TGA 条目「How to apply：TGA 沿留=FUN_6f0549c0 体级/…」；tr-storm.md 前沿行「最近一刀=STORM-EV」后本线静默 5 天。

## 证据 ID 与依赖

- 消费既有证据（查库先行命中，零重复取证）：E-0046（TGA/BLP 双格式装载器 FUN_6f6f0260 转录＋2026-11-16 消费注记＝本窗选题源）；e0298 事实⑥（小地图回退链 24bpp 门 FUN_6f0549c0 引用）；e0254（FUN_6f02f680=地图装载体 "Agile.cpp"）；E-0250G（FUN_6f02f680 Agile 地图矩形写方）；e0039/e0232/e0300（Storm!401/403/465 语义对合）；E-0092 未决⑥（Ordinal_465 Storm 侧语义沿留维持）。
- 目标二进制：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（testdata\WarcraftIIIFrozenThrone\，开工核对一致）。
- 新登记：E-0046 增补节（本窗，e0046.md BLOBFILE 尾追加）。

## 资源/REA 依赖

零 REA job（桥冷＝零桥 capstone 通道，先例脚本 evidence/parsers/zero_disasm_func.py）。探针 evidence/parsers/probe_tga_loader_alpha_host.py（capstone＋PE 节表＋E8/E9 双码普查＋imm32 扫描＋IAT 解析＋跳转表/LUT 直读）。零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台。

## 实现范围（纯取证零行为码）

**域＝图像装载上下文域（源文件锚 tga.cpp @0x6f9564f8）**，六体全形＋分发表＋caller 普查：

1. FUN_6f0549c0（62 条）＝TGA 上下文像素 buffer 装载体：FUN_6f054e90 校验→格式码门→desc 低4位支→分配 (ceil(bpp/8)+1)×w×h @tga.cpp:321→FUN_6f0548c0→Storm!403 free @tga.cpp:325→[this+4]=新。
2. FUN_6f0548c0（94 条）＝像素装载核＝**α 承载真身**：旗 0 支逐像素 memmove(ceil(bpp/8))+α=0xFF（C6 07 FF）；旗≠0 支源流第 bytes+1 字节搬运；尾段 bpp:=0x20/desc:=(desc&0xF8)|8/[this+0x3C]:=w×h×4。**e0046 消费注记「24bpp α=0xFF 承载声明」字节级闭合；产品 src/tga.rs 零返工。**
3. FUN_6f054e90（7 条）＝[ecx+4] buffer 非空校验原语。
4. FUN_6f055540（76 条）＝desc 低4位（α 深度域）归一体：==8 支 bpp-=8＋源流尾随字节剥离重排（memmove src/dst 步进机械钉）。
5. FUN_6f054f60＝十二路格式分发器（LUT 0x6f055078=[0,1,2,3,5,5,5,5,5,1,4,3]＋跳转表 0x6f055060 六有效项，六臂去向定谳）。
6. FUN_6f055340（80 条）＝码 2 装载臂（arg1 位 0 扩容旗＋Storm!269 流读入＋原地前移展开）；FUN_6f055410 站前窗同构证。
7. caller 普查（E8/E9 双码＋imm32 双通道）：FUN_6f0549c0 恰 3 站旗全 0（FUN_6f02f680 在库 join／FUN_6f195900／FUN_6f6f0260 在库）；FUN_6f0548c0 恰 3 站旗全 0＝**arg3≠0 源 α 搬运支死支候选**（寄存器间接形不可静态排除，同 FUN_6f286d50 判法先例）；FUN_6f055540 恰 1 站。
8. IAT：memmove＋Storm!465/401/403（在库对合）＋Storm!269/271（新观察，Storm 侧语义沿留）。

## 未决项（沿留移交）

1. FUN_6f055410（码 10 臂）与 0x6f05504f（码 4..8 臂）、FUN_6f0552e0（码 1/9 臂）、FUN_6f055a20、FUN_6f0551e0、FUN_6f054ed0/FUN_6f055090：图像装载上下文域余体，按消费需铺面。
2. FUN_6f195900/FUN_6f195b50 业务名与 0x6f19 带装载语境（恰 1 站互调已钉）。
3. FUN_6f055540 被剥尾随字节的内部位序语义（BGRA/RGBA 中 α 位序未定谳；输出域不受影响＝旗 0 支 0xFF 重承载）。
4. Storm!269/271 的 Storm 侧语义（流读取/seek 原语候选；需切桥目标，同 Ordinal_465 沿 E-0092 未决⑥）。
5. arg3≠0 支静态不可达（死支候选）的运行期可达性＝运行期他机纪律。
6. e0046 沿留原样维持：RLE·色映射·16bpp 拒绝面（已定谳不变）／war3.mpq 319 名实存异写直取／`.tga` 先于 `.blp` 双后缀解析消费面。

## 验证结果（实际输出）

- 探针双跑：`python -I evidence/parsers/probe_tga_loader_alpha_host.py "testdata/WarcraftIIIFrozenThrone/Game.dll"` 两遍 stdout 逐字节 diff 同（.local/platform-ev/run1.txt/run2.txt），`tga-loader-alpha-host 探针 61/61 ALL-GREEN`，SHA256:3c35c07a0d955324b18fe498c7085561534e9676af1c49610784103eadad5d7d。摘要落 evidence/summaries/tga-loader-alpha-host-20261215.txt。
- 取证过程自纠 23 笔全为探针自身钉值/编码缺陷（iat base 两处漏加、disasm 缺 ret 终止穿尾、行号锚站址 0x6f054a1f→0x6f054a1a、尾段窗 0x6f054994→0x6f054996、FUN_6f055540 门站 0x6f055560/0x6f05556A→0x6f055556/0x6f055560、旗字节窗站 1/3 起点 site−3→site−5、thunk FF 15→FF 25）＝「自检红先核自己钉值」先例续证。
- 纯取证零码刀：零 cargo 面，未跑（无需）；全量未跑（多窗口令）。

## 账目

- docs/evidence/e0046.md（增补节，BLOBFILE 自 HEAD blob 尾追加，混合行尾前缀原样）
- docs/tracks/tr-storm.md（前沿行改写，BLOBFILE 自 HEAD blob，纯 LF 仅 L9 变化）
- evidence/parsers/probe_tga_loader_alpha_host.py（新件）
- evidence/summaries/tga-loader-alpha-host-20261215.txt（新件）
- .zcode/plans/platform-ev-tga-alpha-20261215.md（本记录）
- 工作件 .local/platform-ev/ 不入仓
- EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途 M 件零触碰零卷入
