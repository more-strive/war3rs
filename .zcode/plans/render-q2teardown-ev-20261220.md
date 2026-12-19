# RENDER-Q2TEARDOWN-EV 取证窗任务记录（render 台账 R243·2026-12-20）

## 目标
调度续棒注记：R242 写码窗（f7f97b9cb）落库后，本窗以取证窗身份续做 render 台账 R243 面（E-0291 档）＝①本刀新增未决四件 U2/U3/U5/U6；②承 R241 取证沿留静态件（+8 正值 armed 写方谱静态面／0x6f157040/100/1f0/1e0 四原语 own-body／E-0071 池原语深层）。hit_cc 声域件与 '.G'/'.I' 不取（归声域域窗/运行期他机）。

## 证据 ID 与资源/REA 依赖
- 消费在档：E-0291（取证注记八至十三·消费注记五）、e0231 §6-6（ctor 侧 asm 引用）、E-0071（池原语）、e0223（stub 农场/池既档读法·ev93-poolfam 站钉）、e0341:912（「cookie」称谓交叉注记来源）、E-0213/E-0300/E-0328（CS/锁既档 join）、R240 十回调表。
- 零新 REA job：全部零桥 capstone＋PE 直读（testdata Game.dll sha256 e04d1716…0c3a 动前实跑一致，探针 S0 断言）。

## 实现范围（纯取证零码·crates 零触碰）
- A U2：eh 迭代器族七体 own-body 全 SEQ＋逐元素序（ctor 正序/dtor 逆序/unwind 助手/两守卫/prolog/epilog）。
- B U3：atexit/__onexit/__onexitinit/__doexit/DLL 入口/security_check_cookie/report_gsfailure own-body＋exit 期逆序遍历机读（U3 UNPROVEN-STD 升级）。
- C U5：十回调 22 条全钉＋尾 7 条 [15]-[21] 逐条补钉。
- D U6：26 handler 七条形＋FuncInfo 26 件＋unwind funclet 52 件＋构造/析构状态对称＋形差三站解释。
- E：栈属主 0x6f7adef0 全 SEQ＋取槽三实例读方谱＋提交体＋写站形普查带界负结论。
- F：cs_init/cs_delete/lock_ctor/lock_dtor own-body＋一层 callee＋两壳＋组合 ctor＋农场侧引用计数机读对合。
- G：池四体 own-body 深层（R241 注记十三③ 叙述勘正候选）。

## 验证结果
- 探针 evidence/parsers/probe_render_q2teardown_ev.py：**1423/1423 SELF-CHECK ALL PASS**（默认跑）；--write 双跑同哈希；--check 复跑 CHECK SAME sha256 672c4c9aca8b2190d6c1e9b431b8a648bd8deb8d327f5b9e823a4a3b5b0d2806；摘要 evidence/summaries/render-q2teardown-ev.txt 9005B 纯 LF；探针 239298B sha256 d536867bc12c43e8a1b4177a8e038dd4b05115f9f1cf1d39bcbb00532d4b53f8。
- PIN＝builder（.local/render-q2teardown-ev-r243/gen_probe.py·三段模板 p1+p2+p3 合成）自 Game.dll 机械读数注入零手抄；生成期自检红约三十笔全检查侧（机器读数为准改检查侧零钉值改动，明细见 e0291 取证注记十四）。
- evidence_index_format：见收尾读数。全量未跑（多窗口令）。

## 未决项（沿留移交 R244 起）
①0x6f7af0a0 758B/208 提交执行体 own-body（租约域窗）②0x6f7b8390/0x6f7b87e0 own-body（租约域窗）③lock 二层 0x6f158610/0x6f1586d0 全 SEQ＋0x6f1574a0 own-body（锁域窗）④FUN_6f7a7590 元素析构体 own-body⑤hit_cc 声域件（承原样）⑥'.G'/'.I'（运行期他机承原样）⑦e0341.md:912 勘正候选裁定（menu 域窗）⑧R241 注记十三③ 勘正候选裁定（归属窗）⑨FuncInfo 状态机遍历算法本体（MSVCR120.dll 承原样）。

## 勘正候选（归属窗裁定·原文不代改）
- e0341.md:912 FUN_6f157040「cookie」称谓 → 实为 InitializeCriticalSection(this) 转发体（menu 域窗）。
- R241 注记十三③ pool_drain『ctx 挂起链清扫环＋Ordinal_403 逐节点 delete』→ 实为 ctx+0xc 块链逐块 Storm!#403 free·零逐节点 delete（与 e0223.md:604 一致）。

## 对账
- 开工 fetch HEAD==origin/main==23faf45ac；台账末节现读第242轮；「第243轮」全库零命中；「取证注记十四」零命中；件名谱 q2teardown ls-files 零占用。
- 班中基点前移多笔（menu R512→R515·battle R578）全与本窗 render 台账及 e0291 零交集；落位前现读 a16254622 重建 blob，显式 --base。
- 盘面他窗在途件（cinegate_ev40 两 M·sdbhost20 两 M）零触碰零卷入；sentinel clean。
