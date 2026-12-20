# BATTLE-PANELDEEP-EV 任务记录（battle 台账 R598·取证窗·纯取证零码）

- **窗身份**：war3rs battle 线取证窗（ZCode 派工·GLM-5.3-Flash），前身＝BATTLE-SLOT5DEEP-EV→EV2→EV3 续棒链（R593/R595/R597 已落库）面板域面接替新窗。调度基点 HEAD=00b048ecb。
- **目标**：battle 台账 R597 节沿留移交①＝0x6f284b10（级联键 0x4009007f handler）own-body＝启动面板下一级域窗。零新 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates、零视觉判读。

## 证据 ID 与资源/REA 依赖（查库先行·只引不重取）

- 既档 join 面：e0335 SLOT5DEEP-EV/2/3 三增补节（R593/R595/R597·级联注册链与 284f90 全 SEQ）；e0229 §⑥/K-1（注册面板＋键族普查 7f×6）；e0213:86/95（会话带玩家离场暂停路 callee 面＋+0x268/+0x270 逐槽门）；e0210:58（0x6f27ed20/0x6f27df60 caller 面）；e0231:185（FUN_6f3551a0 caller 面·「ECX 载值伪码丢参未逐证」空洞）；e0287 事实㊹（CTestGameSetup slot3 六弟臂链式生命周期协议·case3=FUN_6f285080/case4=FUN_6f284c30 既档定性）；e0266:88/91（FUN_6f242830＝LEAVE fire·callers 含 284b10·[+0x270]=2）；e0192:56（0x6f30fa20＝注销薄壳）；e0149:38（0x6f2ee6b0 会话复位）；e0246:554（0x6f95214c＝TRefCnt vt）；e0338:835（0x6f30de80 槽查询原语）；e0238（0x6f0e2df0 帧泵）。
- 资源：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工与探针内置双核吻合）。
- 通道：零桥 capstone＋PE 直读（自建 recon/builder，工作件 `.local/battle-paneldeep-ev-r598/` 不入仓；前身 `.local/battle-slot5deep-ev-r593/` 零触碰零复用）。

## 实现范围（取证闭合面）

1. **0x6f284b10 own-body 全 SEQ**＝[0x6f284b10,0x6f284c2b) 283B/85 ret+cc(5) sha ce0e2e14…：入口尾自注销站（键 7f·一次性形）＋[edi+0x10]==0 门＋0x6f2ee6b0(1) 会话复位＋0x6f34f3a0 getter＋**0x6f3551a0 注册支极性机读定谳（mov ecx,1·e0231 空洞闭）**＋CGameUI vt+0x18(1)＋[0x6fbe4238] 门＋0x6f0e2df0/0x6f30e910 双零门＋0x6f27ed20(1)/0x6f27df60 暂停发送栈对象＋[ebp-0x28]=0x6f95214c（TRefCnt vt 重盖）＋逐玩家环 12 槽界 {0x6f1c3330→+0x268==0∧+0x270==1→0x6f30de80→0x6f242830 LEAVE fire→[esi+0x270]=2}。
2. **键 0x4009007f 通道全谱**＝imm32 dword 全节区恰 7 站全归容：注册 2（284f90→284b10·**2848d0→284c60 本地镜像新钉**）；自注销 2（284b10/284c60 入口尾）；通知注销 2（284c30 case4 臂 41B/15·285080 case3 臂 55B/20＝e0287 两臂 extent/SEQ 本窗新钉）；发射 1（285080 30eda0 edx=4）；事件构造 1（FUN_6f2850?80 邻体 FUN_6f2f7850 213B/71·[ebp-0x1c]=7f＋30ada0）＝e0229「7f×6」join＋第 7 站 C7 形。
3. **进入通道**＝E8/E9 raw 全 .text 恰 0＋imm32 全节区恰 2 站全 operand 字段真引用（284b10 自引／284f90 级联站）＝通道注册驱动（284f90 同形）。
4. **发射/注册双路由拓扑**＝30eda0 53B/21 寻址三步与 30ed20 逐位同构→311ae0 12B/6＝[record+0x18]→jmp [vt+8]（发射宿主指针运行期装填承原样）；30ed20→3119c0→[record+4] slot2＝0x6f056af0＝R595③/R593① join。
5. **触发谱（静态）**＝CTestGameSetup slot3 链 case2 发射 7e→284f90/2848d0→级联注册 7f 双镜像→case3 发射 7f→284b10/284c60 一次性执行→case4 注销＋偏好旗写。

## 勘误候选（原文不回改·归属窗复核）

- e0213:86「FUN_6f30f9a0(*this+0x10)×4」——284b10 机读恰 1 站（入口尾自注销）；×4 与 2847f0 注销面板四连同数，疑叙述混裁。
- e0210:58「ESC 恢复 0x6f27df60」与 e0213:86「FUN_6f27df60 发暂停」两档措辞并存——本窗不裁，站级字节在 PIN。

## 未决项（沿留移交 R599 起）

①FUN_6f2f7850 213B 逐句（事件构造+30ada0 fire 通道·发射域窗）②284c60 own-body 逐句（镜像＋0x6f1ca740 差异站）③2848d0 561B 逐句（R527 沿留承原样·本窗仅 7f 级联站补钉）④发射宿主对象 [record+0x18] 运行期装填与 vt slot2 目标（他机/运行期承原样）⑤27df60 措辞裁定⑥R593/R597 沿留承原样。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0335_paneldeep_ev.py`：**20/20 SELF-CHECK ALL PASS**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `dedcd48fd59d665c6fc83efb707245fba860745f9c128621901184ac9e86e297`；探针 sha256 `49b99a4da2c003bb0f76e612b8a7b5bd9183e892f856a090268796d069d614d0`（28789B）；摘要 `evidence/summaries/e0335-paneldeep-ev.txt` 10197B 纯 LF。
- 生成期自检红如实＝builder 检查侧一笔（BOD 键型 int/hex 错位致 G1/G5 假红＝改 hex 键即绿）；机器读数零改动。
- PIN=builder `.local/battle-paneldeep-ev-r598/{recon1-3·build_probe→probe_template}` 自 Game.dll 机械读数注入零手抄。
- **全量未跑（多窗口令 2026-12-05）**：纯取证零码刀无 cargo 面；触及 docs/EVIDENCE.md 加跑 evidence_index_format（受保护 swap 跑法，读数见本记录补注）。

## 对账与账目

- 开工 fetch HEAD==origin/main==8996b50f4（menu R527 顶·与本面零交集）；00b048ecb 后落库两笔 {61073e85b render R255 核转·8996b50f4 menu R527}与本面零行为交集。台账末节现读 R597＝取 R598（「## R598」全库零占用）；件名谱 paneldeep 零占用；sentinel clean；盘面他窗在途件（loadingpump M＋??／sdbhost20 M／audio-hitcc M／pooldeep ??／locktail2 ??／q2sub 残留）零触碰零卷入；crates/ 零触碰。
- 账目＝docs/evidence/e0335.md（增补 PANELDEEP-EV 节·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R598 节·同款）＋docs/tracks/tr-battle.md（前沿 R598 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列·混合行尾档行级字节替换·CR 守恒·格长纪律断言）＋evidence/parsers/probe_e0335_paneldeep_ev.py＋evidence/summaries/e0335-paneldeep-ev.txt 两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）。

（evidence_index_format 读数补注：受保护 swap 跑法＝备份→swap→跑→恢复→sha256 对拍 IDENTICAL——`cargo test --workspace --test evidence_index_format` **6 passed 0 failed** finished in 0.01s；恢复后盘面 sha256 520034b65c383c68 与备份逐字节恒等。换基复跑两度同绿：4c27bf96d 与 254a836d4 基各 6 passed 0 failed。）

## 续跑令核转笔（2026-12-20）

- 调度续跑令「本窗已停轮，任务面未见落库提交」对账＝**调度快照陈旧**（同 AUDIO-REGCHAIN2 d7958d1d7／S55RETRIG 4c27bf96d／FLAPMODEL 88d42a67e 先例形）＝fetch 后 origin/main=2ea72b82a 包含本刀提交 **8d6d5c722**（`git merge-base --is-ancestor` 实证 ANCESTOR_YES）＝本窗任务面（R597 节沿留移交①＝0x6f284b10 级联 handler own-body＝启动面板下一级域窗·键 0x4009007f）已完整落库推远。
- 核验读数七面＝①battle 台账末节现读 **R598**（末节未前移）＋「## R598（2026-12-20）BATTLE-PANELDEEP-EV」节头在档＋调度检索句「R597 节沿留移交①就此闭合」在档＝②探针/摘要 origin/main 哈希 SAME {probe `49b99a4da2c003bb…`／summary `dedcd48fd59d665c…`}＝③docs/evidence/e0335.md 增补 PANELDEEP-EV 节在档＝④docs/EVIDENCE.md E-0335 行「；PANELDEEP-EV：284b10 own-body＋键 7f 通道谱（R598）」token 在档＝⑤docs/tracks/tr-battle.md 前沿 R598 行在档＝⑥本刀之后新落库四笔 {3cb30ea19（AUDIO-POOLDEEP audio 轮 99）／88d42a67e（FLAPMODEL 核转笔）／dc2b89210（DCSPECTRUM menu R529）／2ea72b82a（LOCKVT render R257）}全与本面零交集（battle 台账 8d6d5c722..origin/main diff 空＝零触碰零回滚）＝⑦盘面残留全为他窗在途件（sdbhost20 两 M／audio-hitcc M／render-sdbhost20 M／q2sub 残留）零触碰零卷入＝本窗零残留。
- **任务面完整闭合·零可做零行为收班**〔本笔＝核转笔·纯记录笔·零行为·零探针·零 crates·零共享档〕＝沿留移交（R599 起·按需域窗）六件承台账 R598 节移交行原样＝全量未跑〔多窗口令〕＝班中 fetch TLS transient 一次重试通＝检索锚：本笔按提交哈希（本提交）或任务记录「续跑令核转笔」节核落库＝提交后收班
