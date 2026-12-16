# RENDER-MTX4-EV 任务记录（2026-12-16·render 线 worldrender 台账第 126 轮·纯取证零码）

## 目标

接棒 RENDER-MTX3-EV（sess_a4431c20·R123 已收班），消费 worldrender 台账第 123 轮沿留③④（e0302 域件）：

- ③ slot1 子对象 vt 0x6f96476c「全 16 槽函数族」与 +0xc0 运行期间接写方（寄存器间接深链·按需）。
- ④ FUN_6f7841e0/FUN_6f785920 拷贝编排两体与 0x6f7884xx/0x6f7889xx dtor 侧对称四体（按需）。

## 证据 ID 与资源/REA 依赖

- 零新 raw 零新 E-ID 零 REA job（全程零桥 capstone 通道；REA 桥态未核未触）。
- 查库命中即引：E-0302 第 119 轮事实㊵–㊹、第 121 轮落定一–三、第 123 轮事实㊺–㊼；E-0231 RTTI 名（TManaged\<C3Vector\> vft=0x6f96476c）；E-0295r CCamera 九轨；E-0313 记录 vt 槽表与快照 12B；E-0313d fxenv vt 前槽 head 钉。
- 基准哈希双符：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（探针逐跑断言）。

## 定谳面（详见 docs/evidence/e0302.md 本窗增补节·事实㊽–㊿＋事实 51–52）

1. **事实㊽** vt 0x6f96476c＝TManaged\<C3Vector\>（COL 0x6fa7427c）函数槽界 4；0x6f96477c 起＝TManaged\<C33Matrix\> vt（COL 0x6fa742c8·slot4 uber+0xec 矩阵块）；0x6f964790＝TManaged\<CImVector\> COL（slot5）。勘误候选一成立＝第 119 轮「slot1 前 6 槽」跨两类型并读（0x6fa742c8＝次 vt COL、0x6f181bd0＝C33Matrix f0）；沿留③「全 16 槽」预估不成立。
2. **事实㊾** TManaged\<X\> 四虚函数语义全图（两类型 8 体全转录）：f0 Detach（[esi]=vt 0x6f964634 降级＋链摘除＋arg&1 门＋0x6f950b70 释放）；f1 Notify+commit（快照压栈→call edi→call [eax+0xc]→and 0xfb）；f2 Notify 无提交；f3 SetIfChanged（ucomiss 3/9 分量＋or byte [ecx+0xd],8 脏旗）。
3. **事实㊿** 快照写方真身＝f3 族：向量版两站 {0x6f184d16 movq [ecx+0x1c], 0x6f184d22 mov [ecx+0x24]}→uber+0xc0；矩阵版三站 {0x6f184cc0/0x6f184cca movdqu, 0x6f184cd6 mov}→uber+0x108。勘误候选二成立（第 119 轮「vt 族抽查 0」漏 movq/movdqu 形）；候选三成立（「+0x108 恒单位阵·覆写方字节级不存在」被推翻＝SetIfChanged 通道存在，运行期触发归他机；ctor 十二站初值面维持）。
4. **事实 51** FUN_6f7841e0＝拷贝体 thiscall 薄包装 10 条（零引用双通道）；FUN_6f785920＝实例工厂 188 条全形（双池 0x6fbee600/0x6fbee628＋九带计数求和＋索引表 [i]=i＋FUN_6f788b20 双容器拷贝）。勘误候选四成立＝站 0x6f785b67 宿主＝FUN_6f785b30 克隆工厂 64 条（非 FUN_6f785920·端点 0x6f785b2f）；候选五成立＝0x6f7781c0（CAnim::Reset）站 0x6f785bd4 ∈ 克隆工厂（在档 L28 语义段归属精化）。
5. **事实 52** 「dtor 侧对称四体」预估勘正＝带容器 {+0 基/+4 计数} resize/assign 封装两族 26 体（封装族 13 体·分配器序列与拷贝体九带段 12 分配器全对称；薄壳族 13 体）；enc410 E8 caller 恰 2 站 {0x6f783f0e∈FUN_6f783f00, 0x6f78436a∈FUN_6f784350}；enc480/thin920/thina60 零引用双通道。

## 实现范围

- 纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件（audio/battle/menu 台账与 e0213 码面）零触碰。
- 登记面：docs/evidence/e0302.md 增补节（BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）；.zcode/plans/worldrender-parity-ledger.md 第 126 轮节（同口径）；docs/tracks/tr-render.md 前沿行第 126 轮置顶·第 125 轮降前序（同口径）；evidence/parsers/probe_render_mtx4_ev.py 与 evidence/summaries/render-mtx4-ev.txt 两新件；本任务记录新件。
- 工作件 .local/render-mtx4-ev/（recon1–5 侦察脚本与输出、三份 blob 构造件）留盘不入仓。

## 未决项（沿留移交·第 127 轮起）

① f0 降级 vt 0x6f964634 类型身份（TManaged 内部基 COL/CHD 判读·按需）；② f1/f2 cbfn（[esi+0x10]）运行期实参值谱与 uber 侧 f1/f2/f3 虚调站面（运行期/谱按需）；③ +0xc0/+0x108 SetIfChanged 通道运行期触发面＝他机；④ FUN_6f783f00（12 条薄体）业务语境与 0x6f788210/0x6f788270 遍历体 caller 面（按需）；⑤ 第 123 轮沿留相机/附件带基址他读者通道原样接转（记录可达性旁路·按需）。

## 验证结果（实际输出）

```
python -I evidence/parsers/probe_render_mtx4_ev.py --write
WROTE D:\code\GameCode\war3rs\evidence\summaries\render-mtx4-ev.txt
PASS 176/176
summary sha256 06a725d5f9dfe46737470c3d34be4a339abf0839f4ada03c2b6b4feedd5147d1

python -I evidence/parsers/probe_render_mtx4_ev.py --check   （两跑）
PASS 177/177
summary sha256 06a725d5f9dfe46737470c3d34be4a339abf0839f4ada03c2b6b4feedd5147d1
```

--write 口径 176/--check 口径 177（多一枚 summary_hash 检）双跑同哈希。自检红两轮全自身脚本缺陷（SECS 五元组解包笔误、WANT 列表 and 表达式残留、⓪ 编码笔误），钉值零错（全来自侦察真字节转录）。纯取证零码无 cargo 面；全量未跑（多窗口令）。

## 开工对账与避让

- fetch 后 HEAD `ae8e5742`＝origin/main 同点（班中 PREFS-ERRARCH-EV R436 先落·menu 台账与本窗面零交集）；台账末节现读第 125 轮＝取号 R126 零撞号。
- 前身 RENDER-MTX3-EV（sess_a4431c20）idle 已收班无复活撞车；RENDER-TAIL4-EV（sess_8b0ea301）idle 已落 R125；同批 AUDIO-R1BIND-EV/BATTLE-PWIRE-W/PREFS-ERRARCH-EV 各异台账零触碰。
- 盘面 M 八件：worldrender 三件（ledger/e0264/tr-render）＝已落库窗陈旧工作树形（diff 全为删除已落库内容·零触碰·读档走 HEAD blob）；audio 两件＋e0281 探针未跟踪件＝AUDIO-R1BIND-EV 在途；crates 三件＝BATTLE-PWIRE-W 在途。
