# 任务记录：ABILITY-TAIL-EV（glue·menu 台账 R417·2026-12-16）

## 目标

消费 menu 台账 R416 沿留移交第③④⑤件（ABILITY-HOST-NAMES-EV 前棒窗移交）：

- ③ 七协作体业务名（逐体体级：序言字节、extent、被调面、返回语义）＝0x6f654740 / 0x6f3ede60 / 0x6f3f6920 / 0x6f3f7410 / 0x6f483a10 / 0x6f46e090 / 0x6f3cdc00
- ④ 0x6f573d60 第三工厂族 COL 与 0x6f555200 类名（RTTI COL 定谳）
- ⑤ 0x6f511f20 / 0x6f511f30（常量 0x42424152 / 0x42707276）四CC读法与用途

R416 沿留①（0x6f661060 十一栈参·battle 域）与②（slot47 句柄对·运行期他机）＝本窗不取，照录接转。

## 身份与开工对账

- 仓库 D:\code\GameCode\war3rs 分支 main；调度基点 81d5ae21，现读 HEAD **d53d6c90**（TIMER-CLAMP-W R397 班中先落＝正常推进，非冲突）。
- 前棒窗 sess_bcf4c932（ABILITY-HOST-NAMES-EV）ListSessions＋ReadSession 现态＝idle 已收班（93fa77ee 在库），沿留已入台账 R416 节，零撞车。
- 近 36h 任务面（ABILITY-TAIL／七协作体地址）grep git log 零他窗命中＝未被消费。
- 取号：menu 台账 HEAD blob 真末节现读 R416 → 本窗 R417（TEAMSETUP-BIND-W 同台账在途，未先落库；若提交时撞号按先落库保号、后到让号处置——提交前现读复核）。
- 基准哈希：Game.dll `e04d1716603c075e…`（探针内断言双跑核符）；War3.exe 零触碰。
- REA 桥开工自核＝冷（驱动未运行·队列 16）＝零桥 capstone 通道全程，零 REA job。

## 证据 ID 与依赖

- 消费：E-0169 增补九（R416 两体业务名·本窗落增补十）／E-0309 三列取值体（0x6f3f7410 DataA 全语义 join）／E-0310 字段表（0x3f6920 Area join）／E-0335 订单受理门称谓与 0xdd 折返语义（0x6f654740 join）／E-0245 §33 AGILE 借出链六站（0x6f483a10 同型 join）／e0264 CAbilityCargoDrop slot3（④ join）／R415 slot2=0x6f056af0（④ join）／e0278 CripplePlayer（⑤ 勘误候选对象）。
- 资源：testdata\WarcraftIIIFrozenThrone\Game.dll（只读 capstone 反汇编）。
- REA 依赖：无（零 job·零桥通道）。

## 定谳概要

1. ③-1 0x6f3f7410＝AbilityDataLevel DataA 取值体，extent [0x6f3f7410,0x6f3f7469) 89B，门链（idx<0 js／[esi+0x54] 惰性 0x6f68edf0／容器+0x2c／[eax+0x50] jbe）→命中 `[容器+0x54+idx*0x68+0x20]` ret 8／默认支 `[0x6fbb81d4]`。
2. ③-2 0x6f3f6920＝Area 取值体，同形 89B，命中支列偏移 **+0x18**（e0310 字段表字节级互证）。
3. ③-3 0x6f654740＝订单受理门体级，119B `thiscall(ecx=单位;arg1,arg2) ret 8`·62 callers：前门二站（0x6f6547c0/0x6f654890）任一非零即拒→掩码链（[esi+0x1dc]/[esi+0x1e0] 与 [esi+0x24]/[esi+0x28]）→0x6f044150 解引用→vt slot155 查询→全零票返 0＝受理（e0335 语义闭合）。
4. ③-4 0x6f3ede60＝vt slot167 取件透传薄壳（35B ret 8·0x6f6ba730 尾调·8 callers 含 AOE 扫圆 fn）。
5. ③-5 0x6f46e090＝二段转发薄壳（23B ret 4·0x6f46dd80＋0x6f50fe30·236 callers·Spell Shield caller 站）。
6. ③-6 0x6f483a10＝**'BPSE' 键 AGILE 借出链**（196B·E-0245 §33 六站同链逐站对上）＝「替身」称谓体级精化＝借出缺省记录非就地构造。
7. ③-7 0x6f3cdc00＝就地构造（309B·234 callers·slot47 站 join 维持）。
8. ④ **0x6f573d60＝CAbilityCargoDrop 工厂**（104B·零 E8 caller＝表项驱动·分配 0x6f57c520→tag 0x6fba1014→0x6f04d150→基构造）；**0x6f555200＝CAbilityCargoDrop ctor**（295B·主 vtable 0x6fa1365c→COL `.?AVCAbilityCargoDrop@@`·FloatMini 副表 ×6·CAgentTimer plain vtable +0x154/+0x168 货运基继承链互证·slot3=0x6f587430）。
9. ⑤ **0x6f511f20/0x6f511f30＝'BBAR'（0x42424152）/'Bprv'（0x42707276）四CC键常量体**（各 6B `mov eax,imm32; ret`）；用途四形＝①push eax GetOrAdd 键②mov edx→0x6f038b20 借出键③call [edx+0x1c] 记录 slot7 带键查询④push 名串＋mov ecx 4CC tag 带名查询；**勘误候选**＝e0278 CripplePlayer「+FUN_6f511f30（视野恢复）」称谓错位（本体仅返键·效果在 caller FUN_6f241240 flag==0 分支）。

## 未决项（沿留 R418 起）

①0x6f6ba730／0x6f46dd80／0x6f50fe30 三协作体业务名与体级；②0x6f6547c0/0x6f654890 前门两体体级（e0335 沿留「订单受理门内层」接转）；③0x6f576fc8（CAbilityCargoDrop ctor 第二 caller）构造链语境；④三工厂（0x6f573c40/0x6f573cd0/0x6f573d60）引用宿主（零 E8 零 .text imm＝表项驱动·表基沿留）；⑤'BBAR' 族伴随键 0x42xxxxxx 批量（AvH/BTLF/BEme/Bmil/Bphx/Bply/Bpos 等）业务名与 0x6fbe7exx 串址内容；⑥R416 沿留①②原样接转（0x6f661060 十一栈参·slot47 句柄对运行期他机）＋R415 沿留①–⑥·R414 沿留④⑤·R413 沿留⑤·FUN_6f280690 逐支照录。

## 实现范围

纯取证零码：crates/ 零触碰。产物＝探针 evidence/parsers/probe_ability_tail_ev.py＋摘要 evidence/summaries/ability-tail-ev.txt＋e0169.md 增补十（BLOBFILE·显式 --base）＋menu-parity-ledger.md R417 节（同口径）＋tr-glue.md 前沿行 R417 插入（BLOBFILE）＋本任务记录。EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_ability_tail_ev.py` → **TOTAL 70 checks, 70 PASS, 0 FAIL**（自检红三轮 14 笔全自身钉值缺陷：prologue 断言字节数不齐 ×5／imm32 读位 ×2／hex 列表排序序 ×1／mov edx,imm32 误写读内存形 ×1／Area 缺省支位置猜错 ×1／mask 链与 area-offset 字节数 ×2 等，逐笔对真字节修正）。
- `python -I evidence/parsers/probe_ability_tail_ev.py --write` → WROTE evidence\summaries\ability-tail-ev.txt sha256 `2bda28876d0f9bdc4917b3d5c6a370cc4ca5316aba5f12b558980e1702399d7a`
- `python -I evidence/parsers/probe_ability_tail_ev.py --check` → CHECK OK 同哈希（双跑同哈希 ✓）。
- cargo 面：不适用（纯取证零 crates）；全量未跑〔多窗口令〕。
