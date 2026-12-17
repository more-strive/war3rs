# AUDIO-TAIL77-EV 任务记录（audio 台账轮 77·2026-12-17·续棒窗）

## 目标
消费轮 76 沿留①③＝①三微体（1d40 stride-0xc 寻址／2110 锚框重置／2130 读值）用途与宿主归属销案＋③静态 float 0x6fbe4018 读面闭。纯取证零码·零桥 capstone＋PE 直读。

## 对账
- 调度基点 fc267184 现读→开工 fetch HEAD=5b3a340b（CAM-KEYSCROLL-W R455）→落位前重 fetch HEAD=07225e02（班中 ca263ae1＋968d3595 MENU-MEASURE R446＋1dde526f MENU-R447＋07225e02 订正笔先落·menu 域零交集）＝audio 台账 blob 未变·末节仍轮 76＝取号轮 77 维持零撞号。
- 任务面零被消费；盘面 audio 台账/tr-audio 两 M＝轮 76 BLOBFILE 不回写伪影（权威面走 HEAD blob）；他窗在途件零触碰。

## 证据 ID 与资源/REA 依赖
- 消费既档：E-0281 轮 75 事实㊿（三微体 extents/三通道零）＋轮 70 事实㉗㉘㉜（框类/容器类四体·FUN_6f19ff20 槽下标 getter·FUN_6f1a0070/6f1a2010 按加数重置体）＋㉙④（float 写站）＝零重证；零新 REA job／零新 raw／零新 E-ID（e0281 增补节内新事实编号 55–56）。
- 桥未用＝全程零桥 capstone＋PE 直读·零 War3.exe 启动/attach·零运行期探针·零视觉判读·零 unicorn/执行台。

## 定谳（e0281.md 增补节·事实 55–56）
**事实 55 三微体销案＝容器/框类成员函数的编译复写孤儿**：
1. 1d40＝容器类槽寻址器（[容器+8]+idx*12＝第 idx 槽框基·19B 8 条·ecx=T2+0x14 容器类）＝**家族四件对称补齐 {T=6f19ff20·T2=6f1a1d40·CB=6f1a43a0·CL=6f1a43c0}** 逐位同款（43a0 [43a0,43b3)／43c0 [43c0,43d3)＝naked 区后邻家族对称余件＝轮 72 ㊳ 变体族清单补件）；核模式六变体族全 .text 235 站（序言形独立微体 188·0x6f1a 带内恰三本体）＝模板家族常规编译产物；
2. 2110＝框类间接加数拷贝重置器（[arg]→[this+0]＋空态自指/哨兵重装·无门）＝**FUN_6f1a2010 直值形（cmp 门+37c0 净化·轮 70 在档）的无条件间接变体对**·宿主＝T2+4 头框类；尾核模式全 .text 约 470 站广布；
3. 2130＝[this+4] 裸读值器（裸 ret·头框指针域读取）＝与 2110 同簇同宿主；
4. 共性＝三微体三通道零复钉过＝调用全内联后函数版成孤＝编译复写孤儿（模板实例化产物·非业务专用件·运行期间接面保守归他机＝轮 68 转发桩同口径）＝用途问句闭＝容器槽访问/框重置/框读值三个常规成员语义。
**事实 56 float 0x6fbe4018 读面闭**：写站＝0x6f0055e0 CRT 桩 4 条 {movss xmm0,[0x6f950d8c]=1.0f·divss xmm0,[0x6fb68a50]=2πf·movss [0x6fbe4018],xmm0 disp32 直写@0x6f0055f0·ret}＝值 1.0f/(2π)（轮 70 读法维持·常量源两址补钉）；全 .text 字面量恰 1 站＝写站 disp32 位（0x6f0055f4）·非 .text 节字面量恰 0＝读通道全零＝静态读面不可达（BSS 尾区·运行期读面归他机/按需）。

轮 75 读法两笔勘正候选成立（登记不翻原文）：1d40 参寄存器 edx→实为 eax 内部 lea 形；2110「{0,自指,~自指}」→实为「[arg] 间接加数拷贝＋自指/哨兵重装」。

## 实现范围
evidence/parsers/probe_audio_tail77_ev.py＋evidence/summaries/audio-tail77-ev.txt 两新件＋docs/evidence/e0281.md 增补节（BLOBFILE 自 HEAD blob 07225e02 纯 LF 尾追加·显式 --base）＋台账轮 77 节（同口径）＋docs/tracks/tr-audio.md 前沿行 1:1 锚替换（11 行守恒）＋本任务记录新件；EVIDENCE.md/TRACKS.md 索引 token 零触碰；evidence_index_format 未跑＝索引表零触碰；crates/ 零触碰；工作件留 .local/audio-tail76-ev/（recon4–6/build_blobs77/增量文本）不入仓。

## 验证结果（定向；全量未跑〔多窗口令〕；纯取证零 crates 无 cargo 门）
探针 37/37〔首跑 5 红全自身钉值缺陷＝43a0/43c0 extents 19B 心算 12B 错／s3 口径统一 probe 六变体族 235／s5 capstone 渲染尾空格／float 字面量位 0x6f0055f4 心算错〕＝机器读数为准逐笔修正＝--write 双跑同哈希 sha256 `d2859496f23ef593f8ef656bea2fa080b1543a7fb678b03de825aee3733cc839`＋--check 复跑 38/38（含 summary_hash）；摘要 10 行纯 LF；S0 sha 门＝基准哈希核符。

## 未决项（沿留移交·轮 78 起）
①释放体 4950/4980 caller 宿主体级＝模型域按需；②uc sim1 干净复跑＝内存富余窗；③轮 69/70 沿留接转（FUN_6f13c6f5＝模型域／FUN_6f133580＝枚举域／轮 61 勘误候选三件＝e0336·e0250 归属窗）；④孤体子图运行期判别＝运行期他机。

## 适用范围
Game.dll e04d1716…0c3a 静态字节；census 数字系本探针 pattern 集口径；编译复写孤儿的运行期间接可达性不在静态裁定。
