# RENDER-LOCKDEEP2-EV 任务记录（render 台账 R252·纯取证零码·本会话续棒一·2026-12-20）

## 目标
R251 节沿留移交①③兑现（租约锁面域窗续·Os 对象池纵深）：
①0x6f1585a0/0x6f1580a0 两 callee own-body 深读（R251 带界 14B/3＋252B/73）；③0x6f1570e0/0x6f05c5c0 两微包装调用方归属。
不取（承原样）：沿留②（'Engine %x' 勘正候选裁定归 EvtSched 域窗）④（运行期收窄后余量）⑤⑥（域窗按需）⑦（他机）。

## 证据 ID 与资源/REA 依赖
- 本档新增：docs/evidence/e0291.md 取证注记二十六（先落库保号·AUDIO 轮 96 谱系未落库）。
- 引用即闭（查库命中零重证）：e0291 取证注记二十五（本窗世系 R251 自身叙述·四址 aux/全 SEQ 基线）；e0328:1125（『inc→0→FUN_6f1580a0』既档称谓）；e0291:869（R241 m1/m2 形与三件全局）。
- 工具：零桥 capstone＋PE 直读（probe_e0324_doodad_audio_static 基建复用）；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；crates/ 零触碰。
- 目标二进制：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）。

## 实现范围（取证产出）
1. **①a 0x6f1585a0 深读**：全 SEQ R251 既档恒等（mov [ecx],1; mov [ecx+4],0; ret）＋caller 谱闭合＝E8 恰 1 站 0x6f1586c0（站即 m2 二层体首指令·体首 join R251 D③ b_6c0 既档逐位）＝E9=0·.text dw=0·**全文件 dw=0**＝闭链带界。
2. **①b 0x6f1580a0 全 SEQ**（252B/73 ret_cc4）＝**Os 同步对象池一次性惰建体**：1024 事件句柄数组 @0x6fbdac30（CreateEventA×1024·站 0x6f1580f7·匿名自动复位）＋2MB 步进偏移表 @0x6fbdcc30（0x200000×(k+1) k=0..1023）＋10 槽容量三元组 {0x7ff,0x3ff,0x400} @0x6fbe0c30/38/40（0x14000/0x2000=10 槽）＋GetSystemInfo（站 0x6f158173·dwNumberOfProcessors @buf+0x14 门）→worker 上限 [0x6fb684cc]={1,2500}（mask 0xf9f）＋尾 call 0x6f174d10；caller 谱＝E8 恰 1 站 0x6f15820b∈0x6f1581f0（R251 D③ 既档 join·正向 containment off 0x1b·backscan b9 非标序言未中＝宿主 join 走正向）＝闭链带界。
3. **①c 联发现 0x6f174d10**（47B/12 ret_cc1）＝**[0x6fbe3a28] 域指针惰建门**：cmp 门→LoadLibraryA("kernel32.dll")→[0x6fbe3a2c] 模块槽→GetProcAddress(**"TryEnterCriticalSection"**)→[0x6fbe3a28] 过程槽（失败保 0）＝**R250 ①的 0x6f174d40 分发小体＝TryEnterCriticalSection 动态兼容垫**＝**R250 沿留④静态半边闭合**（真身名串机读在案·运行期实际解析结果承原样收窄·非回滚＝收窄登记）；IAT 新钉 {LoadLibraryA·GetProcAddress}。
4. **③ 两微包装调用方归属**：0x6f1570e0（18B/7）/0x6f05c5c0（12B/6）＝**E8=0·E9=0·.text dw=0·全文件 dw=0＝零静态通道（四通道全零·含 .data/.rdata）＝静态死码候选**（非 vt/表槽位＝COMDAT 孤儿/残留形）＝运行期可达性承原样沿留。

## 未决项（沿留移交 R253 起）
①0x6f174d10 下游分发垫消费面（R250 ①已收口·余件承原样）②三全局表（0x6fbdac30/0x6fbdcc30/0x6fbe0c30）读方域谱③[0x6fb684cc] worker 上限读方谱④'Engine %x' 真宿主逐支（归 EvtSched 域窗）⑤⑥承原样⑦运行期件（两微包装运行期可达性·[0x6fbe3a28] 实际解析结果·他机）。

## 验证结果（实际输出）
- 探针 evidence/parsers/probe_render_lockdeep2_ev.py **79/79 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 **5449d3eb52380cc4991cce1a11e625f3cd2ea5c289638536e858a516ee05ac30**（摘要 evidence/summaries/render-lockdeep2-ev.txt 6617B 纯 LF·探针 27286B）。PIN=builder .local/lockdeep2-ev-r252/{recon3·gen_probe2} 机械读数注入零手抄；生成期自检红三笔全检查侧（off_of 谓词全等形两笔 0x200000/0xf9f 改 contains＋shape_seq 终止 va 未推进 nxt 致 d_4d10 size 46≠47），机器读数为准零 PIN 值改动。
- evidence_index_format（E-0291 行触及·受保护 swap 跑法＝备份→swap→跑→恢复→sha256 对拍 IDENTICAL）：**6 passed 0 failed**（EXIT=0）。
- 四档 blob 构造断言全绿（CR 守恒／恰一行差／cell 159→152·两处段合并瘦身＋尾 token／前沿行未触区恒等／注记二十六零占用）。
- 全量未跑〔多窗口令〕。

## 对账与世系
- 开工 fetch HEAD==origin/main==fa98aae62（MENU-CASE1FIX-W menu R523）；台账末节现读第251轮＝取 R252（零占用）；注记二十六零命中（全档最大二十五＝本窗世系 R251·AUDIO 轮 96 未落库＝先落库保号）。
- 前身＝本会话 RENDER-LOCKDEEP-EV R251 已落库 ed16f38dd 收班（idle 非判死·同会话续棒）。
- 查库：四址仅命中 R251 自身叙述＋e0328 inc→0 称谓＝谱/SEQ 空洞成立；件名谱 lockdeep2 零占用。
- 盘面他窗在途件（e0335 M＝CAMDEEP 续棒／sdbhost20 两 M／audio-hitcc M／q2sub ??＝死窗残留／e0271f 系 ??＝MENU-CASE1SEQ-EV 续棒在跑）零触碰零卷入。
- e0291.md 同档异列（AUDIO 声域节与本窗租约锁面节）：BLOBFILE 显式 --base＝fa98aae62·落库前重 fetch。

## 账目
docs/evidence/e0291.md（注记二十六·BLOBFILE 等号形）＋.zcode/plans/worldrender-parity-ledger.md（R252 节·同款）＋docs/tracks/tr-render.md（前沿 R252 置顶 1:1 前插·同款）＋docs/EVIDENCE.md（E-0291 行增补列两处段合并瘦身「续深五二（12-20 R245/247）」＋「锁面纵深一二三（R248/249/250）」＋尾 token「；锁面纵深五（R252）」＝格 159→152≤160·BLOBFILE 等号形）＋evidence/parsers/probe_render_lockdeep2_ev.py＋evidence/summaries/render-lockdeep2-ev.txt（两新件·PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/lockdeep2-ev-r252/ 不入仓。crates/ 零触碰。
