# BATTLE-VTDOM3-EV 任务记录（2026-12-21·续棒令）

- 窗口：battle 线取证窗续做·域词窗世系接替窗续棒（R640 VTDOM-EV／R641 VTDOM2-EV 同世系续做）·GLM-5.3-Flash·纯取证零码
- 目标：R641 节沿留移交③兑现＝0x6fa53174 `'%s_%s_%02d'` 的 caller 侧实参谱与拼名业务面（fmt 三槽位业务名不猜·拼名业务语义按 UNPROVEN 负证如实登记）
- 对账：开工 fetch HEAD==origin/main==56bd4d402（RENDER-FUNCDOM render R300·97899fc50 audio 轮 134 后）；6b2808dc5..56bd4d402 两笔（audio 轮 134/render R300）零 battle 档触碰＝本面未被消费；台账末节现读 R641；**班中基点前移两笔**（56bd4d402＝RENDER-FUNCDOM-EV render R300→6e1726cea＝AUDIO-BITFORM-EV audio 轮 135·E-0291 行同档异行·本面四档零触碰机械核）＝blob 四笔自新 HEAD（6e1726cea）现读重建·显式 --base〔形态⑰⑱〕；「## R642」台账/tr-battle 前沿行/e0335 增补名 VTDOM3-EV/EVIDENCE token/git log 五处零占用＝件名谱 vtdom3 零占用；盘面他窗在途件（sdbhost20 系 M／q2sub 残留／audio plans 残留／render funcdom 系 ??／push_err.txt）零触碰零卷入
- 证据 ID：E-0335（增补 VTDOM3-EV）＋承档 join＝R636 TAIL740-EV PIN（0x6f6d0740 body／面一六参叙事／面二单入口尾跳 census）/R635 CALLEE3-EV PIN（0x6f690ac0 extent/seq/census·E8 恰 1 站 0x6f3252a0 宿主 0x6f3251f0·①②③ thunk/setter 既钉）/R632 CALLEE4-EV PIN（0x6f3251f0 extent 374B/131 本级最大体·业务名零在档）/E-0053 事实⑧＋E-0300（Storm!578 0x6f1205d4 既档）/E-0340（0x6f6de410）/R641 VTDOM2-EV（0x6fa53174='%s_%s_%02d'＋0x6fa5316c='[%s]%s' 串域既档）
- 资源/REA 依赖：零新 REA job（查库五族＝caller 链既钉 join 零重证＋空洞/负证成立）；Game.dll 直读（sha256 e04d1716…0c3a 动前实跑一致）；零桥 capstone＋PE 直读；builder .local/vtdom-ev-r640/（recon3.py→facts3.json→gen_probe3.py·build_docs3.py·scan_lib3.py·日志·blob×4）不入仓
- 实现范围：e0335 增补 VTDOM3-EV（面① 六参实参谱机读＝Storm!578(buf,0x104,fmt,A=[ebp+8],B=[ebp+0xc],C=[ebp+0x10]) 三槽位机读序·0x6f6d0753..0784 16 条 live==PIN·cdecl 先推＝末参·R636 面一叙事逐位合；面② caller 链 live join＝0x6f3251f0→(E8@0x6f3252a0)→0x6f690ac0→(E9@0x6f690ad1)→0x6f6d0740 三体 extent 零漂移＋seq 10 条＋census 双站＝唯一业务 caller＝0x6f3251f0；面③ caller 实参谱空洞展开＝0x6f3251f0 站窗 21 条 live==PIN＝{arg1=ebx·arg2=edi·arg3=esi 寄存器形三栈参}＋this=ecx←0x6f68ea50 返值缓存（0x6f696500 同模板前置门＋0x6f697ea0 setter 中介站·provenance 向上＝own-body 沿留）；面④ 拼名业务面 UNPROVEN 负证＝fmt 全库仅本世系三件命中机读·三槽位业务名零在档不造词）＋台账 R642 节＋tr-battle 前沿 R642 置顶（453→454）＋E-0335 行增补列尾 token「；VTDOM3（R642）」（格 141→154·段 [3,43,14,40,12,11,12,12] 全≤50·CR 守恒）＋probe/summary 两新件＋本记录；crates 零触碰
- 验证结果：探针 evidence/parsers/probe_e0335_vtdom3_ev.py --write 双跑同哈希 sha256 b0bfd787e841381cdd3d890ceba6499687d41ef85680a8fa54930d909fb25b71·17/17 SELF-CHECK ALL PASS·--check 复跑 18/18 PASS（含摘要哈希对拍）；探针 sha256 928d679b2c60d9c30a057adf311ea27b52be0213e2d3d3e269ee628fc11306d6 18040B·摘要 5229B 纯 LF；evidence_index_format 读数见下方补记行；全量未跑〔多窗口令·纯取证零码刀无 cargo 面〕
- 生成期检查侧红四笔（PIN 键名适配 tail740 body／断形 needle 缺 68 前缀前科承／tuple-vs-list 比较恒假／负证路径分隔符归一）全检查侧修正零机器读数改动
- 未决项：①0x6f3251f0 own-body 逐句（ebx/edi/esi provenance／0x6f68ea50 返值对象身份／0x6f697ea0 写域 [0x21c] 业务面／0x6f696500·0x6f690ac0 同模板双 thunk 站谱）＝域窗/逐句窗沿留②0x6fa53174 fmt 三槽位业务名与拼名产物业务语义＝UNPROVEN 承（另刀）③两体运行期入口通道他机承原样④R636②「0x6f120688/0x6f120694 extent 钉」承原样
- 落库：window_stage commit（BLOBFILE 四共享档·显式 --base＋两新件等号形＋本记录工作树形）＝push 后收班

## 补记：evidence_index_format 读数

- `cargo test --workspace --test evidence_index_format`（主目录·提交后 worktree 同步态·工具链真身 PATH 前置）：6 passed 0 failed
