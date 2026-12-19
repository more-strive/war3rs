# RENDER-SDBHOST13-EV 任务记录（2026-12-19·render 线取证窗·worldrender 台账 R219）

## 目标
R218（d824d299a）沿留移交两件：
- ①（主面）宽带 [0x6f017800,0x6f017d00) 零在档登记桩 15 件 own-body＝0x6f017830／a30／bd0／be0／c30／c50／c60／c70／c80／ca0／cb0／cc0／cd0／ce0／cf0——cc 界分块钉真界、全镜像 E8／E9／dword／jcc 四通道引用普查、动态初始化函数指针表成员归属与 idx。
- ⑥（余力）两件 own-body＝0x6f2d7270（CModelCinematic slot27·交接待核 18B/7）／0x6f7f6880（交接待核 52B/15·multi 通道）。

## 证据 ID 与落点
- E-0300 增补八十五（docs/evidence/e0300.md·本档既有条目的增补节·不新增 E-ID·EVIDENCE.md 零触碰）。
- 探针 `evidence/parsers/probe_render_sdbhost19_ev.py`（sha256 d8a284444c2340e9546fc0ff712a2ee34d30607ae57184fcd13d8327ac55d3e5·86560B 纯 LF）。
- 摘要 `evidence/summaries/render-sdbhost19-ev.txt`（sha256 6984b206f19257c5d1b472dca640acb47a95459d8e63cec12e0dd8764f14b125·34783B 纯 LF）。
- worldrender 台账 R219 节；docs/tracks/tr-render.md 前沿置顶行。

## 资源／REA 依赖
- 目标 Game.dll＝testdata/WarcraftIIIFrozenThrone/Game.dll，sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致·探针 S0 断言）。
- 零 REA job（零桥 capstone＋PE 直读规程）；零 War3.exe 启动／attach／运行期探针；零视觉判读；零 unicorn／执行台；零 crates。
- 既有证据 join（引用即闭·不重证）：E-0340⑦／wsim-ev33 C5（'alev'／'glvl' writer 与槽）／E-0327・e0328・e0250g・blight-ev2（float 助手与 128.0f／64.0f）／e0300 早节（[0x6fbede6c] 写方）／e0254（DAT_6fbede80 十二站）／e0134（0x6fbede84・0x6fbede88 站级）／sdbhost7（0x6fbeda78 槽）／E-0279・E-0333（atexit 0x6f77121f）／e0053 事实⑧（free 桩 0x6f1205ce）／e0099・e0278 R543（0x6f771125・0x6f771234）／e0070-family-overrides（CMinimapImage slot27）／e0279（0x6f2ee650 站级）。

## 开工对账
- git fetch 后 origin/main==HEAD==29ec8f5c2（零前移）；台账末节现读 R218·R219 未占号（「第219轮」pickaxe 全库零命中）；e0300「增补八十五」零占；件名 sdbhost19 空闲。
- 前身窗 sess_aa030db8（RENDER-SDBHOST12-EV 续棒一·同会话落 R218 后续做本面）：ListSessions status unknown·updatedAt 停在 03:35:53Z（至本窗落笔 05:16Z 停滞约 100 分钟）·零落库＝判死；班中两次复核 updatedAt 未前移。
- 前身窗留盘件消化（.local/render-sdbhost12ev-r219/）：无探针／摘要草稿／blob 件；recon19.py 重跑与原件 recon_out19.json 字节全等（sha256 5cdfb9ad8f29…）＝收编续用（zb19.py／zb19x.py／recon19.py 拷入本窗目录 .local/render-sdbhost13-ev-r219/·侦察主面重写为 recon19g.py）；其余越任务面草稿（族谱 156×4／三指针槽 census／cc4 预探）不入仓。
- 他窗在途件零触碰：.zcode/plans/menu-armseq-ev-20261219.md、evidence/parsers/probe_e246ab_armseq_ev.py（MENU-ARMSEQ2-EV）。

## 查库先行（地址两形·阳性对照）
- 同轮阳性对照（docs/evidence＋evidence/summaries＋evidence/raw）：0x6fbede70 126 命中／0x6f771234 34 命中／0x6fbb3500 6 命中。
- 主面 15 址：仅 R217 摘要 init 表项读数行（830／a30）＋R218 增补八十四 §E 表项行／§H 沿留行＋sdbhost18 摘要表行＝own-body 零在档。
- 余力⑥两址：仅 e0300 R217 全谱行／R218 沿留行与 sdbhost17／18 全谱行＝own-body 零在档。
- 登记析构体：0x6f94c570 仅 sdbhost7 站级宿主归类行；0x6f94c7e0–c830 零在档。

## 实现范围（取证读数）
- 宽带真界：cc 界分块 36＝35 函数入口＋1 伪块 0x6f017824（指令内 cc 字面量形＝FUN_6f017800 `mov [0x6fbed3cc],eax` 的 disp32 最低字节）；动态 init 表 [0x6f94eb58,0x6f950a94) 1999 项·带内成员 32 项 idx 1836–1868（缺号 1861＝0x6f017d60）·不在表 3（b30／b50／b70）。
- 15 件 own-body SEQ 全元组＋四通道：E8 0／E9 0／jcc 0／dword 各恰 1（各自表槽）＝'dvar' writer×1（43B/15）＋atexit 登记桩×7（12B/4）＋int→float thunk×5（15B/3）＋SSE 体×2（25B/4）。
- 登记析构体 7 件 own-body＋push 站↔析构体 dw 恰 1 对合；浮点初始化器 12 件值表；四字符 writer 三联。
- 余力⑥：FUN_6f2d7270（CModelCinematic slot27·18B/7）／FUN_6f7f6880（双槽释放体·52B/15）＋E9 站宿主三跳归容（EH unwind funclet→FuncInfo→SEH handler 体→属主 FUN_6f7ea210）。

## 未决项（沿留移交·第 220 轮起·按需域窗）
- R218 沿留②③④⑤⑦ 承原样（死簇运行期判别归他机；池对象业务名、MinimapIconArtCache 元素写方、同形 156 体 call 目标族、静态指针槽写方普查按需）。
- 本刀新增：7 个 float 目标槽读方语义（terrain／blight 域窗）；'dvar' 槽 0x6fbed3d4 零读站＝fourcc 业务名（field 常量域窗）；FUN_6f2ee650／0x6f0a3540／FUN_6f7e8bc0／FUN_6f7ea210 own-body（按需）；CModelCinematic 虚表全槽 join（按需）。
- 勘正候选一笔（归 e0254 域窗裁定·本窗零代修）：e0254「0x6f017c75 int→float thunk 零引用死件」措辞精化＝该站属 FUN_6f017c70·在动态 init 表 idx 1858（E8／E9 直调零·表项引用 1）。
- 未挂可写刀：本刀全为装载期静态初始化常量面（初始化器值／fourcc 常量／析构登记），无可独立实现的行为面；消费接口＝E-0300 增补八十五 §E 值表与 §C 槽初值。

## 验证结果
- 探针自检：`python -I evidence/parsers/probe_render_sdbhost19_ev.py --write` 双跑均 `TOTAL 90  PASS 90  FAIL 0`·EXIT=0（两跑 stdout 逐字节全等）；`--check` 复跑 `CHECK: SAME 6984b206…b125`·EXIT=0；无参跑 EXIT=0。
- 侦察确定性：recon19g.py 双跑 recon_out19g.json 同哈希。
- 首跑自检红全模板／期望值侧（机器读数为准）：`sites` 函数名被循环变量遮蔽（TypeError）；R6.parent 误把「调用 N6880 的站」当「引用属主的站」（属主自身 E8 引用实为 0x6f7ead4b）。侦察期自断言红四笔：首块被指令内 cc 切短／伪块宿主取错／push 站与 dword 引用站差 1／SSE 操作数串解析。
- 纯取证零码刀无 cargo 面（未触及 crates/）；EVIDENCE.md 零触碰故未跑 evidence_index_format；**全量未跑（多窗口令）**。

---

# R220 续棒笔（2026-12-19·同会话续棒一）

## 目标（调度续棒令·编号勘正见下）
- 主面＝R218 沿留⑤：同形 156 体两 call 目标逐族 own-body（重挂核＋拆除核·312 站）＋S 核 156 件。
- 余力＝R219 新增沿留③：FUN_6f2ee650／0x6f0a3540 own-body。
- **调度令编号勘正**（事实不改）：调度注记「R219 沿留④＝同形 156 体」实为 R218 沿留⑤（R219 §I 之④字面＝FUN_6f7e8bc0／FUN_6f7ea210 own-body·未取）；「R219 沿留⑥＝FUN_6f2ee650／0x6f0a3540」实为 R219 新增沿留③（§I 之⑤字面＝CModelCinematic vt join·未取）。本刀按任务面实义取 R218 沿留⑤＋R219 新增③。

## 对账与资源
- 开工 fetch 后 HEAD==origin/main==2d6ef4608（零前移）；台账末节 R219·R220 未占号（pickaxe 零命中）；「增补八十六」零占；件名 sdbhost20 空闲。
- 前身窗（同会话）留盘件消化：recon19d.py 重跑与 recon_out19d.json 字节全等（sha256 2039d16f…9684b）＝族谱读数收编核；侦察主面自 R218 在库探针 EXP 重建（recon20.py 双跑同哈希 a2dd58ae…40e7）＝双源互证。
- 查库先行：468 内核址两形全树检索全零命中；阳性对照 0x6f6ed970 36／0x6f1205ce 1364／0x6f984c28 10＝通道有效。
- 避让：BATTLE-CARRY17-EV（battle 域）／MENU-ARMSEQ2・3-EV（menu 域）零触碰；盘面 menu-armseq 三件零卷入。

## 取证读数
- 三核 own-body 468 件＝重挂核 143B/59 ret_cc1×156（单 call＝S 核·零 abs）＋拆除核 124B/53 ret_cc4×156（双 call＝S 核＋free 桩·abs 恰 1＝tag 站）＋S 核 67B/29 ret_cc13×156（零 call 零 abs）；归一形各恰 1＝模板实例族；468 址查库全零在档＝新登记成立。
- tag 156 串全 distinct＝TSExplicitList<元素>（U/V 两形）；caller 谱 312 核＝SELF 312（每核恰 1 自站）＋OTHER 1139（STRICT 734／LOOSE 375／BLOCK 30／UNRES 2）＝宿主三级回扫（STRICT→LOOSE→BLOCK→UNRES）·BLOCK 回扫起点须自站重扫（与 recon 判据统一）。
- 余力两件 own-body 全 SEQ：FUN_6f2ee650 50B/15＝[this+0x1d4] 音频播放对象释放体（双 callee 0x6f33d940/0x6f33a300＝e0279 增补⑳③既档 join）；FUN_6f0a3540 67B/24＝CMinimapImage slot27 语义体（容器清理＋指针数组环释放→尾跳 0x6f0a1f40）。

## 证据件与验证
- 探针 `evidence/parsers/probe_render_sdbhost20_ev.py`（sha256 97c8a1f7…fdd1·561945B 纯 LF）。
- 摘要 `evidence/summaries/render-sdbhost20-ev.txt`（sha256 73e81cf0…3a5c·17054B 纯 LF）。
- 探针自检 22/22 PASS；--write 双跑 stdout 逐字节全等；--check CHECK SAME。recon20.py 双跑同哈希。
- 首跑自检红七笔全模板／期望值侧（ts.pop 双弹／R3 seq 键／R1 投影／R4 tag_off 类型与 V=class 前缀／R5 BLOCK stt 重置统一／emit int 拼接）＝机器读数为准。
- 纯取证零码无 cargo 面；EVIDENCE.md 零触碰；全量未跑（多窗口令）。

## 未决项
- 沿留（第 221 轮起）：UNRES 2 站函数级宿主；OTHER 宿主 1139 站逐域归容；0x6f0a1f40／0x6f0cab80 own-body（按需）；tag 元素业务名逐域 join（按需）；R219 沿留①②④⑤＋R218 沿留②③④⑦承原样。
- 未挂可写刀：本刀全为模板实例内核与释放/拆卸面，无可独立实现的行为面；消费接口＝E-0300 增补八十六 §B/§D。


# 同面撞名勘正笔（2026-12-19 14:3x·首笔 f5776c901 后）
- 首笔 f5776c901 的 evidence/parsers/probe_render_sdbhost20_ev.py 被同面他窗 RENDER-SDBHOST14-EV（sess_54cc3dbc·调度在我 R219 落库后并行派出·同任务面同件名谱）14:31 盘面覆盖；本窗 14:34:10 提交走工作树路径＝误卷入其探针快照（HEAD 该件非本窗产出·与摘要不配套）。
- 处置＝勘正笔（不加台账节不占轮号·1dae4c206 先例）＝自 .local/render-sdbhost13-ev-r219/probe20_rebuilt.py 字节复原本窗探针（sha256 97c8a1f7…fdd1＝首笔登记值全等·BLOBFILE 不触盘面）＋e0300 尾追加勘正注记；SDBHOST14-EV 探针留盘在途零触碰；SendToSession 核转其窗（R220 已保号·其改号＋改挂件名）。
- 教训候选＝同名件谱在调度并行派工下会撞：取证窗落新件前 grep 件名既有纪律不防「他窗稍后写同名件」的时序卷入；BLOBFILE 提交对 evidence/parsers 新件也应优先用等号形（自 .local blob 读）而非工作树路径形。
