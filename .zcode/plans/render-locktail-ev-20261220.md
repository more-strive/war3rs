# RENDER-LOCKTAIL-EV 任务记录（render 台账 R254·2026-12-20·取证窗）

## 目标

调度派工令受理：render 线取证窗，兑现 render 台账 R253 节沿留移交两件：
- 主面＝沿留②：`0x6f158710` 体逐支读法（shape 带界）——own-body 全 SEQ＋逐支语义走查＋caller/callee 谱闭环，与 R244–R253 锁域/构造族既档对合归判。
- 余量面＝沿留①：`0x6f158784` 双入口裁定（R253 勘正候选归域窗·若属本域可核即取·勘正裁定落档不代改）。

## 证据 ID 与资源/REA 依赖

- 基准：docs/EVIDENCE.md E-0291 行；docs/evidence/e0291.md 取证注记二十至二十八节（租约锁面域/Os 对象池域既档）；docs/tracks/tr-render.md 前沿行；.zcode/plans/worldrender-parity-ledger.md R251–R253 节。
- 既档 join 面（查库先行·引用即闭）：R244 q2lease（lock 域 25 体清单·enter_L2 0x6f158610 0xffe00000 掩码门/事件表 0x6fbdbc2c/SetEvent 0x6f94e158/exit_L2 0x6f1586d0 caller 2 站/0x6f1585b0 30B/8）；R245 q2lease2（CAS-A 0x6f157a20 caller 3 站·第三站 0x6f158734 未归容）；R252（0x6fb684cc 写方 {1,2500}∈0x6f1580a0）；R253（0x6f158710 148B/55 shape＋0x6f158783 归容＋勘正候选注记）。
- 空洞（查库零命中·本窗补钉）：0x6f1585d0、0x6f157fb0、0x6f158920 三体全库零命中。
- 目标二进制：Game.dll sha256 e04d1716…0c3a（探针锚 GAME_DLL_SHA256 动前实跑一致）。
- 零新 REA job（零桥 capstone＋PE 直读·capstone 逐字节滑窗）；工具＝.local/locktail-ev-r254/{recon1,recon2,gen_probe1,build_blobs}（不入仓）。

## 实现范围（纯取证零码）

1. 主面 0x6f158710 逐支：own-body 全 SEQ 148B/55 ret_cc12 rets[87,147]（R253 sha+seq 逐位恒等 join）；支A edx 门／支B 主支（call 0x6f1585d0→CAS-A 站 0x6f158734＝R245 caller 3 站归容补全→0xffe00000 掩码门→inc 0x6f152c10→事件表 SetEvent 唤醒前持有者）／支C 高位形（call 0x6f1585b0 置旗）／支D 取槽（call 0x6f157fb0）／支E 自旋环（[0x6fb684cc] 站 0x6f158783＝R253 第 7 读方站 join→nop 垫→耗尽 call exit_L2 站 0x6f158799）／失败尾；jumps 全表 9 支机读。
2. caller/callee 谱闭环：caller E8 恰 1 站 0x6f158926∈0x6f158920（15B/6 cdecl 壳·全 SEQ 新钉）；私有 callee 双件 0x6f1585d0（14B/6·E8+E9 两通道全来自 0x6f158710）＋0x6f157fb0（50B/28·E8 恰 1）；0x6f1585b0 R244 复钉＋E9 恰 2 站 join。
3. 余量面裁定：0x6f158784＝归容器假墙伪宿主（非入口）——入口四通道全零（E8/E9/jcc rel8+rel32 逐字节滑窗/dw .text+全文件）＋非 55 条指令边界＋假墙源头（off 0x71 `mov esi,[0x6fb684cc]` imm32 首字节 0xCC 落 va 0x6f158783＝「最近 cc 墙」回扫截断点）＋R244 形机械复现（walk=32B/13 ret_cc12 伪流·首条 opcode 0x84 起 imm32 中间字节）；R253 勘正候选「jcc 直跳入口（线性吞并）」收窄为否；波及补钉＝0x6f155800 caller 第 6 站 0x6f15878d 同假墙归容；exit_L2 caller 2 站真身 {0x6f158466∈壳·0x6f158799∈8710}。

## 未决项（沿留移交 R255 起·按需域窗）

①0x6f158920 壳上游 caller 谱；②0x6f1585d0/0x6f157fb0 两私有 callee 逐支读法（本窗 shape 带界）；③CAS-A caller 站 0x6f15851b 宿主 R245 正向 join（0x6f1584e0）与本窗归容器读数 0x6f1584f2 差异并存（归容器局限·域窗裁定）；④R244/R253 摘要件勘正注记回写（旧摘要零代修）；⑤四既档宿主 callee 谱余件/互斥名参域/链头站谱余件/NetProvider 宿主域（承原样）；⑥'Engine %x' 真宿主 0x6f05f710 逐支（EvtSched 域窗）；⑦运行期件（他机）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_render_locktail_ev.py：**65/65 SELF-CHECK ALL PASS**（summary 模式＋--write 双跑＋--check 复跑）。
- --write 双跑同哈希：sha256 **e83fe9467fde89db1a8343d2588c336a1e9d9f5651a38dd31f58587abd98ab2d**（7967B）；--check SAME。
- 探针 sha256 993a75a87c5f36e3e46c48b53cd5efd125cfb5786bb87237cba1029272d80d7a（28238B）；摘要 evidence/summaries/render-locktail-ev.txt 7967B 纯 LF。
- evidence_index_format（受保护 swap 跑法＝备份→swap→跑→恢复→sha256 对拍）：**6 passed 0 failed**；四文件恢复后对拍 HEAD blob 全 IDENTICAL。
- 班中事故如实登记：探针首版 SUMMARY 路径沿用 R253 模板未替换，--write 误写 render-lockdeep3-ev.txt（R253 摘要件）——即查即 `git cat-file blob HEAD:` 原始字节直写复原（7036B·sha 0b7c66d9… 恒等·i/lf w/lf 一致·update-index 后 status clean·checkout smudge CRLF 版假修复已被字节级恢复纠正）＝零数据丢失；gen_probe1 补路径替换行后重新发射。
- 全量未跑〔多窗口令〕；零 crates 触碰。

## 对账与纪律

- 开工 fetch HEAD==origin/main==14d2f6646；前身世系 sess_39f37ea2（R251/R252/R253 三棒·到限交棒）ListSessions 现读无现役窗＝非判死防复活撞车。
- 台账末节现读第253轮→取 R254（「第254轮」台账零占用·「取证注记二十九」零命中·件名谱 locktail 零占用）。
- 落库四件：docs/evidence/e0291.md（取证注记二十九·BLOBFILE 尾追加）＋.zcode/plans/worldrender-parity-ledger.md（R254 节·同款）＋docs/tracks/tr-render.md（前沿 R254 置顶·动态锚 1:1 前插·未触区恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列段合并瘦身「锁面纵深四五（R251/252）；锁面纵深六（R253）」→「锁面纵深四五六七（R251–254）」·格 159→149≤160·单段≤50·CR 397 守恒·恰一行差恰一格差·承载核验二十五/二十六/二十七节头在档＋二十九新节）。
- 两新件（PATH=blobfile 等号形）：evidence/parsers/probe_render_locktail_ev.py＋evidence/summaries/render-locktail-ev.txt。
- 盘面他窗在途件零触碰零卷入（sdbhost20 两 M·audio-hitcc M·q2sub ?? 死窗残留）；crates/ 零触碰；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零新 REA job。
