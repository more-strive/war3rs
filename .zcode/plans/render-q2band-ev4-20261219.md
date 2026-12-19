# 任务记录：RENDER-Q2BAND-EV4（render 台账 R239·纯取证零码取证窗）

## 目标
消费 render 台账 R238 节「沿留移交」五件中的静态取证三件（①SEH 群七亚形逐形语义②hit_cc 两体尾判定③0x6f7947a0/0x6f7bc360 深层）；④三桩 ObjectChance/'.H' 域业务名（运行期/谱域窗）与⑤'.G'/'.I' 运行期他机＝归域窗/他机，承原样不派。零 War3.exe 启动/attach、零 REA job、零视觉判读、零 crates 触碰。

## 证据 ID 与资源依赖
- 基档＝docs/evidence/e0291.md（取证注记九 R237/注记十 R238 既档 PIN：seh13 逐体 seq_head、cb_78d7e0/cb_7a74d0 own-body、none_hosts hit_cc 两体）。
- 既档 join＝e0341（FUN_6f771ab4 eh ctor 迭代器注册/FUN_6f77121f atexit 族/FUN_6f1571f0+0x6f157100 通用 dtor/ctor 对/FUN_6f1571e0 销毁原语/FUN_6f018e60＝TRefInstanceIdTable<Net::NetPlayer,8> ctor/FUN_6f018f20＝锁对象 ctx+0x20 域）、R238 ③（EnterCS 0x6f1577e0/LeaveCS 0x6f158440 CS 对）、R237 ④（1B 裸 ret 占位体形）、e0274（刷新序接绘制序承载）。
- 目标二进制＝testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（动前实跑一致，探针 S0）。
- 通道＝零桥 capstone＋PE 直读（evidence/parsers/probe_e0324_doodad_audio_static.py 基建 load_pe/va2off）。

## 实现范围（三件全闭合）
1. **①SEH 群 13 体逐体语义**：逐体机读字段全表（回调靶/计数 flag1==flag2/elemsz 0xc×2/slot 三元组/init10/seh 入口/state 旗 [1,0,0xffffffff]/尾 call 0x6f1571e0）；十回调三通道普查（E8 全零/E9 恰 0x6f7a7590 一站＝0x6f938623 unwind 转发 thunk/dw 三站类）；**勘正候选＝R238 七 sha 组中 123B flag=1 三体（540/880+930/be0）结构同构被滑窗掩码拆三形**（mov [ebp-0x10],imm32 k 窗 straddle 泄漏·机读 diff {35}/{36}/{35,36} 与窗口并集预测双锁）＝语义亚形实 5；**13/13 init 孪生双向对拍全中＝MSVC 动态析构整链机读闭环**（init 体→atexit 0x6f77121f→SEH 拆卸体→eh dtor 迭代器×2→元素 dtor→0x6f1571e0 终拆）＋孪生/构造器 13 行全表＋e0341 join。
2. **②hit_cc 两体尾判定（勘正候选）**：0x6f144440（197B/65）/0x6f144e00（37B/13）真界闭合＝hit_cc 系 walk 伪影（E9 尾出靶 0x6f158440 计入 jmax→ret 判非真尾→线性撞 cc 墙）；修正 walk（jmax 摒 jmp）两体同界 ret_cc11；A 双 E9 尾出＋早退 ret＋cc 墙 11B 后 1B 裸 ret 占位体@0x6f144510；B 单 E9 尾出＋早退 ret＋cc 墙 11B 后无缝邻体序言@0x6f144e30；内部 jcc 全在真界。
3. **③0x6f7947a0/0x6f7bc360 深层**：67B/27 条 ret_cc13 双孪生体（hex 流逐字节恒等·delta 0x27bc0·相对渲染行恰 5）＝挂起释放链冲刷原语 27 条 SEQ 全钉；三通道普查 E8 恰 1（各自回调体首站）·E9/DW 全零＝SEH 群回调私有助写定谳；环终止性承 [edi+8] 外部再置＝静态未决（不臆断）。

## 未决项（沿留移交 R240 起·按需域窗）
①八回调 own-body（0x6f7a7590/0x6f7a7610/0x6f83de80/0x6f858bf0/0x6f858cb0/0x6f86cfe0/0x6f86d020/0x6f8789b0）；②hit_cc 两体上游 caller 谱（声域停播/注销链域窗）；③0x6f157040/0x6f157100/0x6f1571f0/0x6f1571e0 四原语 own-body（0x6f15 域窗）；④880/930 双 init 孪生重复注册语义（静态域窗）；⑤'.G'/'.I' 运行期他机（承原样续交）。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_q2band7_ev.py：`--write` 双跑＋`--check` 复跑三跑同哈希 sha256 2913c1e4c77fa65e81764468cba7f2af8d463fbc8eb3bd8af0c93aeef7334ca1；TOTAL 354 PASS 354 FAIL 0；摘要 evidence/summaries/render-q2band7-ev.txt 3729B 纯 LF；探针 sha256 84f6d7430d22402d527fb802edf7db650080b68d5cec8e4234c279de48df3622·33939B；PIN 表=builder gen_probe7.py 机械注入零手抄。
- cargo test --test evidence_index_format：落库后补跑读数（见下节）。
- 全量未跑〔多窗口令〕。
- 生成期自检红两笔全自身面：123B 体 seh→cb 间寄存器推送实 3 枚（eax/ecx/eax）固定偏移错位＝改寄存器跳过式定位；E4 叙述 delta 0x27c0 与机读 0x27bc0 不符＋E1 state 旗叙述 [-1,1,0,-1] 与机读 [1,0,0xffffffff] 不符＝机器读数为准改叙述零钉值改动。

## 对账
开工 fetch 后 HEAD==origin/main==572c9fc6d（前身 R238 收班点）；落库前基点前移三笔全零交集 {0a504ab9d（MENU-MAPLIST7-EV menu R509）＋885bea5e0（BATTLE-CINEWIRE-EV5 battle R575）＋9ba619939（menu 任务记录补录 docs）＝EVIDENCE 行变更 {E-0328/E-0273} 与本窗 E-0291 行行级不相交＝四 blob 全部自 9ba619939 HEAD 真身重建·显式 --base}；台账末节现读第238轮；第239轮 pickaxe 全库零命中；「取证注记十一」e0291 零命中＝面 virgin；前身窗 sess_ab0b784e 现读 idle＝已收班形态零撞车；盘面他窗在途件（sdbhost20 两 M）零触碰零卷入；sentinel clean。

## 账目
docs/evidence/e0291.md（取证注记十一）＋.zcode/plans/worldrender-parity-ledger.md（R239 节）＋docs/tracks/tr-render.md（前沿 R239 置顶＋可写刀新行「q2 带农场静态拆卸链还原」）＋docs/EVIDENCE.md（E-0291 行增补列尾加 token＋早段瘦身迁详情档）＋probe/summary 两新件＋本记录。工作件留 .local/render-q2band-ev4-r238/（recon1-4/gen_probe7/template7/land1/blobs239）不入仓。
