# RENDER-SDBHOST12-EV 任务记录（2026-12-19·render 台账 R218·调度派工新窗·纯取证零码）

## 目标与身份

- 本窗＝render 线取证窗 RENDER-SDBHOST12-EV（ZCode 派工体系窗·GLM-5.3-Flash·调度派工新窗·SDBHOST 世系接续·非死窗接替·无在途稿消化义务）。前棒 RENDER-SDBHOST11-EV（sess_7aecbfe0）R216/R217 两棒落库后收班退休（ListSessions 现态 idle）。
- 任务面＝worldrender 台账 R217 节沿留移交主面：①登记桩带余八件 own-body（任务书所列 0x6f017a80／a90／aa0／b00／b30／b50／b70／b90）；余力③非标序言族 55B/13 同形 156 项逐项域归容（虚表 slot3 join 全谱）＋族内零引用 9 项／E8-only 12 项 own-body。不取：②两带 slot0/slot1 运行期调用面与④死码候选族运行期判别（归他机·承原样）。
- 本窗＝纯取证零码；零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台；crates/ 零触碰。

## 开工对账与取号（时序）

- 开工 fetch＝origin/main==HEAD==1dae4c206（调度基点同值＝R217 勘正笔落库点）＝sentinel clean＝台账末节现读 R217 零占取 R218＝「第218轮」撞号 pickaxe 全库零命中＝件名谱 sdbhost18 现查空闲（10–17 谱已被占用；`git ls-files`／`git grep` 零命中）。任务记录件名 render-sdbhost12-ev-20261219.md 零在档；`.local/render-sdbhost12-ev/` 早于本窗已存在（R212 时代窗历史工作件）＝非本窗件零触碰＝本窗工作件全用独立目录 `.local/render-sdbhost12ev-r218/`。
- 班中基点前移一笔＝**ef24b569a**（MENU-ARMHOSTS-W·menu 台账 R493 写码落码·e0246/tr-glue/EVIDENCE E-0246 行/crates glue gameui 域·其窗自行推远）＝与本窗三共享档及新件零交集（`git diff --name-only 1dae4c206..ef24b569a` 名单核证）＝blob 自 ef24b569a HEAD blob 重建·--base ef24b569a＝其开工期在途盘面件（glue/gameui.rs M＋glue/gameui/vt3_dispatch 新件＋tests 套件＋任务记录）零触碰零卷入。
- ListSessions 核避让＝无同面在跑窗（同批并行窗＝BATTLE-CARRY15-EV〔R553 已落库 db9dc0874〕／MENU-ARMHOSTS-W，均非 render 域）。
- 查库先行（地址两形 0x6f… 全形＋0f… 简写形分别拼对·docs/evidence 全文＋evidence/ 全树〔含 raw／summaries／parsers〕＋.zcode/plans＋crates；阳性对照 0x6f6e9e90 19 命中／0x6f017ab0 18 命中）：
  - 首轮回环把简写形拼成 `0x`+去 6f 的串（应为 `0f`+去 6f）＝族员 197 项整批假阴性（连已知在档的 0x6f6ed970 也零）＝加已知在档串阳性对照后抓出并重查＝教训：零命中落笔前必做阳性对照（记忆在案族当日再证）。
  - 主面八址＝0x6f017a60／a90／aa0／b30／b50／b70 仅 R217 探针 STUB_BAND／INITDW 与摘要行（块表/表项读数）·own-body 零在档；**0x6f017b90 三条体在档**（evidence/summaries/e0250g-agile-asm.txt:1529《写站 thunk》＋blight-ev2-static.txt:14＋e0328-supp1-static-asm.txt:19＋e0327/e0328 正文）与 **0x6f017b00 四站站级在档**（skirt23＝e0300 增补 R177 节）＝引用即闭＝R217「八件 SEQ 零在档」其中两件为前棒查库假阴性。
  - callee 层零在档＝0x6f94c5b0／c5d0／c5f0／c7b0／c7c0／c7d0、0x6f6e9a30／0x6f6ead30、活簇桩 0x6f001340/360/380、活析构 thunk 0x6f9428a0/b0/c0、三池对象 0x6fbb8020/34/48、指针槽 0x6fbedb60；既档＝0x6f94c610（R217）／0x6f94c630·c700（R213 ORCHA/B）／0x6f94c6e0（skirt23）／池 ctor 0x6f04d0a0（E-0071／E-0075／E-0308）／空析构 0x6f04d0e0／float 助手 0x6f053b90／atexit 0x6f77121f／eh 向量 0x6f771ab4·b16／free 桩 0x6f1205ce／0x6fbeda10（E-0329 MinimapIconArtCache）／0x6fbeda68（sdbhost7 CImVector1.data）／0x6f008af0（e0257 CRT init）／init 表槽 0x6f950808/80c（E-0340⑦／wsim-ev33 C13）。
  - 族面＝156 同形体地址在档命中全为 R217 自身族表行（vt→RTTI 类名 join 全新）；非同形零引用 9＋E8-only 6 共 15 件真零在档，另 8 件他域在档（0x6f2c2cd0／0x6f391eb0／0x6f682ae0＝raw 内嵌；0x6f310f20＝E-0219；0x6f66e310／0x6f66ecd0＝battle-ordreal／clickconfirm；0x6f391f00＝E-0246；0x6f76f040＝e0300 dlghost／e0313）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 S0 断言）。

## 证据 ID 与资源/REA 依赖

- 消费既档：e0300 增补八十三（R217 登记桩 ab0／ae0／b10·atexit 析构体 c610·登记桩带块表后 10 块·族表 197 项普查）＋增补八十二（A/B slot3 清理体＝同形族原型 0x6f6ed970）＋增补七十九（ORCHA/B）＋skirt23 节（登记桩 b00 站级／析构体 c6e0）＋e0250g-agile-asm／blight-ev2-static／e0328-supp1-static-asm（b90／ba0 float 写站 thunk）＋E-0329（MinimapIconArtCache）＋sdbhost7（CImVector1.data 槽）＋E-0071／E-0075／E-0308（池 ctor）＋e0257（CRT init 0x6f008af0）＋E-0340⑦／wsim-ev33 C13（动态 init 表槽）＋E-0279／E-0333（atexit 称谓）＋e0231／e0333（eh 向量称谓）＋e0053 事实⑧（Storm!#403 free 桩）＋他域 8 件（E-0219／E-0246／battle-ordreal／clickconfirm／dlghost／e0313／raw 三件）＝零重证。
- 零 REA job；探针 builder 自 recon_out18.json／recon_out18e.json 机械产出零手抄。

## 实现范围（定谳摘要·零行为代码）

- **①登记桩带真界勘正**＝R217 所记首块 0x6f017a80 4B/3＝带下界切体伪块（落在 FUN_6f017a60 的 call rel32 第 4–5 字节·非函数入口·全镜像零指针）→真界 [0x6f017a60,0x6f017ba0) cc 界分块×11（后 10 块零漂移·11 块起点全落 cc 墙后）；首件 FUN_6f017a60 36B/10＝eh 向量构造登记桩（MinimapIconArtCache 五槽数组 0x6fbeda10·ab0 孪生＝掩码后 diff 恰 count imm8）。
- **登记桩带余件 own-body SEQ 七件**＝FUN_6f017a60 36B/10＋FUN_6f017a90／aa0／b00 12B/4×3 纯 atexit 登记桩＋FUN_6f017b30／b50／b70 29B/8×3 静态池对象构造登记桩（ctor 0x6f04d0a0·实参 (0x80,0x40)／(0x200,0x20)／(0x80,0x1c)）；b90／ba0 float 写站 thunk 引用即闭复钉。
- **atexit 析构体 own-body 六件**＝FUN_6f94c5b0 20B/6＋FUN_6f94c5d0／c5f0 25B/9×2 静态指针槽释放体（Storm!#403 debug-free 四参形·tag＝类型描述符名串 .?AVCImVector@NTempest@@／.?AUC4Pixel@@）＋FUN_6f94c7b0／c7c0／c7d0 10B/2×3 池析构 thunk→空析构 0x6f04d0e0＝十登记桩 push 站↔十析构体 dw 恰 1 对合。
- **MinimapIconArtCache 元素 ctor/dtor**＝FUN_6f6e9a30 30B/6（与 0x6f0d3de0 逐字节恒等双副本）＋FUN_6f6ead30 23B/9（与 0x6f0d4ee0 仅 call rel32 四字节异）。
- **动态初始化函数指针表全界** [0x6f94eb58,0x6f950a94) 1999 项零重复；宽带成员 32 项 idx 1836–1868；带内九件各在表恰 1＝b30／b50／b70 不在表。
- **三静态池对象重复初始化簇**＝三对象各 29 处 ctor 邻接构造站＝在表独立桩仅 0x6f001340／360/380（own-body 新钉）＋内嵌站 0x6f008af0＝不在表 83 桩（含 b30／b50／b70）全镜像四通道零引用＋其析构 thunk 83 件仅登记桩一处引用＝静态死码候选（活簇与死簇归一形逐字节恒等）；E-0075 事实④同族交叉印证（0x6fbb8be8 五站＝在表 1＋不在表 4）。
- **③非标序言族域归容全表**＝197 项（dw-only 167／multi 7／E8-only 12／E9-only 2／零引用 9·jcc 通道零）；同形 156 体全为虚表 slot3 成员→199 个不同类名（TSHashTable×156／TAllocatorHashTable×35／TSHashTable_P×3＋非模板类 5）＝两带 A/B 仅为其二；非同形 own-body SEQ 15 件（零引用 9＋E8-only 6）＋引用即闭复钉 8 件＋caller 站 24 宿主包含核。
- **勘正候选四笔**（历史节原文不回改·e0300 增补八十四 §B 正引）＝①R217 带下界切体伪块（0x6f017a80 非函数入口）②R217「八件 SEQ 零在档」之 b90／b00 实为既档 ③E-0071「min(4,arg1)/min(1,arg2)」措辞与机器读数相反（cmovb＝下夹紧 max·归 E-0071 域窗裁定）④R216/R217「TSHashTable 模板实例族」口径精化（slot3 清理形跨模板共用）。

## 未决项（沿留移交·R219 起·按需域窗·已写台账节与前沿行）

1. 宽带 [0x6f017800,0x6f017d00) 零在档登记桩 15 件 own-body（0x6f017830／a30／bd0／be0／c30／c50／c60／c70／c80／ca0／cb0／cc0／cd0／ce0／cf0）。
2. 死簇运行期判别（池对象死簇 83 桩＋83 atexit thunk·非同形零引用 9 件·归他机）。
3. 三静态池对象元素类型业务名；MinimapIconArtCache 元素 16B 布局写方（E-0329 域）；同形 156 体两 call 目标逐族 own-body（按需）。
4. 非同形 multi 7／dw-only 11 中零在档两件 own-body（0x6f2d7270／0x6f7f6880）；静态指针槽 0x6fbedb60／0x6fbeda68 写方普查（按需）。
5. 承原样＝R217 沿留②④＋R215③④⑤＋R214②③＋R213③⑥＋R212②③④＋R211④＋R209⑤＋R208④⑤⑥＋R202②③⑤⑥⑦＋R194①③④/R192①③–⑦/R193②–④/R191②–⑤＋R190③–⑦＋E-0229＋R197 +0xb7＋R200 新增按需①④。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_sdbhost18_ev.py`：首跑自检红 36 笔＝全探针/生成器侧修正（push imm8 钉值须存 capstone op_str 原串〔`5` 而非 `0x5`·R217 同坑当日再犯〕／活死簇掩码口径／names_same 统计口径／广域 callee 巨量 caller 表改钉计数）＝期望值零改动＝二进制事实零改动；生成期另修 Key/Name/Type 错数处与 heredoc 吞反斜杠断串一处（改走 Edit 工具）。
- 终态＝**379/379 PASS**＝--write 双跑均 379/379 EXIT=0（摘要 `evidence/summaries/render-sdbhost18-ev.txt` 87625B 纯 LF·CR=0）＝--check 复跑 **CHECK: SAME** 同哈希 sha256 c5b6188441dc5661d98626d0c69e9ef097b8f9cc4f2b5649133a222d582c7d2c。
- census 单遍索引（E8／E9／jcc rel32）＋dword 全节 find 双通道；recon（zb18.py）与探针为两套独立实现同读数（rows／thunks 整表相等断言）。
- 纯取证零码：crates/ 零触碰·零 REA job·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台·cargo 门不适用（EVIDENCE.md/TRACKS.md 索引 token 零触碰＝evidence_index_format 不适用）·**全量未跑（多窗口令）**。

## 账目

- docs/evidence/e0300.md（增补八十四节·BLOBFILE 自 ef24b569a HEAD blob 纯 CRLF 形尾追加·CR 守恒断言内置·显式 --base）＋台账 R218 节（blob 纯 LF·显式 --base）＋docs/tracks/tr-render.md（前沿 R218 置顶·R217 降次位·动态锚 1:1 前插·重复短语守卫）＋evidence/parsers/probe_render_sdbhost18_ev.py＋evidence/summaries/render-sdbhost18-ev.txt 两新件＋本任务记录新件＝crates/ 零触碰＝他窗在途件零触碰零卷入＝工作件留 .local/render-sdbhost12ev-r218/（recon18*.py／zb18.py／bp18.py／recon_out18*.json／模板三段／gen_texts18.py／build_blobs18.py／blob 件）不入仓。
- 本刀落库即收班不自任接续〔落库即补位制〕。
