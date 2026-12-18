# 任务记录：BATTLE-FLAG1-EV（2026-12-18 续棒·battle 台账 R540·纯取证零码）

## 目标（面路由）

R539 沿留移交①顺延第一未闭件＝R538①「可选旗 bit1 静态供给面」＋R538②「CAbility+0x20 bit1 语义名」
（R529 边界沿留·e0278:1524 边界行在档）。R538③「订单记录 {+0x24,+0x28} 语义分层」留沿留移交
（e0250:39 SOrder 字段表既档 join 已厚：+0x24=当前订单 id/+0x28=配对掩码·GetUnitCurrentOrder=[rec+0x24]）。

## 对账与取号

- fetch：HEAD=fd342e37（MENU-DLGBTN-EV＝menu R475·glue 域·与 battle 零交集）；battle 台账真身末节
  现读 R539（本窗上棒）零占＝取 **R540**。
- 本面消费核＝R539 沿留④「R537 沿留①–⑧承原样」+R538①② 在档未闭＝零消费，续做合法。

## 证据 ID 与查库先行

- 消费既档：E-0278（R529 定谳①⑤/R531 定谳①③三站 containment/R533 guard/R535/R537 ctor·e0278:1524
  边界行）；e0328:559-561（单位域写方/极性/置位向量/初值四闭）；e0250:34-113 事实A（订单下发链＋SOrder
  字段表＋e0250:895 +0x1dc/1e0 写站表）；e0253:87/157（RecycleGuardPosition→FUN_6f892d20 门形）；
  e0278:121-122/297-299（FUN_6f892d20 七条真体·既档）；e0256:566/1587-1588（0x6f3e4860 UI 收尾＋
  vt+0xc4/c8 base↔self 映射）；e0264:520/624（'Adro' 装载体 0x6f3e4860 调用语境）；R537（ctor callee 面
  上棒闭合）。
- 零新 REA job／零新 E-ID／零 War3.exe 启动/attach／零运行期探针／零视觉判读／零 unicorn/执行台。

## 实现范围（纯取证零码）

- 探针 evidence/parsers/probe_battle_flag1_ev.py **101/101 SELF-CHECK PASS**：
  - S1 FUN_6f6608c0 六站 flag 表全闭：E8 恰 6 {0x6f65c562,0x6f6780d9,0x6f67ba7b,0x6f88e1e2,0x6f892d2c,
    0x6f8a1cfb}/E9 恰 0；字节钉 6a 00×5＋6a 01×1（push 偏移逐站机器读数·非恒 station-5）；宿主包含
    复钉六站全过（三站 R531 既档 extents 全对合）；**0x6f892d20 E9 尾跳真界裁定 [0x6f892d20,0x6f892d39)
    9 条**（既档「7 条」记法勘正候选·机器读数为准）；创建链站语境复钉（or [esi+0x5c],4→push 1）。
  - S2 装载期面：CSelectable ctor FUN_6f6324f0 站 0x6f632547 mov [edi+0x20],0 复钉（e0328:560 既档）；
    **FUN_6f66c930 真界勘正 [0x6f66c930,0x6f66db18) 1341 条**（侦察窗 4096 截断假读数 1221 条自纠·
    既档「622 行」记法差登记）；真界内 [x+0x20] 写站恰 3＝{bit13 or 0x2000, bit12 and~0x1000, bit12
    or 0x1000}＝**无 bit1 写＝既档结论维持·「恰 1 站」站数勘正登记**；CUnit ctor FUN_6f643580
    [0x6f643580,0x6f643bd1) 197 条含句柄对站。
  - S3 0x3e9/0x3ee 基类带四体新钉：0x6f3e9f60 12B/3 条清位→[vt+0xc4] 转发 thunk；0x6f3ee380 12B/3 条
    置位→[vt+0xc8] 转发 thunk；**0x6f3e9fa0 84B/32 条回补体**（[vt+0xcc] null 门→[+0x3c]+=arg→旧≤0∧
    新>0 转变门→and ~2 清位→[vt+0xc4] 通知→0x6f3e4860 UI 收尾既档 join）；**0x6f3ee3c0 102B/37 条耗减
    体**（[+0x40]/[+0x3c]-=arg→旧>0∧新≤0 转变门→[vt+0xe4]→owner [+0x5c]&4 门→or 2 置位）；0x6f3ee2a0
    真尾 0x6f3ee370（SEH 体 ret）＝**byte 普查伪宿主勘正**（0x6f3ee380 原 host 0x6f3ee2a0 系 walk 跨
    jmp 终止邻体伪影·真宿主=thunk 本体·记忆 173 形再证）。
  - S4 vt+0xc4/c8 通知链全闭：FUN_6f67bbd0/FUN_6f67b550 各 15B/5 条 thunk（add ecx,0x164→jmp）→
    0x6f03f6b0 41B/16 条（{+8,+0xc} 对→FUN_6f037350→FUN_6f11d950）/0x6f03f4d0 28B/10 条（→FUN_6f11d760）；
    cc 邻接体真界声明（0x6f67bbe0 bit12 setter 10 条/0x6f67b560 'lga+' 门 {+0x2c,+0x30} 装载体 29 条）。
  - S5 普查分类：读者形恰 86（SelectUnit tst8 在册·域带分布登记·逐站对象归属沿留）；写者形恰 30＝
    单位域三同形体完备性复钉（e0328 写方集）＋player 域既档＋能力记录域新钉六站；盲区声明（disp32/
    mov-装载后 test/bt/[esp,ebp] 形）。
- 定谳：①R538①静态供给面收口（单位域写者集完备＋装载期零＝静态可证供给零·真供给运行期沿留归他机）
  ②R538② bit1 语义名机制级定谳＝**计数耗尽可用性旗**（+0x3c/+0x40 计数对翻转门＋owner bit2 门＋
  生命周期清位通道＋[vt+0xc4/c8] 通知协议；业务名终裁＝能力数据域窗按需沿留·两读法并存如实登记）。

## 未决项（沿留移交 R541 起）

- ①R538③订单记录 {+0x24,+0x28} 语义分层（e0250:39 SOrder 字段表既档 join＋FUN_6f680620 终止门
  (rec+0x28&rec+0x24)==0xffffffff 既档·写方普查未做＝本刀沿留）②R539 沿留②–③承原样（R537②–⑧/
  新增按需 SUB 槽组语义与两宿主业务名）③bit1 读者候选带 7 站（0x6f66a884/0x6f67c84d/0x6f69b8ac+de/
  0x6f69ed36/0x6f69f43b/0x6f6b3634/0x6f6bba91）逐站对象归属＝语义读者面域窗按需 ④bit1 业务名终裁
  （冷却/充能/队列空分层）＝能力数据域窗按需。
- 无可独立落码面＝不挂新「可写刀」（机制面收口·消费接口已登记）。

## 验证结果

- probe_battle_flag1_ev.py：首跑 88/101（push 偏移假读＋thunk 走查穿 jmp＋FUN_6f66c930 侦察窗截断
  假读数＋KASET 笔误）→ 96/101 → **101/101 PASS**（自检红笔全自身面机器读数为准修正＝stop_jmp 语义
  补全含间接 jmp／FUN_6f66c930 真界长窗重钉 1341 条）。
- 摘要 evidence/summaries/battle-flag1-ev.txt 9461B 纯 LF＝--write 双跑＋--check 复跑同哈希
  sha256 0b08049037fb63a9a074db95a5e7e5f8ab32c2ee0cb67637baa96776678c36db（--check SAME）。
- 纯取证零码＝cargo 门不适用＝evidence_index_format 不适用。**全量未跑（多窗口令）**。

## 追记：续跑令假阳性消化（2026-12-18 收班后）

调度续跑令重发「任务面未见落库提交」＝快照冻结于落库前（记忆在档假阳性形态）。三确认自查全过＝
①38f61251 ∈ origin/main（fetch 后 origin/main 已前移 2b07972d）②battle 台账真身（origin/main blob）
末节＝R540 本节且「R538①②就此闭合」句在档 ③tr-battle 前沿行首行＝R540 本刀行。班后新头两笔
（9293d9a5 RENDER-SDBHOST R199/2b07972d RENDER-SDB2B R200）＝render 线·本面零消费＝**零行为收班**
（不重做已完成步骤·本追记为本窗唯一新增笔）。
