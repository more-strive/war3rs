# 菜单像素面取证窗 M5（2026-11-30）：提交站／帧 alpha 相抵／角层 z 域与光照／进菜单瞬态——任务记录

日期：2026-11-30。窗口：菜单像素面纯取证窗（任务书「M5 窗」）。零 `crates/` 触碰、零 REA job、零 War3.exe 启动／attach、零视觉模型／OCR／图像生成／截图判读。
取证＝查库先行＋零桥 capstone 直读盘面 Game.dll＋`evidence/parsers/uc_emu32.py`（unicorn 2.1.4）执行真实字节。

## 目标

处置 E-0304 现行未决 v6 的 ⑮⑯⑪，裁掉一处库内相抵（Background 帧 alpha 0.5 的读者面：E-0303 事实③ × E-0277 事实⑦），闭角层光照半边，给下一把菜单写码刀铺契约。六问按值序：Q1 背景模型提交站与三层帧子链序（帧×提交×冲刷时序表）；Q2 Background 帧 alpha 0.5 的帧侧消费链（裁相抵）；Q3 角层帧路投影 z 域与合成层遍历站的叠加；Q4 进菜单瞬态过渡；Q5 角层光照半边（旗值／有效态／雾因子／消费契约）；Q6（余量）GL 规范条款登记与运行期读点配方。第 71 轮包 `dc0a8189…` 用户尚未目测；班中若回执新缺陷则新缺陷优先。

## 开工核对

- HEAD：开工 `e397284c`（=origin/main，`git fetch` 后同值）；工作树仅三份未跟踪派工档（`parallel-development-prompts-20261128/-20261130/-20261130b.md`，他窗件，不碰）。
- 目标身份：War3.exe sha256 `487622df…e0f2`、Game.dll sha256 `e04d1716…0c3a`（`testdata/WarcraftIIIFrozenThrone/`，`sha256sum` 逐位符）。
- 任务书引用的提交 `3687539f`（第 71 轮码）、`e374f151`、`e397284c` 在 main 可见；E-0303／E-0304／E-0233 三档在档。
- 共享 REA 桥：`node D:/tools/rea-snapshots/rea-job.mjs --status` ⇒ **驱动未运行、Ghidra 桥冷、队列计数 17**（冷桥时该计数含探针文件）。按纪律不预热、不开冷桥、不动队列；本窗全程零桥。Ghidra 伪码与 xrefs 列为待桥项（桥若被用户预热再补）。
- 项目记忆 `war3rs-window-common-prompt` 在档并已照做；二级索引 `INDEX-menu.md` 已读。

## 证据 ID、资源与依赖

- **证据 ID**：E-0304（增补六：Q1／Q3／Q4／Q5，事实㉜起、消费契约 v5、未决 v7）、E-0303（增补节：Q2 事实③ 读者面复核与勘正候选）、E-0233（增补节：Q1／Q3 的帧树与 z 域部分，闭未决②与第 70 轮未决 4）。引用 E-0277⑦、E-0276、E-0297（增补注记六、运行期注记）、E-0295（事实⑤、增补注记五／六／九）、E-0216①④、E-0223②、E-0270（增补 R30）、E-0017／E-0021／E-0059／E-0070、E-0124①、E-0177。
- **查库命中（零新 job）**：摘要 `e0303-devstate-cull-ev.txt`、`e0304-model-light-chain.txt`、`e0297-logo-framepath.txt`、`e0295r-updomain.txt`、`e0004-gluemgr-funcs.txt`、`e0004-gluemgr-overrides.txt`；解析器 `e0303_devstate_cull_ev_extract.py`、`e0304_model_light_chain_extract.py`、`probe_e0297_logo_framepath.py`、`uc_emu32.py`、`zero_disasm_cs.py`／`zero_disasm_func.py`；运行期原始读数 `evidence/experiments/e0304-rt-menu-lights-fog.md`（40 样本，只读解析、不重采）。
- **语料**：`MainMenu3d.mdx`、`MainMenu3D_exp.mdx`、角层四档、Logo 两档（本机 1.27 安装 MPQ 生效链；探针按覆盖序直读，不落盘）。
- **规范文本**：OpenGL 1.2.1（Version 1.2.1 – April 1, 1999，`https://registry.khronos.org/OpenGL/specs/gl/glspec121.pdf`，PDF sha256 `5e71467cbd9aa08ec3030b32888b5829f8f1339bdf4e105cd251ecaa1490a37d`；副本只留本机 `.local/`，不入仓）；GL 枚举取本机 cargo registry `khronos_api-3.1.0/api/xml/gl.xml`。
- **REA 依赖**：无（零 job）。

## 产物

- 探针 `evidence/parsers/e0304_submit_ev_extract.py` v1（sha256 `de9b10dc7acba6296451ee7a651873634601ded5a8120558065afc93fe177f61`，1918 行，LF）。
- 摘要 `evidence/summaries/e0304-submit-ev.txt`（**132/132**，333 行，sha256 `cdaa94099d58a8df48f8fc35cf90508e9ba926b21f438d4e8906ef0c37cfbcea`；连续两次运行同值）。
- 复现：`python -I evidence/parsers/e0304_submit_ev_extract.py testdata/WarcraftIIIFrozenThrone/Game.dll --install testdata/WarcraftIIIFrozenThrone --raw evidence/raw --summary <输出文件>`（不带 `--install` 跳过语料段）。
- 文档：`docs/evidence/e0304.md` 增补六（事实㉜–㊵、规范条款、契约 v5、勘正候选、未决 v7、分支与 M6 入口）；`docs/evidence/e0303.md` 增补节（裁定 7 条、勘正候选表、连带他档、产品过时注记、验收向量）；`docs/evidence/e0233.md` 增补节（未决②闭、未决 4 闭、勘正候选表、产品过时注记、未决现行）。三档原文均不删。
- `docs/EVIDENCE.md` 三行增补列 token；`docs/TRACKS.md` TR-RENDER 待取证①与前沿①、TR-GLUE 待取证③各一句；菜单台账第 72 节；本任务记录。
- 外部工作区（不入仓）：`.local/menu-submit-ev-20261130/`。

## 结论（只报事实与相容性，不归因、不解释读数）

- **Q2（相抵裁定）**：CSpriteFrame 槽 11 `FUN_6f0a3680` 的首参是**帧时间增量（秒）**——生产链 `FUN_6f05fc10`（GetTickCount，dt＝毫秒差×0.001）→消息 5→累加器 `0x6fbe3a3c`→`FUN_6f175550`→层回调 `FUN_6f09be30`→帧数据[0]→槽 9→槽 11（逐指令钉 35 条＋执行四例＋端到端）。`[帧+0x1a4]`／`[帧+0x1a8]`＝**帧步长钳制使能／上限**（Background 层 0.5 s；执行 40 例 0 不符）。钳后量只进内嵌子件链 `FUN_6f18f030(dt)`、模型附件回调时间累计（`entry+0x24`）与零步长门；**模型批零进入**（体内去向＋实参不随 dt 变，两通道）。读者一直在 R45 原始结果里（`0x6f0a3692`／`0x6f0a369d` 均解析到 `FUN_6f0a3680`，R45 解析器只核 6 个手挑站点且结论行无条件 PASS）⇒ E-0303 事实③「零真读者」「E-0070 的读者属他类同偏移域或经寄存器间接」不成立；E-0277⑦ 字节事实成立。**亮度结论不变**（Background 层不存在 alpha 0.5 链路、无 ×2 补偿面），理由改写。事实③末条残余与第 45 轮未决 5 销案：`FUN_6f186590` 请求形＝(精灵, &请求 id 数组, (个数, 旗))，帧路名表为空 ⇒ 恒零匹配、不写色基条目。
- **Q1（未决⑮ 闭）**：三层帧＝CGlueMgr 子链头三个节点（CLayer 构造尾调 SetParent→AddChild 是唯一插入原语；键 0 升序尾插；首建在 CGlueMgr 构造期且此前子链为空；执行三例）；CGlueMgr 槽 11／12 体内零冲刷，模型批只在 CSpriteFrame 槽 12 的冲刷体 `FUN_6f139800` 里绘制。帧×站×雾态表（执行）：Background 槽 11 施加 MenuZFog→槽 12 冲刷（背景模型批）→槽 13 还原；TopLeft／TopRight／屏帧全程 DefaultZFog。与运行期 40 样本**相容（带条件）**：角层模型批窗口占「格式 2 样本」的时间比须 <12.7%；可检验预期＝高频采样应出现「格式 2 ∧ 纯 DefaultZFog」且记录旗 ∈ {0x00,0x08,0x0c}。
- **Q3（未决⑯ 闭）**：两站不叠加——帧站（`FUN_6f190000`）在合成站之后完整重装投影（槽 19）与基 A（槽 20）：x,y 与合成站同域，z 方向相反（帧站 NDC z=−z/500、模型 z 越大越近；合成站 z/500）。角层 z∈[497.896,498.621] 在帧站深度 0.0014–0.0021，产品 `ortho_e0233(0,1,0,1,0,500)` 在 0.996–0.997 ⇒ 层内 z 遮挡序与引擎相反（消费侧勘正候选，只登记不改码）。GL 上传两处取负相消。设备旗 `[ctx+0x388]` 位 0x40：置位直传；清零且投影 [15]≠1 才另乘 0.2 缩放阵（正交两支相同）；运行期未直读。
- **Q4（未决⑪ 闭）**：建帧体 `FUN_6f2c2d10` 三段各以帧指针为空为门（执行对拍：指针非空 ⇒ 零分配／零建帧／零锚装／零序列请求／零首绘，只走尾段显隐循环）；三个帧指针的写站只有 CGlueMgr 构造零初始化与建帧体三处存站（胶合带内无清零写方）⇒ 序列请求与首绘每实例只发生一次。序列请求恒零匹配（帧路安装 `FUN_6f0a38c0` 给装载终化的是现建空名表，序列 id 数组全空）；首绘＝序列初始化。⇒ 不存在 alpha／可见度过渡。进主菜单首帧相位（静态推论，带前提）＝角层 Death 尾帧保持态、背景 Stand 非零相位；产品首帧 dump（各实例钟 t=0）对应「首次建帧后第 0 ms」。
- **Q5（角层光照半边闭）**：角层四档 SEQS[0]=Death [0,667) 非循环、无 LITE、层层 Unshaded、层 alpha 全 1、零 KMTA；旗值全集 {0x00,0x08,0x0c}（逐件有效态表在档）。GL 材质写站全集＝`glMaterialfv` 恰 2（A&D／EMISSION）、`glLightModelfv` 恰 1（AMBIENT），镜面通道与双面光照零写站 ⇒ 灯项恒零；角层绘制时设备雾态 DefaultZFog（线性 20000–50000）下 f=(50000−z)/30000≈1.65→钳 1.0，无雾混合、alpha 不变。
- **Q6**：OpenGL 1.2.1 条款——⑩（雾因子求值粒度）是 §3.10 明示的实现自由，销案；③（灯色超 1）按 §2.13.2／表 2.7／式 (2.1)／§3.9 是「规范已定、本机驱动未验」，**不登记为实现自由**（与任务书「③⑩均登记为实现自由」的口径不同，按条文如实登记）。运行期读点配方 R1／R2／R3 只登记不执行。

## 交付分支

- **可落码（证据闭合）**：契约 v5 第 2 条（帧树与雾作用域）与第 4 条（角层着色与雾、逐层有效态）的验收向量落地。
- **交 M6 写码窗定夺的消费侧勘正候选（只登记，本窗不改码）**：第 3 条角层正交 z 域（候选形 `ortho_e0233(0,1,0,1,500,−500)`，z 行与引擎帧站逐值相同、x,y 合成映射一致〔锚偏移为 0 时〕；层内遮挡序像素后果未预设）；第 5 条首帧相位两路对拍口径（「常规进主菜单」与「首次建帧后 0 ms」）；产品过时注记——`glue/spritelayers.rs`（`FN_ALPHA_SETTER`／`BACKGROUND_ALPHA`／`BACKGROUND_GATE_ARGS_ON`／`CORNER_STATE_ARGS`／`state_args`／`background_face`／`SpriteLayerFrame::alpha` 注记）、`menuflow/window.rs`（角层正交路注、`ortho_e0233(…,0,500)` 调用、`CORNER-ORTHO` 追踪行）、`render/model3d.rs`（`LAYER_DEFAULT_HOST_RECT_E0295`／`ortho_e0233`／`set_view_proj` 注记）。
- **仍阻塞**：逐屏动态显隐（`FUN_6f2e2790` 进入时序）与 `-loadfile` 启动的隐藏（含隐藏期间三层序列钟是否推进）；首帧相位的运行期验证；角层层内 z 序的像素后果；灯色超 1 的本机驱动行为；对拍相位与同宽高比机械对拍（E-0304 ⑭）。
- **M6 入口**：读 `e0304.md` 增补六（事实㉟㊳㊴㊵ 与契约 v5 第 2–5 条）＋`e0233.md` 增补节＋`e0303.md` 增补节；验收向量取摘要 C2／C3／D2／E3／F3 节；开写前先落验收向量。

## 未决项

- E-0304 未决 v7：闭 ⑮⑯⑪＋角层光照半边；销案 ⑩；沿留 ③（规范已定、驱动未验）⑭；新增 ⑰ 角层层内 z 遮挡序勘正的像素后果、⑱ 进主菜单首帧相位的运行期验证、⑲ 设备旗 `[ctx+0x388]` 的运行期值与 `FUN_6f0e57e0` 虚调用面、⑳ `[精灵+0x28]` 旗标与模型附件回调时间消费方。运行期读点配方 R1／R2／R3 登记在 `e0304.md`，执行须用户另行批准并归他机。
- E-0233：未决②与第 70 轮未决 4 闭；①③④沿留。E-0303：第 45 轮未决 5 销案、第 70 轮未决项 6 闭（转注 `e0304.md` ⑱）。
- 桥冷待桥项（本窗未用）：Ghidra 伪码与 xrefs 对本窗零桥结论的第二通道复核——非阻塞。
- 边界：合成编排体 `FUN_6f175550` 只钉静态序未执行；R45 手挑六站所在函数 this 类型未逐；`-loadfile` 隐藏期间序列钟推进与否未取证；全部为静态面与真实字节执行读数，运行期值未读。

## 实现范围

零行为代码。实际改动面＝新探针与摘要、三份证据详情档增补节（HEAD 字节＋认领块＋增补节，原文不删）、EVIDENCE 三行增补列 token、TRACKS 三句、菜单台账第 72 节、本任务记录。未触碰 `crates/`、未重打预览包、未调参数。

## 验证结果

- 聚焦口径（零行为代码，全量门未跑）：`cargo test --workspace --test evidence_index_format` ⇒ **5 passed／0 failed，exit=0**（日志 `.local/menu-submit-ev-20261130/run/indexfmt.txt`）。
- 探针连续两次运行摘要同 sha256（`cdaa9409…fbcea`），132 条断言 0 FAIL。
- 提交后 blob 复核、推送与工作树复核：见收班节。

## 坑实录

1. 手抄地址／操作数（al 与 dl、指令序、地址位）不可靠——探针 pins 一律按函数入口线性反汇编机械核对（初版 504 一致、5 处勘正）；pins 表期望文本须带尾空格（capstone 的 `fldz `）。
2. 桩的栈实参数错会破坏调用方寄存器（edi／ebx 被垃圾覆盖后读未映射地址）——槽 12／13 无栈实参、槽 11 三实参（ret 0xc）、槽 46 两实参、槽 47 三实参，逐一按真实体 `ret n` 核。
3. 分词替身在串尾不清缓冲 ⇒ 真实 `FUN_6f1a16d0` 死循环（`FUN_6f18e410` 靠「空串查无」收循环）。
4. 把 `FUN_6f2e2790` 第二调用站当成「重建入口」写进草稿——落笔前回读在库伪码发现建帧体三段以指针为空为门（E-0233 事实②早已记「按需三段…幂等建」），补执行对拍（E3）与指针写站两通道扫描后改述；教训＝写结论前把在库同体的既有读法对一遍。
5. `entry_by_cc`（int3 回扫入口）对函数内 int3 对齐填充会误锚（`0x6f0971c2` 被回扫到 `0x6f0971b1`）——站点归属以「自真实入口线性解码」为准，负结论的站点集合只记站点地址。
6. 中文／含反斜杠内容一律 Write／Edit 工具落文件；`cut -c` 会切坏多字节字符使整段输出被按 GBK 误解码——按字符截断用 python。
7. heredoc 内 python 一次留下残块（`if False else` 式废表达式）——先切块留占位、再以 Write 落干净块拼接，拼接后 `ast.parse` 与全量断言复核。
8. 证据正文引用的地址里有 8 处只在会话反汇编里核过、未进探针——提交前用脚本把草稿全部 `0x6f……` 地址对探针源码／摘要核一遍，补 pins 后重跑（断言 125→132，哈希与计数随之改动）；草稿／台账／任务记录里的哈希用带计数断言的同步脚本替换，不手改。

## 收班节

- **提交**：`ff086602`（父 `f69f5c65`；9 文件——`docs/evidence/e0304.md`／`e0303.md`／`e0233.md`、`docs/EVIDENCE.md`、`docs/TRACKS.md`、`.zcode/plans/menu-parity-ledger.md`、`evidence/parsers/e0304_submit_ev_extract.py`、`evidence/summaries/e0304-submit-ev.txt`、本记录）；**推送** `f69f5c65..ff086602`，`origin/main` 同值（`git ls-remote` 复核）。
- **提交复核**：`git show --stat` 恰 9 件、2632 insertions／6 deletions；逐文件 HEAD blob 与预构造 blob 逐字节相同；三份证据档与台账为纯追加（HEAD 字节前缀不变）；`e0303.md` 保持纯 CRLF（CR＝LF＝962），其余为 LF blob；EVIDENCE 3 行、TRACKS 3 句均自 HEAD blob 构造，未卷入他窗在途件（`docs/evidence/e0300.md`、`evidence/parsers/e0300-w44g-*.py` 仍留 W8 工作树）。
- **验证**：`cargo test --workspace --test evidence_index_format` ⇒ 5 passed／0 failed，exit=0（`.local/menu-submit-ev-20261130/run/indexfmt.txt`）；探针双跑同 sha256（`run/runfinal-a.txt`、`run/summary-final-b.txt` 留存）。全量门未跑（零行为代码）。
- **盘面对齐**：提交后把三份证据档与台账按 blob 写回工作树（LF blob 写 CRLF 检出形；`e0303.md` 原样），`git ls-files --eol` 复核无混合行尾；`git status --porcelain` 仅余他窗在途件。
- **产物留存**：`.local/menu-submit-ev-20261130/` 只留 `glspec/glspec121.pdf`（规范副本，sha256 `5e71467c…a37d`）与 `run/{indexfmt,commit1,runfinal-a,summary-final-b}.txt`；探针分块草稿、调试脚本、blob 构造器等可再生成中间件已删（97 件）。
- **项目记忆**：新增 `war3rs-menu-m5-submit-ev-20261130.md`（证据落点／消费侧勘正候选／沿留未决）；`INDEX-menu.md` 像素面小节置顶指针行（25→26 条）；`war3rs-zero-bridge-probe-lessons.md` 第 11 条补裁定、新增第 13–15 条；`war3rs-unicorn-exec-channel.md` 新增第 ⑪ 组；`war3rs-menu-devstate-ev-20261130.md` 沿留未决里的 ⑮⑯ 与视图取恒等前提改记为已闭；`MEMORY.md` 菜单线计数 50→51、unicorn 钩子更新。
- **口径差异备案（供编排方裁量）**：
  1. ③（灯色超 1）按 OpenGL 1.2.1 条文登记为「规范已定、本机驱动未验」，**未**按任务书登记为实现自由；只有 ⑩（雾因子求值粒度）是规范明示的实现自由。
  2. `docs/TRACKS.md` 的 TR-GLUE 待取证③在 HEAD 原无「z 域一句」；按任务书字面在该项内补了一句（未另起条目）。
  3. 写证据档时复核出一处改述：建帧体三段以帧指针为空为门，`FUN_6f2e2790` 第二调用站只改显隐、不重建——原草稿的「重建后过渡」一路不存在；首帧相位的对拍口径由「常规进菜单 vs 重建后」改为「常规进主菜单 vs 首次建帧后 0 ms」。探针为此补 E1／E3 断言并重跑。
- **未解决（原样移交）**：E-0304 未决 v7 沿留 ③⑭ 与新增 ⑰–⑳；逐屏动态显隐与 `-loadfile` 隐藏；R1–R3 运行期读点未执行（须用户另行批准并归他机）。
- **下一窗入口**：M6 写码窗（契约 v5 第 2、4 条验收向量落地；第 3、5 条勘正候选与产品过时注记定夺）。
