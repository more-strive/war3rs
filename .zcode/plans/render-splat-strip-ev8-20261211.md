# SPLAT-STRIP-EV8 任务记录（世界渲染线 w44 第 72 轮，2026-12-11）

## 目标

任务书 SPLAT-STRIP-EV8＝对象域取证窗：清 EV6 §G 沿留＋记法勘正裁定（①0x6f6b2b50 共享前驱体②0x6f76f5a0 安装体③CAgentBaseAbs+0x54 写方族④0x6f66edb0 快路后半段⑤八族 vtable 其余槽⑥记法三候选）。

## 开工对账（降级定谳）

- 台账末节开工实读＝第 71 轮（W8，`b556794b`），本窗顺延实取**第 72 轮**。
- 任务书①②③④＋⑥a/b/c 七项已由 SPLAT-STRIP-EV7（第 69 轮 `0b40b0d5`）清账、W7（`e60efc39`）落码、W8 对账复核——按任务书「已被清账的项按 R218/R202 先例如实降级登记不重复取证」条款零重复取证。
- 实体取证面＝EV7 §H1（八族 18 差异槽槽体逐体）＋§H5（表尾异质数据完整解读），带 EV7 §H3 收窄与一件记法裁定。

## 证据 ID 与资源/REA 依赖

- 本窗新证：E-0313 增补（SPLAT-STRIP-EV8）＝e0313.md §A–§J＋契约增量 E13ak–E13ar；摘要 `evidence/summaries/e0313u-splatstrip-ev8-static.txt`（86,911 B 纯 LF，sha256 `61baba953a3bb5f7ce184c0eeecc6137553cc1c6b9ead97cc958f7a7280952e8`，双跑同哈希 --check OK×2）；探针 `evidence/parsers/probe_e0313u_splatstrip_ev8_static.py`（**255/255**）。
- REA 共享桥 job a–j 十批（`evidence/jobs/e0313u-splatstrip-ev8-{a..j}.json`，raw 十件 `evidence/raw/out-20261211*.json` sha256 全钉探针 RAW_PINS）：a–e 184 目标体（batch_decompile＋procedure_info）／f·g 深度 1 被调 51 体／h CRope 基槽与助手 31 体／i GL slot3 体界第三方确认／j 零浮点常量 xrefs＋快路站字节。job h 首投含两枚无依据地址，撤销重投（清单一 31 体为准；废 raw 未入仓）。
- 查库复用（零重复取证）：E-0178 §H2／E-0017/E-0055／E-0226／E-0213／E-0210／E-0269/E-0278／E-0240/E-0257／E-0319／E-0231／E-0197／E-0248/WSIM R232／EV4／EV2–EV7 各节。

## 取证范围（定谳要点）

1. 表界：主表−0x10 紧邻 InstanceGenerator<F> 三槽表；表尾＝〔可选字符串块〕＋邻类 IG 表＋邻类主表；e0231 WSIM 普查行槽号 −4 换算注记（八行核对）。
2. CRope 基表 0x6f9b618c 41 槽；18 差异槽 129 体＝122 族覆写体＋7 CRope 基值体（多族同址全为继承）。
3. 42 槽语义总表＋常量钉值：s7 4CC 八族／s10 N／s13→X／s14/15 内嵌子对象逐族布局／s17 IRRIIFFFII／s18/19 存档序列化逐族字段集全等／s22/s30/s33/s34（Drain +0xb4·ManaFlare +0xa0）/s35/s36/s37/s39/s40（edx 源表 16 站宿主归属闭合）/s41/s42。
4. 对象域：IG 三槽创建/销毁/清空池；八族 ctor 与分配器静态实例表；CRope 构造体 283B 字段初值表。
5. EV7 §H3 收窄：DAT_6fbb81d4/81d8 装载初值 0（PE 零填充）＋全 .text 只读三通道（写判定按操作数位置法；capstone5 fstp/movq 目的操作数误报只读勘正）。
6. 记法裁定：GL vt slot3 体 273B（「377B」无依据销案；端点差「272B」＝Ghidra 含端 range.end 误当开区间；W7 `GL_SLOT3_BODY_END` 勘正候选归写码窗）；slot13 154B／尾段 407B／'u3w+' 复核维持。

## 未决项

- EV7 §H2 槽6 接收方类名跨档裁决＝E-0267 归属窗（续载）。
- §H3 残余：取址传参后被调方是否回写零浮点常量未逐 callee 核。
- §H4 朝向语义与 +0x230..0x23c 四域业务名、三体数值对拍＝运行期面（他机/用户配合）。
- s10/s35/s36 业务名未证（形状已钉）；槽体全表＝登记面产品不建模；驱动窗接线（wf vt 槽 12 op0x14）续载。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 探针自检 **255/255**；--write 后 --check 双跑 CHECK OK 同哈希。
- 纯取证窗零 crates/ 触碰，cargo check 不适用。
- 基准哈希动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`；哨兵 clean。
- 共享文件 blob 全部自 commit 前一刻 HEAD 重造（e0313/台账/tr-render LF；TRACKS CRLF），`--base` CAS 钉基点。
