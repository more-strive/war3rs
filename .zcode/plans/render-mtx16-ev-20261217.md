# RENDER-MTX16-EV 任务记录（worldrender 台账第 142 轮·2026-12-17）

## 目标
E-0302 域件沿留取证窗：消费第 141 轮（RENDER-MTX15-EV）沿留③＝前置体尾跳终点 0x6f785b30 体级＋第 140 轮（RENDER-MTX14b-EV/R140）沿留②③按需件＝0x6f777d40（CAnim 旗 4 检体）/0x6f04f1a0（释放支）/0x6f776890 系标签访问桩体级/0x6f779990（SEQ 步内 ds+0x8 带二次调用体·双分配语义面）。纯取证零码·零 REA job（桥冷走零桥 capstone＋PE 直读通道）。不取：R141 沿留①⑥（运行期他机）②（全局 A/B 双管理器＋0x6f776b10/0x6f774e20/0x6f7765a0/0x6f120694 四体＝模型装载域）④（[record+0x50] 写方＝e0326/e0303 域窗）。

## 对账与号位
- 开工 fetch 后 HEAD=76772419（MENU-R444-EV 先落·menu 面零交集·调度基点 1be26bf2 之后）；台账真身末节现读第 141 轮＝取号第 142 轮。
- 班中调度侧「下午单窗令」停轮；续跑令补位复跑 fetch＝origin/main 4864c0ed（AUDIO-TAIL75-EV 轮 75 先落·audio 面零交集）＋本机领先 e55f6a04 等（用户手开窗笔）；落位前一刻重 fetch＝HEAD=origin/main=29add423（DOTA-TAVERN-W 第五刀·crates/DOTA_STATUS/e0264 面·与三共享档零交集）＝blob 构造基点钉死并显式传 --base。
- ListSessions 避让核：并行窗 AUDIO-TAIL75-EV（audio·轮 75）/BATTLE-SETTLEVAL-EV（battle）各自域零交集；render 域无他窗；盘面 M 面全部他窗在途零触碰。

## 证据 ID 与资源/REA 依赖
- 既有引用（查库命中即引·零重证）：克隆工厂 FUN_6f785b30 体级全表＝e0302.md L835（第 126 轮登记）；通用引用计数释放成员 0x6f04f1a0＝e0017.md 事实B；SEQ 步调用形＝e0303.md L286／权重段＝e0306.md L197；克隆支门 [ebx+0x54]&0x80＝e0302 L460；Storm #401 包装 0x6f120628＝e0053 事实⑧＋AUDIO-TAIL75 IAT 读法；前置哨兵/调度体/旗检拓扑＝e0302 事实 86–88（R140/R141）。
- 本刀新取证（零桥 capstone·探针 evidence/parsers/probe_render_mtx16_ev.py）：0x6f777d40／0x6f781300（CAnimData ctor·RTTI 正名）／0x6f779990＋两回调（0x6f7773a0/0x6f777690）／三 caller 宿主（FUN_6f7852b0 SEQ 步 own-body·FUN_6f778420·FUN_6f779bc0）／四标签桩（0x6f776890/8a0/8b0/8c0）＋标签串五件／前置哨兵体 FUN_6f775c50 真身勘正／旗域写读普查。
- 零新 E-ID 零新 raw（增补节登记于 e0302.md 事实 89）。

## 定谳要点（详见 e0302.md 事实 89）
1. **沿留③ 0x6f785b30＝查库命中即闭**：克隆工厂既档（extent/11 call 站零漂移复钉）；前置哨兵体 FUN_6f775c50 真身＝11 条 38B 尾 jmp 体（**R141「23 条 54B」双笔误勘正候选成立**·extent 端点与双尾跳站址正确）＝jle 0x6f04f200（≤1→TRef 引用获取）/jmp 0x6f785b30（>1→克隆工厂）＝计数>1→克隆 CAnim 语义。
2. **旗检体 0x6f777d40**＝3 条 11B byte [[ecx+0x44]+0xb8] getter；旗域写站恰 1（CAnimData ctor 清零站 0x6f78146d）/读站恰 1（本 getter）＝静态字节级旗 4 恒清候选（运行期真值归他机）。
3. **CAnimData ctor 0x6f781300 正名**＝49 条无序言直起·vt 0x6fa5d008·RTTI .?AVCAnimData@@（COL 0x6facc860→TD 0x6fbb4bc0）·caller 恰 2 {0x6f7855ed,0x6f78594d}；姊妹 getter 两体（0x6f777d50 三通道零引用／0x6f777d60 谓词体 caller 恰 3 装载域）。
4. **四标签访问桩**＝2 条 6B 各（CAnimObjBlendStatus tag／TSExplicitList<ANIMHASH> tag／-2×2）·rel32+imm32 全段零引用＝死码候选带扩谱。
5. **0x6f779990＝CVariations 带重建体**＝87 条 229B ret 4 SEH（旧带释放＋Storm #401 分配 0xc*n+4 标签 .?AUCVariations@@＋n 个默认构造）·caller 恰 3＝「双分配语义面」byte 级消解（SEQ 步两带成对＋体自身放/配对偶）。
6. **SEQ 步 FUN_6f7852b0 own-body 全形随刀**＝163 条 464B ret 8＝四带装配（ds+0x18/0x1c·ds+8/0xc·ds+0x20/0x24·模型文档+0x5c/0x60）＋钟值写＋克隆支门。

## 未决项（沿留移交·第 143 轮起）
①CAnimData ctor caller 两站宿主（0x6f7855ed/0x6f78594d 所在体）与拷贝臂 [ds+0xb8] 拷贝覆盖＝模型装载域按需；②[ds+0xb8] 旗域运行期真值谱＝运行期他机窗；③FUN_6f778420 重建臂 caller 与四 callee（0x6f778d30/0x6f779dd0/0x6f778e10/0x6f777570）体级＝按需；④四标签桩运行期可达性＝运行期他机窗；⑤R141 沿留①②④⑥原样。

## 实现范围
纯取证零码：evidence/parsers/probe_render_mtx16_ev.py（新）＋evidence/summaries/render-mtx16-ev.txt（新）＋docs/evidence/e0302.md（增补事实 89·BLOBFILE 尾追加）＋.zcode/plans/worldrender-parity-ledger.md（R142 节·BLOBFILE 尾追加）＋docs/tracks/tr-render.md（前沿行 R142 置顶·R141 降前序·1:1 锚替换·行数+1）＋本任务记录（新）。crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；工作件 .local/render-mtx16-ev/（recon1–4/inc_*/build_blobs）不入仓。

## 验证结果（实际输出）
- 探针 `probe_render_mtx16_ev.py`：首跑 120/125→二跑 124/125→三跑 137/137（S9 精确钉后）＝`--write` 双跑＋`--check` 复跑同哈希 sha256 `3b75f3e3dbbe9e29fddf75f41fce1322406a0d5cf9da8f4979dcb7446ab51a70`（摘要 1,847B 纯 LF）。
- 自检红三轮 8 笔全自身检查式缺陷（裸 ret op_str 尾空格×2〔记忆在档坑〕／ctor 条数手数 48→机器 49／prechk 尾 jmp 体停止规则缺失＋R141 条数勘正／ctor caller 站址 hex 心算错→机器读数 0x6f7855ed/0x6f78594d／S1 truthy 检查改精确钉／摘要 SUM 两行未随钉值同步）逐笔修正＝钉值零改动＝机器读数为准。
- 基准哈希核符（Game.dll e04d1716…0c3a·探针 S0 断言）；War3.exe 487622df…5e0f2 同验。
- 在档静态探针复核：probe_render_mtx15_ev.py --check 108/108 全绿零漂移。
- blob 构造：e0302 +12 行（1140→1152）／台账 +9 行（2179→2188）／tr-render +1 行（27→28）·三档 CR=0·UTF-8 合法·基点 29add423。
- **全量未跑（多窗口令）**；纯取证零 crates·cargo 门不适用。
