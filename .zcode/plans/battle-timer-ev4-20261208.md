# 任务记录：TIMER-EV4 定时器域沿留清账（对局线纯取证窗，2026-12-08）

- **台账号位**：R191（开工 HEAD=9814dcdb 对局台账末节 R187 初认 R188；班中 INPUT-FHDRV-EV=R188／
  Q8B-EV5=R189／UANIM-EV6=R190 相继先落保号，应用重启恢复后重读 HEAD=0efdd359 末节=190 核定；
  本窗认领未落任何提交＝让号干净实取 R191）。
- **目标**：①TIMER-EV3（R177/14e5c483）沿留五件定谳＝slot5 宿主对象身份／FUN_6f035f30 eax＋
  [族+0x60] bit6／0x6f044500 jmp thunk 上游消费面／0x6fbe40a8 句柄表写方域／四微壳运行期调用者
  静态面收尾；LoadGame 族钟恢复真链维持他机登记不取。②TIMER-W4（R183/e11bd46c）新登记沿留三件
  复核定谳＝0x6f0528b0 软减核位型分歧／FUN_6f036e70 主链重基平移挂接（收割后 due 相对化下一轮
  比较域自洽）／臂D word[+0x16] 写面＋soft_fmod 整除域伪影域。交付落码契约 G1–G5 交纯消费写码窗。
- **证据 ID**：E-0231（本档增补 TIMER-EV4）。查库命中即引零重复取证：E-0327 §⑤ D1、E-0278 G2、
  E-0333、E-0253 增补二、E-0250 事实O/AV、E-0215/E-0239、E-0310 §⑤＋E-0309 增补五、probe_e0324
  （load_pe/va2off 配方）、R190 UANIM-EV6（FUN_6f10c720 soft_fmod 消费域交叉）。
- **资源/REA 依赖**：零 REA job（零桥 capstone＋uc_emu32 全程；桥冷未触——与 UANIM-EV6 同口径，
  纯静态＋真字节通道无桥需求）。目标二进制班前复核吻合（War3.exe 487622df…／Game.dll e04d1716…）。
  零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰。
- **实现范围**：纯取证窗零行为代码。新增件＝evidence/parsers/probe_e0231_timerev4_static.py
  （17 断言）、evidence/parsers/probe_e0231_timerev4_emu.py（13 断言）、
  evidence/summaries/e0231-timerev4-static.txt（11,374 B，sha256
  `05db79927bc7b59fe05d3bc0aef5b7910cafaa6d46acea9dbc204200c9e769a7`）、
  evidence/summaries/e0231-timerev4-emu.txt（4,166 B，sha256
  `46b2dd2b7968dd121b8d61a0b7b87e4be7c70070094dfffa468f3342464b9491`）；
  docs/evidence/e0231.md 认领＋增补（TIMER-EV4）两节（工作树直列追加，纯 LF 保持）；共享三文档
  BLOBFILE 自 HEAD=0efdd359 字节构造（EVIDENCE E-0231 行增补 token 单锚插入＋TRACKS TR-BATTLE
  概要行 ⓪ R191 段头插「P2␣␣」锚断言＋台账 R191 节尾追加）。
- **八件定谳摘要**（全文见 e0231.md 增补（TIMER-EV4）节）：
  1. slot5 宿主身份三连勘误：FloatMini vt 0x6f96fd80 仅 1 方法槽（[+4]=紧邻 Integer 虚表 RTTI
     COL 0x6fa75f88——EV2/EV3 12 槽读法翻案）；0x6f043d80＝CAgentField 体系 19 类 slot3（全
     RTTI 定名；参数序勘正 [ebp+8]=idx/[ebp+0xc]=host）；宿主真身＝NIpse::CRlAgent（0x6f952834）/
     CAgentBaseAbs（0x6f95288c）内嵌 +0x58 CDynTable<T*>（slot17 0x6f0f3350→0x6f0f2e50 六路
     事件遍历→0x6f0f2630→0x6f0f2f90 push_back）；EV3 四函数勘正（0x6f043d70 CC-walk 归并伪影/
     0x6f043e90=槽查询/0x6f045c50·0x6f045d60=RangeListener stride 0xc 12B 条目表）。
  2. FUN_6f035f30 eax 销案：三站基址=[0x6fbc5fb0] CIpse +0x60＝Relation 队列暂停旗（块+0x4c，
     同族 +0xb4/+0x108/+0x15c/+0x1b0）；AGILE_DATA +0x58/+0x5c/+0x60＝TSGrowableArray
     <AgileAgentQuery*>（FUN_6f035660(0x10) 分配 16 枚 vt 0x6f9521ec）——bit6 假说全面翻案销案。
  3. 0x6f044500＝FUN_6f0444e0 尾跳站勘误：FUN_6f0444e0＝CListener 族 slot2（4 虚表 RTTI）＋
     RangeListener::slot2 唯一 E8（0x6f045cc5）；emu EM5b 端到端（→0x6f039540→0x6f043e10→
     0x6f10a830→复位）＝上沿静态可达。
  4. 0x6fbe40a8 写方域闭合：.reloc 196 站＝195R＋1W（0x6f02d620∈FUN_6f02d4d0 0xdcB ctor）；
     装载链 FUN_6f031ce0→FUN_6f033890（tempest_thread.h:0x66）→FUN_6f02d4d0；0x6fbe40a4
     拥有者槽 4 写站（0x6f0325b1/0x6f03390f/0x6f036194/0x6f036d94）。
  5. 四微壳静态收尾：.reloc 434,027 项全扫零命中（阳性 19/15/4）＝CSiDispatch 四族死模板成员
     （E8/E9/VA/RVA/Export 五通道＋.reloc 第六通道全零）。
  6. W4-1 软减销案：21 定向＋500 随机＝521/521 零分歧；9.9−10.0 真字节 LE 00cdccbd＝u32
     0xBDCCCD00（TIMER-EV3 §③ L1126 抄错 0xBDCCCCCD 勘误，旧证原文不动）；NLZ＝bsr 逐指令。
  7. W4-2 主链重基定谳：[堆+0x48]＝300.0f 固定纪元回绕周期（非递增绝对钟）；推进支两段收割夹
     重基全序（收割①基=值源→FUN_6f034f90 due 全平移＋[+0x44]++→[+0x40]=carry→收割②基=carry）；
     EM2 双帧端到端（周期 2.5≤dt 7.0 同帧双发、跨纪元 remaining=soft_sub(5,2)=3 守恒、ε 冲零门
     5e-7→+0.0、空转支单收割）。
  8. W4-3 臂D＋fmod：非周期终态 word16=0/ext+0x10=0x10/ext+0xc=0/owner 7→6 净 −1（4f0 真跑）；
     周期重装 word16←word14＋670 amount=120.0f；臂D 唯一入口＝负超时≤−120（StartCore idiv＋
     movzx 零扩展，−130 实证 w14=w16=0xFFFF＋mod=0xC1200005）；soft_fmod 整除域 k·120 全 +0.0f、
     正域 170 点零负。
- **落码契约**：G1 主链纪元重基挂接（两段收割夹 rebase_family＋第二趟 collect_and_fire(carry)，
  EM2 对拍；tick_count_044 语义标签精化＝纪元跨越计数）／G2 臂D word16 终态钉（非周期=0／周期=
  word14 重装）／G3 软减零分歧对拍销案（21+500 向量）／G4 fmod 整除域位钉／G5 登记面五件零行为
  （CAgentField 体系／0x6f0444e0／0x6fbe40a8/a4／四微壳／NLZ）。
- **验证结果**：双探针实跑 static 17/17＋emu 13/13；两摘要 `--write` 双跑同 sha256＋`--check`
  三跑一致；evidence_index_format 实跑结果见下节（如被他窗在途件挡编译则按 TIMER-W4 先例以
  split_top_segments 等价机械核承载并如实登记）；纯取证窗零 crates/ 触碰。**全量未跑（多窗口令
  2026-12-05）**。
- **探针自纠实录（侦察至落探针）**：静态三轮＝①decode_reloc_mem_ins 对 0x6f37b349 伪站勘误
  （真指令=mov eax,[0x6fbe40a8] @0x6f37b34a，前缀精确匹配 A1/89-ModRM/0F 三级回退）；②RTTI
  邻表辨析（FloatMini [+4] 一度误判为方法槽——COL 指针定性后翻案）；③slot3 19 站逐一回溯定位
  vt0 与 RTTI（ProjectilePosition slot2/slot3 覆写形入册）。emu 预演三轮（recon5）＝①纪元 fixture
  需预置 [0x6fbb81d4]=0.0f（BSS 零→ε 门 comiss NaN 域）；②借 0x6f043e70 空址挂 slot3 观察钩
  ＋0x6f032c60 grow 钩（周期重臂入堆通道）；③臂D fixture 首版误置 bit4 分层路（flip 先行递减）
  →改双形对照（非分层 word16 全程零触／分层先减至 0）。
- **未决项（新登记沿留）**：CRlAgent 事件遍历 case1..5 深体；RangeListener 范围对象族全形
  （0x6f10b9f0/0x6f10bc00/0x6f10c370）；ProjectilePosition::slot3 弹道 spawn 面；AGILE_DATA
  16 枚 AgileAgentQuery 消费域；Ipse 队列旗组置/清调用方；LoadGame 族钟恢复真链（他机维持）。
- **共享文档操作实录**：EVIDENCE/TRACKS 工作树在他窗收班后核干净、台账随 UANIM-EV6 落库保持
  滚动——三件一律 BLOBFILE 自当前 HEAD 字节构造（构造前重读 HEAD 与台账末节核定 R191）；
  TRACKS 行单行 63,573 字符，插入锚＝「| TR-BATTLE 对局链 | P2␣␣」前缀断言锁（TIMER-EV3 先例）；
  台账锚「## R190」尾节预验＋无 R191 预检。提交后 git diff HEAD~1 HEAD 三文档逐行核他窗段落
  存在性（R187–R190 段与菜单/渲染线段零丢失）。
