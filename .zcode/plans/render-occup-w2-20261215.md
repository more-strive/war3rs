# 任务记录：RENDER-OCCUP-W2 能力域路由面取证窗（2026-12-15）

## 目标
消费 render 台账第 103 轮（RENDER-COCCUP-W，5453e7e6 主笔＋4f7b148c 续轮）沿留移交三件：
①FUN_6f56fba0／FUN_6f570480 归属类定谳；②FUN_6f46f440 缺省臂／'Acar' 键业务字段语义；
③FUN_6f30e9a0／[[eax+0x3bc]+0xb4] vt+0x10 形态。纯取证零码，桥冷走零桥 capstone 通道。

## 开工核验
- 前窗 sess_a6d0b8cb 状态＝idle（updatedAt 02:07Z＝10:07 收班）＝接棒成立；无限循环窗 sess_cfac047c 不在列（已卸出，R384/R385 已入库）。
- HEAD＝b0c3cbef；引用提交 5453e7e6／4f7b148c／7b1441ef 全部可见。
- REA 桥：驱动未运行、Ghidra 冷（队列 7）→按任务书走零桥通道，未投 REA job。
- Game.dll sha256＝e04d1716…7b09d0c3a 核符（探针自检）。

## 证据 ID 与依赖
- 消费（引用不重证）：e0264 增补七 D3／增补八＋续轮追记；e0310-e0309-e0308-e0247-closure.txt §0x6f46f440（缺省臂 300B 全形）；e0250e-cells-dispatch:188（FUN_6f044150 语义）；e0333:496/554/675（'PnUA' 缺省臂、链域）；e0262:312（[CGameUI+0x3bc]=CWorldFrameWar3）；e0259:228（FUN_6f34f3a0(1) 取世界链）；e0102:13（FUN_6f04efb0 表索引解析器）。
- 新取证：e0264 增补九（本窗）；探针 evidence/parsers/probe_render_occup_w2_owner.py 11/11 PASS，--write/--check 双跑同哈希 be2ffdd9…ccbd96d；摘要 evidence/summaries/render-occup-w2-owner.txt；五体反汇编全文 .local/render-occup-w2/ 留盘不入仓。

## 实现范围（纯取证零码）
1. ①归属定谳：FUN_6f56fba0（261B ret 8）/FUN_6f570480（287B ret 4）零自有 vtable＝CAbility 载货能力实例域共享被调体（this＝单位能力链 'Acar' 检索实例，FUN_6f4c8fa0 站 0x6f4c8fe5 `mov ecx,eax` 字节定谳）；直接被调方十类 COL/TD 全解码（五货运 vt+0x314／五复活族 vt+0x438／Cannibalize vt+0x3f0+0x400／RaiseDead 族 vt+0x3f0+0x400／BerserkerRage·CargoDrop·CargoDropInstant vt+0x3c0·vt+0x418）。
2. ②FUN_6f56feb0 订单带体全形（734B ret 0xc，'Adro'(0x4164726f) 查键，尾门 arg2==0∧[+0x74]==0→隐桩 0x6f5873c0＝COccupUI 解绑）；slot28 'Acar' 调用形逐句（(1,1,0,1) 裸 ret 栈参共享→旗序 [ebp+0xc]=1 别名回退／[ebp+0x10]=0 vt+0x1c 虚 id 比对／[ebp+0x14]=[ebp+0x18]=1 双门全开）；缺省臂全形与 e0310 摘要对拍一致。
3. ③FUN_6f30e9a0 30B/9 条全形（FUN_6f04efb0(0xd)→[+0x10]→[+8]→cmp [x+0x610],1 sete；极性 R5 沿留维持）；slot28 [[eax+0x3bc]+0xb4] vt+0x10 真形＝CWorldFrameWar3 内嵌 MI 子对象 +0xb4（副表 0x6f98ddb8＝主表 57 槽后 COL 0x6fa86c34，offset 域=0xb4 自证；9 槽；vt+0x10＝副表槽 4，thiscall(&out)）。

## 归属裁定
COccupUI 触发链上游面＝render 台账第 103 轮沿留移交承载→落位 render 台账第 106 轮＋e0264 增补九。
业务域注记＝CAbility 载货/亡者系 slot 共享体网络（对局线能力域）；查库 6f56fba0/6f570480 仅命中
e0264＋render 摘要，无对局台账承载笔，故不迁对局台账。

## 未决项（沿留，R107 起）
①CWorldFrameWar3 +0xb4 副基类名（COL CD 域 0x6fa86bec 解码）与 9 槽副表逐槽体；②FUN_6f56feb0
中段查询臂 vt+0x348/0x3cc/0x3d0 三槽语义（'Adro' 能力域）；③FUN_6f043700 键 0xd01c1 消费方；
④FUN_6f30e9a0 +0x610 极性（R5 维持，E-0213/E-0231 域）；⑤增补八沿留②（占用进度数值源）维持。

## 验证结果（多窗口令：定向面＋同域；全量未跑）
- 探针自检：PASS 11 FAIL 0；--write 后 --check SAME-HASH；摘要 sha256＝be2ffdd92a299259e9efd9a1ce64b6b8ecfb5e3b6c4849bb2cd747b10ccbd96d。
- 纯取证零码刀＝零 cargo 面；全量未跑〔多窗口令〕。
- 红线遵守：零 War3.exe 启动/attach/运行期探针；零视觉判读；EVIDENCE.md/TRACKS.md 索引 token 零触碰；menu 台账零触碰；他窗在途 M 五件（battle 台账/worldrender 台账盘面/e0223/e0333/tr-battle）零触碰零卷入（台账增量自 HEAD blob BLOBFILE 重造）。

## 账目
docs/evidence/e0264.md（增补九）＋.zcode/plans/worldrender-parity-ledger.md（R106 追记行，BLOBFILE 自
HEAD blob）＋docs/tracks/tr-render.md（前沿行第 106 轮置顶·第 103 轮降前序）＋本记录＋探针/摘要两件入 evidence/。
