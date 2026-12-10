# LOADCHAIN-EV2 任务记录（装载链沿留纯取证窗，2026-12-10；菜单台账 R168，TR-GLUE）

## 目标

E-0338 未决项静态面四件清账（前序＝ac5cb065 取证、20d1a27d 消费落码、9325e06e 套件
V1–V10、a481eac1 lib 侧验收，均已入库）：①会话接口 vt 实现结构静态转录（未决1 前半）；
②MM case0x16 静态面（未决5/沿留②）；③+0x610 站语义定谳＋生产接线面登记（验收窗沿留）；
④TLS 身份静态可证部分（未决1 后半；动态面只登记不领）。

## 号位/轨归属

- E-0338 载于 `docs/tracks/tr-glue.md` 待取证⑧（载图 E2E 第一窗挂号）；本轨台账＝
  `menu-parity-ledger.md`，末节实读 R167（MENU-SCROLLBTN-W 在途未提交）→本窗认领 **R168**。
- tr-glue.md 两处登记（待取证⑧ 尾注＋前沿行首位）；台账加 R168 节。

## 证据 ID 与查库

- 消费 E-ID：E-0338（正身）、E-0206（TLS 静态链/AUEvtContext）、E-0211（FUN_6f04efb0 体/
  TLS 槽 5 锚）、E-0213／E-0319 增补（Q8B-EV2）③·（Q8B-EV3）③（+0x610 值域/写方全谱/
  间接域收口——五写站字节级复验不翻案）、E-0102①④⑤（注册对/fire 链/普查）、E-0109①④⑫
  （观察者基座/fire 调形/vt[2] 注册虚分派）、E-0114/E-0121/E-0125/E-0126（MM case 表/
  延迟切屏/全局请求）、E-0271＋增补（LAN 链/未决②/装载原语）、E-0229/E-0238（装载链/值链）、
  E-0192（FUN_6f3a56d0 网络玩家操作族）、E-0226（CLoading 槽55/vftable）。
- 在库 raw 复用（零新 job）：e0338a/c/d 三份（FUN_6f30c180/6f3119c0/6f311ae0/6f30f560/
  6f30ed20/6f30eda0 伪码＋asm＋read_bytes 字节裁决）。
- 基准身份：War3.exe `487622df…`／Game.dll `e04d1716…`（G0 机械钉）。

## 定谳范围（详见 e0338.md 增补节与摘要 S1–S6）

1. **①vt 实现结构**：ECX 数据流勘正（四原语 ECX＝玩家记录 N+8+slot*0x304——G1「TLS 会话
   +0x34」持有者勘正）；构造站全链（boot FUN_6f0280e0→Engine.cpp 容器→工厂 FUN_6f2ff190→
   CNetData ctor FUN_6f3011e0（玩家数组 stride 0x304×2）→记录基 ctor FUN_6f3020b0：
   CNetObserver vt 0x6f987010＋两 CObserver 子对象＋64 桶注册表）；派发环本体＝
   CObserver vt 0x6f95651c（RTTI `.?AVCObserver@@`）槽2/4/5→FUN_6f056340 桶走查→
   target vt[3]＝屏槽3；CallbackObserver 节点 vt 0x6f986ff4 槽 2/4/5 共享基座。
   访问面普查：setter 10 站（0xd 安装站∈FUN_6f0280e0）、getter 索引域 {5×28, 0xd×220,
   0xe×39}。
2. **②MM case0x16**：臂 0x6f2d270d（注销键补钉 0x4009007d＋DAT_6fb69028=2＋延迟切屏）；
   送达码 0x16 注册站全库恰 2（FUN_6f30eda0 EDX 参＝node+0xc；主站 0x6f2d3cfb∈
   FUN_6f2d3c80 kind==1 支＝MM case0x15 臂 0x6f2d26f7 唯一 caller——arm/disarm 对合）；
   派发＝session 通道 B 表 7d 键 walk；键 7d 生态 33 站（C7 形写站候选×4）；准确 fire 站
   ＝网络泵 wire 域（E-0271 刀二 P3 口径维持）。负结论：6a16/首栈参-0x16/event+8=0x16
   C7 形/MM 槽55 名对——全零或带外；FUN_6f0b0130=0x400b0064 聚合通道（0x16 唯一站＝
   BattleNetWorking 屏）；FUN_6f0bb810=字段 setter 非 fire（G4 候选③勘正）。
3. **③+0x610 接线面**：FUN_6f30f560＝R→P→CNetData[2]→N+0x610；工厂写站 FUN_6f2ff190
   0x6f2ff1f4/f7；消费面 13 站普查；slot55 尾段字节窗 0x6f2bd99c 钉。写码归消费窗。
4. **④TLS 身份**：两级访问代数终裁（ECX=表索引、槽号=全局 0x6fbb8628——E-0206 事实①
   伪影候选终裁成立）；索引簇 6 站（0x6f04ef90..f018）；安装站 FUN_6f04efe0（TlsAlloc
   包装 0x6f158a10→存索引→就绪旗 0x6fbb8624）；0x6f158a10/20/60=TlsAlloc/TlsFree/
   TlsSetValue IAT 钉。动态身份（TEB 槽号/表基/跨线程序）＝运行期面只登记。

## 探针读数与哈希

- `evidence/parsers/probe_e0338ev2_loadchain_ev2.py`：**134/134 PASS**（S1 原语五体/S2
  派发环/S3 构造站/S4 MM 0x16 正负扫描/S5 +0x610 接线/S6 TLS 簇）。
- `evidence/summaries/e0338ev2-loadchain-ev2.txt`：943 行，sha256
  `0db00d02e63d0453923455af3cb5c5c18f97f5d3f8ea781616dd723198d306ed`；`--write` 后
  `--check` 双跑逐字节一致（SAME）。
- 零 REA job（桥零接触）；零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 未决项（移交）

1. 键 7d 事件准确发出站＝网络泵 wire 域（E-0271 刀二 P3 口径，既有沿留不变）。
2. [MM+0x370] 子对象身份（vt[3] 实现；+0x370 写方带 FUN_6f2b8198/6f2b8840/6f2bcc1d
   的关系）＝新增小项。
3. CallbackObserver 独有槽 3/7/9（FUN_6f30fee0/6f306ba0/6f30ca60）体级；A/B 表 fire
   触发语境（E-0210 泵域既有面）。
4. TLS 动态身份（TEB 槽号=*0x6fbb8628 运行期值/表基/跨线程序）＝他机通道；E-0206/E-0230
   「槽 13」读法张力（表索引 13 ≠ TEB 槽 13）移交运行期窗裁决（采样事实不动）。

## 验证结果

- 定向＝探针自检双跑同哈希（上述）；evidence_index_format 未触发（本窗零 EVIDENCE.md
  索引行改动——E-0338 行不动，登记走详情档增补列语义的档内节，索引 token 归收班窗）。
- 全量未跑（多窗口令 2026-12-05）；本窗零 crates/ 触碰，无编译面。
