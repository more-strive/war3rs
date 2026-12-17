# RENDER-SKIRT-EV 任务记录（render worldrender 台账 w44 第155轮＝R155）

- **窗口**：ZCode 派工体系窗（GLM-5.3-Flash）；render 线取证窗；任务书基点 HEAD=270f3da8。
- **日期**：2026-12-17。

## 目标

任务书任务面＝E-0300（docs/evidence/e0300.md）域「裙边体＋阴影贴图子系统＋块级 quad 源」取证班（前沿行前三项）。开工对账裁定实际工作面（见下）。

## 对账结论（开工第一步）

1. **任务面三项已闭合**：调度快照引用的前沿行文本停留在 w44⑥ 时代（2026-11-30）。现读证据档：①裙边体 `FUN_6f736d50`＝增补九 A1 门 `[0x6fb6a5f0]` 恒 0 早退闭合＋w44⑧ F1 落码空操作；②阴影贴图子系统＝增补九 B 节数据面闭合＋w44⑧ F2 落码＋增补十（设备态/脏重传/0xa0 注册方）＋增补十一（shadow 上电初值）续闭；③块级 quad 源 `FUN_6f740ac0`+`FUN_6f718400`＝增补九 B9 整式闭合＋w44⑧ 落码。→「未消费」判定＝调度快照陈旧（briefing-stale 先例形态），引用即闭，零重证。
2. **余项扫描**：增补九 I 未决清单逐项核对——I2 设备态/I5 0xa0 注册方/I7 脏重传＝增补十闭合；I6「脏窗字节数组 ctx+0x280 生产与重建（FUN_6f715ae0 等，FUN_6f73fb90 链）未逐」＝**全库零在档（FUN_6f715ae0 仅 I6 提及）＝空洞成立＝本刀取证面**；I3/I4/I8/I9/I11＝静态负结论带界/运行期他机面（不动）。
3. 取号：台账末节现读 R154（姊妹窗 RENDER-MTX17-EV 已收班 3d6939b1）＝本刀 **R155** 零撞号。

## 证据 ID 与资源依赖

- **引用（不重证）**：E-0300 增补九（A1/B/B2/B5/B9/G 销案表/I/J/K）、消费注记八（w44⑧）、增补十/十一、增补十六 A（714d10 帧内序）、e0340.md（FUN_6f71e670 平均混合核）、e0259.md（FUN_6f7400b0）、增补三 J6/K4 勘正。
- **新登记**：E-0300 增补二十三（本刀产物）。
- **零 REA 依赖**：桥冷自核；全程零桥 capstone（`probe_e0324_doodad_audio_static.load_pe`）＋unicorn 真字节执行（`uc_emu32.py`）。
- **基准哈希**：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`＝核符（探针 S0 门）。

## 实现范围（纯取证零码）

1. **FUN_6f715ae0** `[0x6f715ae0,0x6f715bcf)` 239B 裸 ret＝脏窗数组 16×16 块边界 1-texel box 羽化体（域 w/h、列主序列宽 h、两循环边界对、floor 平均）；模型独立实现×unicorn 真身七场景逐字节全符。
2. **FUN_6f73fb90** `[0x6f73fb90,0x6f73fc24)` 148B ret 4＝帧驱动每帧体（秒级节流门＋dt 累加＋对象表旗选＋末站）。
3. **FUN_6f73fe30 宿主尾段**＝帧首双矩形清零→块矩形累积（FUN_6f725030）→尾门 w,h>0→双容器 reserve→尾四连（6f740500→6f71e670→**715ae0 羽化**→742500 块集分派）＝I6 闭合。
4. **caller 普查双通道**：两体 E8 各恰 1 站＋E9 零＋imm32 零；链位闭环 `714d10→73fb90→73fe30→715ae0→742500`。
5. 零 crates/ 触碰；零 War3.exe 启动/attach；零视觉判读。

## 文件面

- 新件：`evidence/parsers/probe_render_skirt_ev.py`、`evidence/summaries/render-skirt-ev.txt`、本任务记录。
- 共享档增量（BLOBFILE 自落位前一刻 HEAD blob）：`docs/evidence/e0300.md`（**blob 纯 CRLF 异类·i/crlf 实测**·认领块＋增补二十三·+46 行）、`.zcode/plans/worldrender-parity-ledger.md`（blob 纯 LF·R155 节·+8 行）、`docs/tracks/tr-render.md`（blob 纯 LF·前沿行 R155 置顶·R154 降前序·41 行）。
- 工作件（不入仓）：`.local/render-skirt-ev/`（recon_skirt.py 侦察对拍＋build_blobs.py 收班构造）。

## 未决项／沿留移交（第156轮起）

①FUN_6f740a80 own-body（全库零在档）＝按需；②FUN_6f740500/FUN_6f7400f0/FUN_6f73fc30 own-body（站级在档零转录）＝按需；③`[esi+0x268]`/`[esi+0x278]` 双容器布局全图＝按需；④FUN_6f73fe30 own-body 全形（197+ 条，本刀只钉尾段）＝按需；⑤增补九 I 清单其余项原样（I3 表0起点色带界/I4/I8/I9/I11＝运行期他机配方）；⑥增补九 I1 待桥 43 体 Ghidra 复采＝桥热后另窗（本刀桥冷）；⑦勘正候选零（w44⑧ 候选 1/2 维持「归归属窗裁定」原状）。

## 验证结果（实际输出）

- 基准哈希核验：Game.dll sha256＝e04d1716…0c3a MATCH。
- 探针首跑红三轮全自身面：①汇总行未打印（emit 后漏 print）；②E1.extent 窗 0x242 误写（应 0xF2）连带 tail 偏移；③窗 0xEE 恰截断 ret 单字节指令（改 0xEF）＋`open('wb', newline=)` 参数错（二进制模式无 newline）。修正后机器读数为准，钉值零改动。
- `python -I evidence/parsers/probe_render_skirt_ev.py`：**TOTAL 30 PASS 30 FAIL 0**。
- `--write` 双跑＋`--check` 复跑同哈希 sha256 `4c9221477ddb0a1c225893ef5458ab108c4125e4040fb093e1a11e811e90d21b`（摘要 3697B 纯 LF）。
- uc 执行台内存护栏：跑前 `Win32_OperatingSystem.FreeVirtualMemory`=48,503,464KB（≈48.5GB）>10GB 核符；羽化体 239B 零 call·指令界已知·非复杂链＝单实例小向量（护栏令「复杂链分段」不适用）。
- 纯取证零码＝cargo 门不适用。**全量未跑（多窗口令）**。
- 三 blob 构造验证：e0300 CRLF 3461（+46）、ledger LF 2293（+8）、tr-render LF 41（+1）均 UTF-8 合法＋尾部换行完整＋锚替换正确。
- 提交与推送：window_stage 首试 CAS-FAIL（班中 HEAD 前移 270f3da8→26d838d3＝menu 窗 R463，三共享档 git diff 空输出实证零交集）→新 HEAD 重构造（字节同）＋--base 26d838d3 重试成功＝**b35451a9**（6 文件 +452/−1）；SKIP-WORKTREE-SYNC 两档（台账/tr-render）盘面回写 `git checkout HEAD --` 完成；push `26d838d3..b35451a9 main→main` 成功；收班 git status 复核＝本窗零残留（余 10 件 M 全为他窗在途）。

## 自任接续评估（收班裁定）

可写刀行无未消费写码件（E-0303/E-0304/E-0305 等均已落）；同域沿留①–④均「按需」登记件（无消费方在等）、⑤⑥＝运行期他机/桥热（本刀不可取）、⑦勘正候选零；叠加深夜时段（本地 22:38＝会话卸载模式时段）与下午起单窗额度令——**裁定收班简报，不接续**。下一棒按沿留清单或调度侧新面路由。

## 续刀（RENDER-SKIRT2-EV＝台账 R158，2026-12-17 深夜·调度续跑令第二次）

- **令面**：续跑令第二次点名 R155 沿留①（FUN_6f740a80 own-body 全库零在档按需件）并授权「若仍有可做面从中断处继续」。现读对账：fetch 后 HEAD=e7aa59a1、台账末节 R157（RENDER-GEOS2-EV）、R157 沿留⑥「R155 沿留①–⑦原样」＝移交链指向本刀；FUN_6f740a80 全库零在档（他档 grep 零命中）＝空洞维持。深夜拆小批配方：只取①一件，闭合即收班。
- **定谳（e0300.md 增补二十四）**：FUN_6f740a80 `[0x6f740a80,0x6f740ab7)` 55B 裸 ret·ecx=ctx＝**0xa0 步叠层槽条目旗选遍历体**——edi=[+0x2c8] 计数/esi=[+0x2cc] 数组基址，逐条目查 [条目+4] 字节旗位 0（0x01）与位 2（0x04）同置才 thiscall FUN_6f741330（e0300 增补（SPLAT-EV）E 节逐顶点色在档·SPLAT-W2 已落码＝引用不重证）；caller 三通道＝E8 恰 1＝0x6f73fc12∈FUN_6f73fb90（R155 D2 末站钉值对合）＋E9 零＋imm32 零；链位＝6f73fb90 帧序末段「叠层槽旗选逐顶点色刷新臂」→73fe30 脏窗重建宿主；ctx+0x2c8/0x2cc＝域图补钉。
- **验证**：探针 `probe_render_skirt2_ev.py` **9/9 PASS** 首跑零红；--write 双跑＋--check 同哈希 `4eda6d7b…eb31`（摘要 1595B 纯 LF）。纯取证零码＝cargo 门不适用；全量未跑（多窗口令）。
- **账目**：e0300.md 增补二十四（CRLF blob +13 行）＋台账 R158 节（LF +7 行）＋tr-render.md 前沿行 R158 置顶·R157 降前序（LF 44 行）＋探针/摘要两新件＋本记录追节；EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；工作件留 `.local/render-skirt-ev/`（build_blobs2）不入仓。
- **沿留移交（第 159 轮起）**：①闭合；②6f740500/6f7400f0/6f73fc30 own-body（站级在档零转录）＝按需；③双容器布局全图＝按需；④73fe30 own-body 全形＝按需；⑤增补九 I 其余项原样。本续刀落库即收班不自任接续。

## 续刀二（RENDER-SKIRT3-EV＝台账 R159，2026-12-17 深夜·调度续棒注记③主刀）

- **令面**：续棒注记点名 R158 沿留③「双容器布局全图」为主刀、②顺带核转、④大件仅③闭合后余力再拆。现读对账：fetch 后 HEAD=0326ad0e（本刀 R158 在顶零前移）＝台账末节 R158＝取号 **R159** 零撞号；双容器面查库＝仅本域 reserve 形登记＝空洞维持。
- **定谳（e0300.md 增补二十五）**：①容器结构＝**A{+0x268 容量,+0x26c 需求,+0x270 数据指针,+0x274 粒度}／B{+0x278,+0x27c,+0x280,+0x284}**（e0213 定谳③ join＝FUN_6f0355e0 {+0,+4,+8} 扩容原语内部写回返回值不消费＋FUN_6f031430 粒度缺省器）②**布局连接闭合＝[esi+0x280]＝容器 B+8＝B2/羽化体脏窗数组基址**（0x6f715b11 字节复验）③ctor 零初始化站串补钉＝FUN_6f70be00（CTerrain ctor·e0134 ⑤ 既档）+0x260..+0x28c 十二站串（e0134 ⑤ 零值带未列段）④消费方站表＝A 指针四宿主{ctor/**dtor FUN_6f70fc70〔e0134 ④ 地形大析构体既档＝释放臂正名〕**/混合核 6f71e670/**6f740500＝A 缓冲处理体候选·R155 沿留②核转升级**}／B 指针六宿主（+羽化×2/填充体 6f727210/6f73dca0 新读方站级）⑤需求累加站＝**FUN_6f730a70**（add [+0x26c]@0x6f730c5d＋add [+0x27c]@0x6f730c57）⑥边界发现＝**+0x288 第三同构容器**（e0134 ④ 成员组标注 ShadowTexture[]·6f72abd0 lea 站既档对合·本刀面到 +0x287）⑦普查盲区声明＝二级寻址 disp32 天然盲区（记忆坑族同形）＝增补二十三 D 指令级补齐。
- **方法**：全 .text 线性反汇编单次多 disp 普查（387 万指令·五 disp 一次扫描；首跑五次分扫超 120s 改单扫）＋宿主带过滤（terrain ctx 语义域 0x6f70..0x6f76；跨类噪声 lesson 61 同形只计数）＋55 8B EC 序言归容器。
- **验证**：探针 `probe_render_skirt3_ev.py` **11/11 PASS**；--write 双跑＋--check 同哈希 `b5e11c5e…b018`（摘要 3094B 纯 LF）；自检红一轮四笔全自身面（B 段钉窗 0x98 截断扩 0x9d／0x280 LE 字节手误／期望表漏 ctor 站）＝机器读数为准修正。全量未跑（多窗口令）。
- **账目**：e0300.md 增补二十五（CRLF +25 行）＋台账 R159 节＋tr-render.md 前沿行 R159 置顶·R158 降前序＋探针/摘要两新件＋本记录追节；索引 token 零触碰；crates/ 零触碰；工作件留 `.local/render-skirt-ev/`（recon_containers/build_blobs3）不入仓。
- **沿留移交（第 160 轮起）**：①③闭合②6f740500（升级 A 缓冲处理体候选）/6f7400f0/6f73fc30 own-body＝按需②′FUN_6f730a70/FUN_6f73dca0/FUN_6f70fc70 释放臂细面＝新站级按需③+0x288 第三容器布局全图＝按需④73fe30 own-body 全形＝按需⑤增补九 I 其余项原样。本续刀落库即收班不自任接续（④大件深夜未启动）。
