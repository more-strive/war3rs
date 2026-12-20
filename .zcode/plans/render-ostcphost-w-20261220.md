# RENDER-OSTCPHOST-W 任务记录（render 台账 R276·2026-12-20）

## 目标

tr-render 可写刀「OsTcp 连接构造分派双宿主域转录刀」消费落码：消费 e0291 取证注记五十九（render 台账 R273 RENDER-HST2ST-EV fb626a8cc），把三体 thiscall 原语逐句转录为模型层（`render::ostcp_host`）——宿主 A 0x6f15aac0（IOCP 关联臂）、宿主 B 0x6f15af90（非 IOCP 构造臂）、容器 0x6f166ba0（[+0x618] 门双臂构造分派）。写码窗：零新 REA job。

## 证据 ID 与依赖

- 主面：`docs/evidence/e0291.md` 取证注记五十九（R273）：宿主 A own-body 全 SEQ 210B/72 条 ret0x20_cc sha 8fa945e7…／宿主 B 166B/59 条 ret0x1c_cc sha 390e674b…／容器 219B/68 条 ret0x18_cc sha 0de9cb23…／init5 130B/37 条 ret0x14_cc（沿留② extent 既钉）＋R268 候选 0x6f15aac3/0x6f15af93 非函数边界勘正证伪（真界各前 3B＝55 8b ec SEH 帧）＋census 三通道＋SEH 三 eh 桩＋vt 双表 8+8 槽＋caller 谱＋边界链。
- 探针：`evidence/parsers/probe_render_hst2st_ev.py`（197/197·摘要 sha256 2ddf1d74…01de 双跑同哈希既档）；摘要 `evidence/summaries/render-hst2st-ev.txt`。
- 既档 join：R268 注记五十三（send 面 0x6f165800/census 站窗）＋R270 注记五十七（查体 0x6f164140/败臂辅助 0x6f1604a0/标签/Storm!#401）＋R266 槽窗（vt B 槽 5/6）＋e0278（__CxxFrameHandler3/cookie）＋e0341（容器引用级）。

## 未决项（UNPROVEN·显式 Pending 承载不补猜）

1. vt 域词：双表 8 槽槽语义与双具体类归属＝表形域窗沿留（R273 沿留⑤）。
2. IOCP 运行期接线/完成端口通道＝他机承原样（沿留⑨）。
3. 容器 [+0x618] 门旗写方＝域窗沿留⑧。
4. 容器三站上游 {0x6f15f3f6/0x6f15f434/0x6f1664bb} 宿主归容＝沿留①。
5. init5 0x6f15b0d0 own-body 逐句＝沿留②（替身承载调用面 5 参形）。
6. 断开臂 callee {0x6f162280/0x6f166220/0x6f160040/0x6f1604a0/0x6f164140} own-body＝沿留⑦等（替身承载）。
7. SEH/GS 帧结构＝注记级不落行为（异常路径静态不闭合·tryLevel 写同注记级）。

## 实现范围

- 新件 `crates/war3/src/render/ostcp_host.rs`（子模块 `render::ostcp_host`·先例 audio/notif_upstream 同谱转录模型形）：
  - 转录函数 `host_a_construct`/`host_b_construct`/`container_dispatch`（SEQ 站序逐句·栈参按 push 站序机械还原 HostAArgs 8 参/HostBArgs 7 参）；
  - 承载形 `OsTcpEvent` 十站事件＋`OsTcpHooks` 十替身（alloc/init5/IOCP/send/查体/断开 A·B 两形/第二 callee/汇合/败臂）＋`ConnMirror`/`ContainerMirror` 镜像；容器→宿主真转录链直调＋HostConstruct 站事件记位；
  - 常量面 `OSTCP_PINS` 四钉＋`CANDIDATE_CORRECTIONS` 候选勘正对＋vt 双表/SEH/census/站内偏移/门靶/共享退口/R270 边界链 join 常量。
- 挂载 `crates/war3/src/render/mod.rs`（+注释）；`crates/war3/Cargo.toml` 新增 `[[test]] render_ostcphost_e0291`（required-features = ["render"]）。
- 新件 `crates/war3/tests/render_ostcphost_e0291.rs`（U0–U7 八测）。

## 对账（班中基点前移）

开工基点 044e3325b（调度）→现读 b32073235（任务书既注 render 两笔）→落库前 HEAD 前移四笔 {c6e13253b（AUDIO-NOTIF9-EV audio 轮 115·e0291 注记六十三＋E-0291 行增补列迁移＋并段）、e7e089793（BATTLE-OVR340-W battle R620·e0335 消费注记十一——异档，与本面 e0291 消费注记十一同号异档不相涉）、3ae33c2a6（勘正笔）、9e75cdb12（收班笔）}＝与本面零行为交集；四个共享档 blob 自落位前一刻 HEAD blob（9e75cdb12）现读重建·显式 --base〔形态⑰⑱〕。E-0291 行开发列在 NOTIF9 索引行迁移后现格 95，直接尾加超 100——按先例做合并瘦身「租约续深五面（R245）＋租约任务域消费（R246）→租约续深＋任务域消费（12-20 R245/246）」（承载＝台账 R245/R246 节头在档机械核），格 95→96≤100；增补列尾 token「；OSTCPHOST（R276）」格→91≤160 段全≤50。台账末节现读第275轮＝本刀取 R276（四处零占用）。

## 验证结果（实际输出）

- 定向套件：`cargo test --workspace --test render_ostcphost_e0291`＝**8 passed; 0 failed**（U0 钉表＋候选勘正/U1 宿主 A 三路径/U2 宿主 B 三路径/U3 容器双臂＋败退/U4 vt 双表 join/U5 SEH/GS＋站表/U6 census/U7 摘要哈希门）。
- 同域回归：drawpass_batch_e0291 **32/32**＋drawpass_farm_e0291b **12/12**＋drawpass_lease_e0291c **9/9**。
- `cargo check -p war3 --lib`：绿（2 个 warning 系他窗 notif_upstream 既有·零触碰）。
- rustfmt 两新件 --check：CLEAN。
- **全量未跑（多窗口令）**。
- 生成期检查侧红三笔（全 builder/检查侧·机器读数零改动）：容器臂1 败退误把 CONTAINER_FAIL_EXIT 地址当返值＝改 0（机械形 alloc 败 eax=0）；FUNCINFOS 第三项位运算手误＝改机读值 0x6fadabd0；套件 drop(oc) 延长借用 E0502×20＝删 drop 改先例 NLL 形。

## 账目（共享档·BLOBFILE 显式 --base）

- docs/tracks/tr-render.md：前沿 R276 置顶（动态锚第一条前沿行 1:1 前插·行数 161→162·未触区字节恒等断言内置）＋可写刀翻已落码（一处段替换＋尾挂落码句）。
- docs/evidence/e0291.md：消费注记十一（纯 LF 尾追加·注记五十九/六十三节在基零触碰）。
- docs/EVIDENCE.md：E-0291 行开发列合并瘦身＋尾 token·增补列尾 token（混合行尾·CR 守恒 397·恰一行差两格改·格长断言实测回填）。
- .zcode/plans/worldrender-parity-ledger.md：第276轮节（尾追加）。
- 任务记录：本档（工作树形）。
- crates 其余零触碰；工作件留 .local/ostcphost-w-r276/（blob×4·测试日志）不入仓。

## 沿留移交（R277 起·按需域窗·承 R273 清单）

①vt 双表 8+8 槽表形域窗＋双具体类归属（承⑤）②容器三站宿主归容（承①）③容器 [+0x618] 门旗写方（承⑧）④init5 own-body 逐句（承②·extent 既钉）⑤断开臂 callee own-body（承⑦·extent 未钉）⑥IOCP 运行期接线＝他机承原样（承⑨）⑦R268 清单①②③⑤＋R270/R271 清单承原样。

**R273 挂刀面「OsTcp 连接构造分派双宿主域转录刀」就此闭合。**
