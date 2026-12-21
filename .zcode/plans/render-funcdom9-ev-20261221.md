# RENDER-FUNCDOM9-EV 任务记录（render 台账 R317·2026-12-21·取证窗续棒）

## 目标
R314 节沿留②兑现＝共享槽 0x15049700 静态值＋写方普查（机读）；余力＝R315② 3 件名体解名。零桥 capstone＋Storm.dll PE 直读，零新 REA job，零码。

## 证据 ID / 依赖
- join 基：e0291 注记一百一十八〔R314 FACE_A〕/一百一十七〔R313 BODIES 13 钉〕探针 PIN ast 提取；e0033 既档承（461→0x1501c790/191→0x15025ef0）；e0227 role 承档（08ed0 GMFA 栈回溯回调）。
- 资源：testdata/WarcraftIIIFrozenThrone/Storm.dll（sha256 f8f519cf…e63eb 动前实跑一致）＋Game.dll e04d1716…0c3a 动前实跑一致。
- builder：.local/render-funcdom-ev-r299/{recon9.py,facts9.json,gen_probe9.py,build_blobs10.py,note121.txt,ledger317.txt,front317.txt}（不入仓）。

## 实现范围（落档不落码）
1. **槽静态**：.data 0x15049700 值 0xBB40E64E＋对偶槽 0x15049704 值 0x44BF19B1＝逐位取反关系机读＝MSVC /GS __security_cookie 对偶槽（工具链惯例级域词·语义承域窗）；.rdata 指针槽 1 处 0x15045614。
2. **写方普查**：.text 全谱 155 站＝{151 a1 mov eax,[0x15049700] MEM_LOAD＋4 IMM32_USE（3 or＋1 push）}＝零 MEM_STORE＝**.text 零直写站定谳**（运行期间接写域 UNPROVEN 承）；站宿主归容 150 件（CC 墙最近头＋extent 包含校验·unresolved 0）＝138 件 extent/sha256 登记级首钉＋既钉 13 钉对拍 {12 全合＋0x1502a130 零 cookie 站＝机器负事实}；家族五站 join all-present（+13 a1 站）。
3. **余力 3 件名体**：ord191 ?SetFilePointer@SFile@@SGKPAV1@JPAJK@Z→0x15025ef0（live 地址表逐位合＋R313 PIN extent join＝名体双 join 闭合）；ord461→0x1501c790（无名序号·live 逐位合＋e0033 既档承双逐位合）；08ed0＝e0227 GMFA role 承档＋R314 同构族宿主 0＋cookie a1 站＝同体三档面互证；导出目录机读 {Base=101·814 函数·54 具名·SFile 族 18 枚}。

## 生成期检查侧红勘正（四笔全检查侧·零机器读数改动）
1. 体头回扫 CC 落点在墙内＝补前跳过墙步。
2. VA→TXB 索引 txoff/txva 错位（站扫描零命中根因）。
3. 导出序数 Base@eo+0x10 未读（ord461/191 查表 None 根因）。
4. heredoc 反斜杠吞字（imm32 字面损坏＝字节级替换修）。

## 验证结果
- probe_render_funcdom9_ev.py **187/187 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 f3266e295db109fc5e525db183809618d5041423c7db3666f1e8057aad4750e9；摘要 render-funcdom9-ev.txt 1842B 纯 LF；探针 89783B sha 2e84f289439848b4341c05db77ae28a5365887e9543ceff314db21342a7e4e54。
- evidence_index_format 隔离树（isotree7）实测 6 passed 0 failed（HEAD 态＝dc66074c4 与本刀 EVIDENCE blob 形态双跑）。
- **全量未跑（多窗口令）**。

## 未决项 / 沿留（R318 起·按需域窗）
1. cookie 语义域词（/GS 惯例级命名承·产品行为域词）＝域窗承。
2. 家族宿主 own-body 逐句（138 件新钉 extent 择要展开）＝域窗另刀。
3. 运行期间接写域（经指针间接写 0x15049700 谱）＝域窗/他机承。
4. R316 沿留①②③④⑤承原样（48 靶 own-body/too_long 伪界真界/ord 10 靶名体/newt 44 靶宽谱）＋R315②其余 5 件域词＋R315①③④承原样＋R314①③＋R313③④＋R312①②③及更早承原样。

## 对账与纪律
- 开工 fetch HEAD==origin/main==022051060（STORMTARG9 R315 笔）；班中基点前移一笔 dc66074c4（RENDER-STORMTARG10-EV render 台账 R316＝注记一百二十＝姊妹窗先落＝本窗让号改取 **R317＋注记一百二十一**〔㊱连环让号·四度撞号链 R310→R311→R313→R316 全让〕）；提交前重 fetch＝origin/main==dc66074c4 已推远＝blob 构造基==提交基；R317/注记一百二十一/funcdom9 六处零占用现读核。
- 零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 crates；零新 REA job；盘面他窗在途件零触碰（sdbhost20 系 M／audio-* plans ??／push_err 系 ??）。
- 共享档四件 BLOBFILE 自 HEAD blob（dc66074c4）构造·显式 --base；EVIDENCE cell6＝尾加段「；FUNCDOM9（R317）」格 132→147≤160（余量 13＝STORMTARG10 姊妹窗已迁两段免再治理）·CR 397 守恒·恰一行差；e0291 注记一百二十一尾追加（一百二十节 STORMTARG10 笔承原样零触碰）；台账第317轮节（R297–R316 在基零触碰）；tr-render 前沿 R317 置顶（动态锚〔R316 STORMTARG10 行〕1:1 前插·203→204）。
