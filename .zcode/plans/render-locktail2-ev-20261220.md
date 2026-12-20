# 任务记录：RENDER-LOCKTAIL2-EV（render 台账 R256·取证窗·R254 沿留①兑现）

- 日期：2026-12-20（GLM-5.3-Flash 派工窗·同会话续棒转取证身份）
- 会话：sess_4af68b6c-d57c-40dc-b3bc-2dbacf990c31〔前身 RENDER-Q2FARM-W＝本会话对账核转 R255 已落库 61073e85b 收班〕
- 开工基点：HEAD==origin/main==00b048ecb（fetch 后现读）；班中基点前移两笔 {00b048ecb＝BATTLE-SLOT5DEEP-EV3 battle R597·8996b50f＝MENU-S55RETRIG-EV menu R527}＝全与本面零行为交集·四共享档构造基==现 HEAD blob 三点恒等
- 落库基点：提交前现读 HEAD（显式 --base）

## 目标（调度续棒令）

render 台账 R254 节沿留移交①：0x6f158920 壳上游 caller 谱（谁调壳·域窗按需）。
E-0291 域；源数据＝Game.dll sha256 前 8 位 e04d1716（尾段 0c3a）静态；零新 REA job。

## 查库先行（空洞成立）

- 0x6f158920 全库（docs/evidence/ 全文＋evidence/summaries/）仅注记二十九 census 侧记
  ＝0x6f158710 唯一 caller 宿主自身（15B/6 cdecl 壳），其上游进入通道全库零命中＝空洞。
- join 基准既档：R254 pin2 host_920（15B/6 ret_cc1 sha 7cf8aa84…）；R248
  probe_render_leasedeep_ev.py bodies:h850b（189B/69 ret_cc3 rets[155,186] sha 8b7a7d49…
  ＋caller E8=0 既档＋调用谱站 3 组）；R248 aux 带界双件 {0x6f1581b0 13B/3·0x6f157f90 19B/5}。
- e0291 既档 TryEnter 命中＝TryEnterCriticalSection 兼容垫域（R250/R253 面）异面非本面。

## 证据 ID 与依赖

- 主面产出＝E-0291 取证注记三十二（本窗）；消费引用＝注记二十九（R254）、注记二十一
  （R248·LEASDEEP 锁域六件＋aux）、注记二十五/二十六/二十七（R251/252/253 锁面纵深）、
  注记十四（R243 eh 迭代器域）、E-0231 §6-6。
- 工具链复用＝evidence/parsers/probe_e0324_doodad_audio_static（GAME_DLL_SHA256/load_pe/va2off
  单源）＋R253 probe_template3 通用段＋R254 recon 机械同构（walk/resolve_station/五通道 census）。

## 实现范围（纯取证零码）

- **主面＝0x6f158920 上游五通道 census**＝E8 恰 1 站 0x6f1588cf∈0x6f158850（h850b·off 0x7f）｜
  E9/jcc/dw_text/dw_file 全零＝单一调用方·纯代码通道＝caller 谱闭（1 站 1 宿主零 unresolved）。
- **宿主 h850b own-body 全 SEQ 189B/69 join R248 逐位恒**＝语义定谳（新读法·新串钉
  0x6f962fd0='%s(%u) : CDebugOsRWLock:%08x:TryEnter(%c) already owned\n'）＝
  **CDebugOsRWLock::TryEnter 域宿主（B 单元 TryEnter 族·与 h700 Enter 串 0x6f962f98 成对＝
  双单元对称语义正名：A＝Enter 族｜B＝TryEnter 族）**＝主径单遍零回边（jcc 3 支全前向）＝
  逐句读法＋arg0 双角色机读（RW 旗＋壳透传参）。
- **二级谱＝h850b 入向五通道全零＝0x6f158920 上游链静态止于 h850b＝虚表槽间接驱动**
  （E8=0 即 R248 既档 join；E9/jcc/dw_text/dw_file 四通道本窗补钉）。
- aux 双件 shape join R248 逐位恒（own-body 逐句承 R248 沿留①域窗余件不取）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_render_locktail2_ev.py **54/54 SELF-CHECK ALL PASS**；
  --write 双跑＋--check 复跑同哈希 sha256 3f0ae42733dbc42e42b17c9901122e203ba22aa552a798f303bdafea6110b939
  （摘要 4812B 纯 LF；探针 sha256 ce885e6bc092b637131347826ae3abafb5413f25119e0813329d55ba540b832a 21524B）。
- PIN=builder .local/render-locktail2-ev-r256/（recon1/recon2/gen_probe2 自 Game.dll 机械读数注入
  零手抄；R248 join 基准自 committed probe PIN ast 直读零手抄）。生成期自检红如实登记
  （gen_probe2 首版三笔＋recon2 两笔＝机器读数为准零 PIN 值改动）。
- Game.dll sha256 动前实跑一致（recon S0 GAME_DLL_SHA256 断言）。
- evidence_index_format：触及 docs/EVIDENCE.md 后实跑——主树受保护 swap 跑法被并行窗在途破 lib 编译（menu E0308·非本窗面）挡＝按既档隔离树最小配方（选路径 archive HEAD＋叠本窗 blob·sha256 对齐＋温 target 复用）＝**6 passed 0 failed**；主树 EVIDENCE.md swap/restore 前后 sha256 对拍 IDENTICAL。
- 全量未跑（多窗口令）。

## 未决项（沿留移交 R257 起·按需域窗）

1. h850b 虚表槽槽位定位（CDebugOsRWLock vtable 面域窗＝静态零进入通道的驱动源）。
2. 0x6f157f90/0x6f1581b0 own-body 逐句（R248 沿留①承原样·锁域窗余件）。
3. R254 沿留②③④⑤⑥⑦承原样（0x6f1585d0/0x6f157fb0 逐支·CAS-A 宿主裁定·摘要勘正回写·
   余件承原样·EvtSched 域·运行期他机）。

## 账目

docs/evidence/e0291.md（取证注记三十二·BLOBFILE 纯 LF 尾追加·显式 --base）＋
.zcode/plans/worldrender-parity-ledger.md（R256 节·同款）＋docs/tracks/tr-render.md
（前沿 R256 置顶·动态锚 R254 行 1:1 前插·未触区字节恒等断言）＋docs/EVIDENCE.md（E-0291 行
增补列段合并瘦身「锁面纵深一二三（R248/249/250）；锁面纵深四五六七（R251–254）」→
「锁面纵深一二三四五六七（R248–254）」承载=七注记节头在档机械核＋尾 token「；壳上游谱
（12-20 R256）」＝格 151→149≤160·段≤22·CR 397 守恒）＋probe/summary 两新件（等号形）＋本记录。

## 红线自查

零 War3.exe 启动/attach/运行期探针；零视觉判读/OCR/图像生成；零新 REA job；零 unicorn/执行台；
零 crates；盘面他窗在途件（sdbhost20 两 M·audio-hitcc M·q2sub ??·e0271h 两 ??）零触碰零卷入；
共享档增量 BLOBFILE＋显式 --base；提交走 sentinel --fix＋window_stage.py commit；不强推。
