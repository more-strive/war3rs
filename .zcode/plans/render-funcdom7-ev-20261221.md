# RENDER-FUNCDOM7-EV 任务记录（render 台账 R311·2026-12-21·取证窗续棒）

## 目标
R309 节沿留②兑现＝CRT teardown 链 init 侧配对体定谳（机读）＋teardown caller 站带归属定谳＋CRT 域词外延 slot 全普查。零桥 capstone＋Storm.dll PE 直读，零新 REA job，零码。

## 证据 ID / 依赖
- join 基：e0291 注记一百零七〔R306 F_BANDS〕/一百一十三〔R309 F_BAND_SEGS〕探针 PIN ast 提取；E-0221〔ba80〕骨架引用即闭零重证。
- 资源：testdata/WarcraftIIIFrozenThrone/Storm.dll（sha256 f8f519cf…e63eb 动前实跑一致）。
- builder：.local/render-funcdom-ev-r299/{recon7.py,recon7b.py,recon7c.py,recon7d.py,recon7e.py,facts7.json,gen_probe7.py,build_blobs7.py,note115.txt,ledger311.txt,front311.txt}（不入仓）。

## 实现范围（落档不落码）
1. **init 侧配对体**：CRT 族导入 11 槽机读（261 导入全普查）＋jmp-thunk 带 0x1503fd8e 60B/12 insns cc_wall extent/sha256 首钉（至 0x1503fdca int3 墙）＝{fd8e=jmp[0x15041218]→_initterm·fd94=jmp[0x15041214]→_initterm_e·fd9a push/call/pop/ret 反入 trampoline·fda6..fdc4 六 jmp 桩}＝位处三族带外（OUTSIDE）；上游 E8 callers {0x1503f492→_initterm_e 桩·0x1503f4a7→_initterm 桩}∈GAP 带＝启动序位序机读（f492 低址先现于 f4a7·语义 UNPROVEN 仅位序观察）。
2. **teardown caller 归属**：E8 全扫描＝FAM1 内 4 站 {_unlock←0x1503ecb8/__dllonexit←0x1503ec7e/__crtUnhandledException←0x1503ecec/__crtTerminateProcess←0x1503ed09}＋GAP 带 3 站 {type_info dtor←0x1503f237/_amsg_exit←0x1503f35a/0x1503f477}。
3. **GAP 带** [0x1503eef7,0x1503fad4) 3037B＝init/startup 未钉域（五站俱在）＝own-body 展开域窗沿留承。
4. **CRT 域词外延**：_initterm/_initterm_e/_lock 三槽新增机读＝slot 级外延闭面；业务语义域词 UNPROVEN 承。

## 生成期检查侧红勘正（三笔全检查侧·零机器读数改动）
1. fb52 桩名手抄错配（_except_handler4_common→??1type_info@@UAE@XZ＝F_BAND_SEGS 站表机读为凭·eh4_common 桩头实为 0x1503fb58）。
2. host extent 异基（recon7 disasm-until-ret 24B 至 fda6→pin_canon cc_wall 60B 至 fdca＝单一基归一）。
3. R306 PIN「ff25_slots」实为 ff25/ff15 混载 IAT 站表（ec3f/ecd7 为 ff15 call [IAT]）＝探针 walk 双形并录。

## 验证结果
- probe_render_funcdom7_ev.py **87/87 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 7f740e4ca128c93b4335c61eeffe3d8e6281a178fe39a5d7b27b9bf211a74138；摘要 render-funcdom7-ev.txt 2552B 纯 LF；探针 26377B sha da23784646bb3704382c922d3109872b1e77abad8062ffec73263f4fb95222a8。
- evidence_index_format 隔离树（isotree7）实测 6 passed 0 failed（HEAD 态与本刀 EVIDENCE blob 形态双跑）。
- **全量未跑（多窗口令）**。

## 未决项 / 沿留（R313 起·按需域窗）
1. GAP 带 3037B own-body 展开＝域窗另刀（startup 域 f492/f4a7 宿主体＋f237/f35a/f477 所在体）。
2. init/teardown 全链业务语义域词＝域窗承（位序/归属机读已闭合）。
3. fd8e 带六 jmp 桩（fda6..fdc4）对应 IAT 槽（0x15041210/0x150412e8/0x15041424/0x15041420/0x15041428/0x150410ec）解名＝域窗随带面补。
4. R311 沿留①②③④（ee0c/ef00 归容谱新宿主 14 件 own-body/off 0x8 同构形族域词/六阶 4 靶域词＋#581 外部入口）＋R305/R304 及更早沿留承原样。

## 对账与纪律
- 开工 fetch HEAD==origin/main==7fa833614（本窗 R309 落库笔）；班中基点前移三笔 {6caacbec1 STORMTARG6 R310＝让号→afaf0ff8d SAVE-E0092FIX-W save 域异档零交集→f8c1f5a67 STORMTARG7 R311＝注记一百一十五＝连环先落＝本窗再让号改取 **R312＋注记一百一十六**〔㊱连环让号〕}；提交前重 fetch＝基点=本地 HEAD f8c1f5a67（其未推提交含共享档改动＝blob 自本地 HEAD 构造天然含其行〔形态⑱〕·push 随带无害）。
- 零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates；零新 REA job；盘面他窗在途件零触碰（sdbhost20 系 M／audio-* plans ??／push_err 系 ??）。
- 共享档四件 BLOBFILE 自 HEAD blob（f8c1f5a67）构造·显式 --base；EVIDENCE cell6＝FUNCDOM6（R309）段迁档瘦身＋尾加段「；FUNCDOM7（R312）」格 154→154≤160（余量 6）·CR 397 守恒·恰一行差；e0291 注记一百一十六尾追加（一百一十五节 STORMTARG7 笔承原样零触碰）；台账第312轮节（R297–R311 在基零触碰）；tr-render 前沿 R312 置顶（动态锚〔R311 STORMTARG7 行〕1:1 前插·198→199）。
