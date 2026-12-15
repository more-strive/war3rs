# 任务记录：PLATFORM-EV TGA-ALPHA 装载域取证窗（2026-12-15）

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
