# RENDER-TXTNORM2-EV 任务记录（render worldrender 线·w44 第189轮·纯取证零码·续棒窗）

## 目标
R188 节沿留移交⑤闭合：FUN_6f7023a0 callee 谱七体 own-body＝属性解析域语义面（FUN_6f6c8d20 4CC 名→键值组合／FUN_6f6d5790 注册表环查／0x6f706020/0x6f704510/0x6f7061b0/0x6f7004d0 四单例 getter／slot3 虚槽宿主类）。续棒窗零行为代码。

## 开工对账
- fetch 后 origin/main=80af2c4d（AUDIO-OPENCHAIN-EV 落库·audio 轮 83）＝台账真身末节现读 R188＝取 **R189** 零撞号；e0300 末节＝增补五十四＝本刀取 **增补五十五**。
- 沿留⑤全库零消费（R188 节沿留行现读含⑤·无人接）；TXTNORM2 件名零撞库。
- 资源依赖＝testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716…0c3a 探针 S0 断言 PASS）；零 REA job（零桥 capstone PE 直读）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。

## 证据 ID 与查库（语义面既档分裂·own-body 空洞成立）
- **FUN_6f6c8d20**：语义既档＝e0300 增补六 O（4CC→dword）＋W12-5 勘正（LE 打包公式·非 big-endian）＝引用不重证；own-body 未钉＝本刀补钉。
- **FUN_6f6d5790**：语义既档＝E-0229「＝FUN_6f6d5740 主查＋this+0x1cc 门→FUN_6f6d5300 fallback（CDoodads 双库·两带互斥序无关）」＝引用不重证；own-body 未钉＝本刀补钉。
- **四 getter**：e0340 ⑦「七记录类 DB 懒单例 getter 全闭＝同构 133B/5 块 SEH 访问器族＋{getter→DAT→ctor→RTTI 类名→分配尺寸} 钉值表＋DB_GETTER_PINS 落码」全闭在档＝**引用即闭零重证**；本刀只做复验级 join。
- **slot3 虚槽宿主类**：零在档＝新面＝本刀 own-body 全形＋共享族裁定。
- 零桥探针复用配方＝probe_render_txtnorm_ev.py（R188 同族）/probe_e0324 load_pe/va2off。

## 实现范围（纯取证·定谳面＝e0300 增补五十五）
1. **FUN_6f6c8d20 own-body**＝[0x6f6c8d20,0x6f6c8d3f) 31B/11 条无序言形＝4CC→LE 键 dword（位移链数值对拍＝W12-5 公式逐项全符·'GLDI'→0x49444C47 首字符 LSB·与常规大端 4CC 键反序）。
2. **FUN_6f6d5790 own-body**＝[0x6f6d5790,0x6f6d57d4) 68B/27 条三出口 ret 0xc＝主查 FUN_6f6d5740 命中返 1｜this+0x1cc 门→FUN_6f6d5300 fallback 返回直穿｜全未中返 0＝E-0229 L514 站级复钉（站 0x6f6d579c/0x6f6d57b5/0x6f6d57c3）。
3. **四 getter**＝e0340 ⑦ 引用即闭；复验级＝ctor vt 写站四站对合（0x6fa5272c/54/370/a4＝⑦例证全符）＋DAT 四槽 BSS 盘面无字节惰建零初值。
4. **slot3 共享实现 FUN_6f6ceba0 own-body 全形**＝[0x6f6ceba0,0x6f6cec66) 198B/75 条双出口 ret 0xc＝门 [this+0x1cc]→FUN_6f6c8d00 id→键串→双槽环 edi∈[0,2)（[this+0x1d4+edi*8] 主库+fallback）→FUN_6f6c9ec0 带键查命中 FUN_6f6cdc00｜FUN_6f6cd480 id 查≠id→ebx=eax id 映射→环尽 FUN_6f6ceb40 尾查直穿＝callee 真界窗恰 7 站 6 目标＋E8/E9/push/rva 全零＋lit 恰 8＝纯虚槽派发零直调。
5. **八 vt slot3 共享族**＝{CWEDatabaseCustom/CAbilityDB/CUnitDB/CItemDB/CBuffDB/CDoodadDB/CDestructableDB/CUpgradeDB} slot3 全同 0x6f6ceba0＋slots1/2/4/5 全共享·slot0 各异＝八类基类虚表骨架形；COL→TD+8 内联名串八名全符（'.?AV…@@'）＝e0340 ⑦ 类名互证。
6. **R188 语境两级调用图闭**＝文本规范体→属性解析体→四 getter→slot3 共享实现 float 直穿＝'<name[,flag][%][+]>' 取值链完整闭合。

## 验证结果
- 探针 `evidence/parsers/probe_render_txtnorm2_ev.py` **23/23 PASS**＝--write 双跑＋--check 同哈希 sha256 `40e1a8dad4f827d4979ab204d676fbab365fc01a3c9418f9c16cac4b877642d3`（摘要 13347B 纯 LF）＝SEQ 三段 113 条（11+27+75）capstone 机器解码零手抄＋关键站钉值 29 笔断言。
- 自检红三轮 9 笔全自身钉值/算术缺陷：D1 三站偏移串位（0x15→0x14/0x18→0x17/0x1A→0x19）·D2 条数 25→27 机器读数·D3 head 串比较 4B vs 3B 笔误·D4 体长算术错（0x2C6 窗误当体长·真体 0xC6=198B）＋lit 6→8 扩八 vt 族＝机器读数为准修正。
- 同域回归＝txtnorm/dlghost/dtor/skirt26/skirt27 五支 --check 全 SAME（b06caade…/91edf4d8…/f325376a…/4f1cdea1…/67c92315…＝零污染）。
- 纯取证零码＝cargo 门不适用（不改 EVIDENCE.md/TRACKS.md 索引 token）；全量未跑（多窗口令）。

## 坑笔（本刀实录）
- TD 名串在 TD+8 处**内联**非指针（指针读法＝串前 4 字节小端假空 b''）；「+8 名串实读」＝cstr(td+8) 直读。
- 真界窗解码须过滤跨界指令：0x2C6 窗 capstone 跨 int3 垫吞邻体（0x6f6cec70 起 callee 站 0x6f6cece1+ 伪影归邻体）；体长算术独立复核（窗≠体）。

## 登记面
`docs/evidence/e0300.md` 增补五十五节（BLOBFILE 自 80af2c4d HEAD blob 纯 CRLF 形尾追加·显式 --base）＋台账 R189 节（blob 纯 LF）＋`docs/tracks/tr-render.md`（前沿行第 189 轮置顶·第 188 轮降前序·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件。crates/ 零触碰；他窗在途件（用户窗 render/battle 行为域＋CMD-EMIT3-W 域）零触碰零代修零卷入。工作件留 `.local/render-txtnorm-ev/` 不入仓。

## 未决项（沿留移交·第 190 轮起）
①slot3 五 callee own-body（本刀新增·按需＝FUN_6f6ceb40 尾查/FUN_6f6c9ec0 带键查/FUN_6f6cd480 id 查/FUN_6f6cdc00 命中取值/FUN_6f6c8d00 id→键串）②R188 沿留①SoundInfo 字段域三 callee③七写壳活性通道④FUN_6f6ff420 大体⑤两原语 64 宿主体级⑥旗 dword Storm.dll!501 盘外⑦FUN_6f6ecba0 环语义⑧BSS 槽运行期⑨Storm!264＝Storm 域窗⑩FUN_6f0e3830＝增补九 I1 待桥维持⑪增补九 I 其余项＋E-0229「FUN_6f6d5740 目标库解析体」承原样＝**R188 沿留⑤就此闭合**。

## 可写刀面（取证闭合·可独立实现面）
「FDF/WESTRING 文本规范化＋'<属性>' 替换」完整语义链已闭合可落码：消费面＝e0300 增补五十二 D（FUN_6f704c00 三臂跳表/44 项 byte 重映射）＋增补五十四 A（FUN_6f7023a0 协议）＋增补五十五 A/B/D/E（LE 键/双库门/slot3 双槽取值协议）。验收入口＝三节 SEQ 表＋探针 --check。交独立写码窗。
