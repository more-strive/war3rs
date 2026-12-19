# BATTLE-CARRY17-EV 任务记录（2026-12-19）

## 身份与世系

- 本窗＝sess_a48cda1e（ZCode 派工体系窗·battle 线取证窗·opencode deepseek 后备通道）。任务书＝BATTLE-CARRY17-EV（battle 台账 R554 后·纯取证零码），调度基点 HEAD=29ec8f5c2（BATTLE-CARRY16-EV 落库点）。
- 班中停轮两次（调度续跑令两次重发）；本窗续跑期间完成侦察与 containment 全套读数，未及落笔探针/账目。
- 同面双派：BATTLE-CARRY18-EV（另派工窗·同任务书）先于本窗落库 **a672e110f＝台账 R555**，本任务面（R554 沿留⑤⑥＋M1 containment 937 站）由其全量闭合；另有 sess_7edfa96e 同任务书第三派前置停工零写入（通报笔 ee2f87d52 在档）。本窗按「范围已被并行窗消费」先例转对账收班。

## 目标与侦察完成面（本窗班中实际完成·零落库）

任务书两件在停轮前已出全套机器读数（工作件留 `.local/battle-carry17-ev/` 十一份·zb17/recon17·b/containment17/analysis17/slots17·b/libidx17/preterm17/ctx17/cbd_seq·零探针零摘要零账目；CARRY18 窗已收编独立重跑备验）：

1. **主面＝R554 沿留⑤**：五件二级 callee 机械重解（walk/真界/census/SEQ 全元组）＋M1 FUN_6f46f440 caller containment 937 站（双通道：既钉 extent 先验＋零先验 walk 归容，逐站 extent 区间包含＋指令边界核验）＋937 站宿主查库 join（单遍 HEAD 树索引 libidx17：9801 文件 395MB·def 形 9066 址/提及形 365886 址）。
2. **余力＝R554 沿留⑥**：D 三累加器 [0x6fbf1954/1958/195c] 全镜像 dword 场普查（5/5/7 处·全落 D FUN_6f8a58c0 与 CB FUN_6f8a5ab0 两体·含 [0x6fbb81d4] 基址寄存器读侧盲区排查）＋REL1 FUN_6f667a20／REL2 FUN_6f1c5010 own-body 与关系判定 ABI（含 REL3 FUN_6f1c4fe0 位成员测试链·FUN_6f1c3330/FUN_6f23de10/0x6f039860 查库 join）。

## 对账核转（本节为收班依据）

读 R555 节（a672e110f）逐项核对：任务书两件全部被其闭合（五件 SEQ 全转录·containment 937 站·三累加器普查·REL1/REL2 ABI·ChkP-1..8 查库勘正），沿留移交 R556 起均为订单名域窗/e0250 域窗/他机/按需域窗件，无本窗可取余项。机械核符三件：

1. 探针 `evidence/parsers/probe_battle_carry18_ev.py`（303620B）与摘要 `evidence/summaries/battle-carry18-ev.txt`（14683B 纯 LF·sha256 **4fe4f4d9cedc18a25b6fa5c16b87d1b72e2c2a22b6c134014374d85751f17d03**）在档，与 R555 节钉值四跑同哈希声明一致。
2. 台账 R555 节在档，末节现读 R555；`docs/tracks/tr-battle.md` 前沿 R555 置顶。
3. **独立复算互证 5/5 字节级全等**（本窗 recon17 extents×CARRY18 摘要 sha 前后缀）：CAL1 FUN_6f477ee0 199B/73 sha 728a579e…6927／CAL2 FUN_6f677d50 87B/23 sha 14288192…93bb／CAL3 FUN_6f6776c0 86B/32 sha a4170293…cc94／CAL4 FUN_6f62f7b0 95B/31 sha 7c5323b9…0aa6／CTOR FUN_6f045f20 85B/32 sha bb13e0a6…8335＝交接量级五件全对（交接 199B/73／87B/23／86B/32／95B/31／85B/32 零勘正）。
4. containment 大数互证：M1 937 站 E8 全数一致；AGREE 11／WALK-ONLY 926／DIFFER 0／NONE 0／unique hosts 669／join zero 82 全数一致；UNCONF+SEAM 7 站两宿主（0x6f5ddda0 cc6×2＋0x6f5e1b20 cc2×5）一致；M1 站表 sha 43b0ecb9…0b38 一致。

## 本窗独有附加读数（不另立面·供按需域窗沿用）

- 宿主前界终止形分类（798 宿主·preterm17）：ret 286／ret_imm16 417／jmp_rel32 43／jmp_rel8 3／jmp_indirect 7／前邻数据带（TABLE）4／seamless 形 37；NONE 0。唯一 jcc 越界宿主 0x6f46ffc0 之 `jne 0x6f044150` 判读为**条件尾调**（靶＝句柄解析原语 FUN_6f044150 入口·合法出边非伪宿主）。JT 停点宿主 9（hit_cc×6·bad_decode×3·均含间接 jmp＝区间包含最强判据已核）。
- zb17 助手对 zb16 的一处扩表：host_of2 候选并入规则补 `jmp_tail_seamless` 尾跳形（E9 尾跳后零垫直落 `56 8b f1` thunk 连排·原规则仅 ret 无缝形）＝CAL4 两站（0x6f610deb／0x6f6147db）宿主由 NONE 转 0x6f610de0／0x6f6147d0；CARRY18 的 zb18 即本 zb17 逐字节同规则换名（通报笔 ee2f87d52 勘正方向在档）。

## 证据 ID / 资源依赖

- 消费：R554 节沿留⑤⑥（29ec8f5c2）；既档 join＝e0250/e0263/e0318/e0333/e0340/e0278（CARRY15/16 摘要）；Game.dll sha256 e04d1716…0c3a（zb17 内置 P0 断言·动前实跑一致）。
- 产出：零（本窗零探针零摘要零账目零 crates·EVIDENCE.md 零触碰；工作件留 .local/battle-carry17-ev/ 不入仓）。本面证据归 **R555/a672e110f**（probe_battle_carry18_ev.py 3864/3864 四跑同哈希）。

## 未决项

无本窗未决。R555 沿留移交（R556 起按需域窗）以台账节为准。

## 验证结果

- 对账核符：R555 节现读＋探针/摘要哈希复算＋互证 5/5 全等（见上）＋台账末节/tr-battle 前沿现读。
- 本窗零行为改动：仓库唯一新增＝本任务记录；crates/ 零触碰；他窗在途件（RENDER-SDBHOST20 probe/摘要 M 状态两件＝render 域在途）零触碰零卷入。
- 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。全量未跑（多窗口令·纯对账收班无 cargo 面）。
