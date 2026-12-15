//! 定时器管理器与三事件下游消费链 VA 锚表、位钉常量与登记面（E-0231 事实G/J/K ＋
//! 增补 TIMER-ELAPSED-EV / TIMER-EV2 / TIMER-EV3 / TIMER-EV4 消费）。
//!
//! 证据来源：`docs/evidence/e0231.md`（目标 `Game.dll` sha256 `e04d1716…0c3a`）及
//! `evidence/summaries/e0231-timerev4-{static,emu}.txt`（17/17＋13/13 双跑同哈希）。
//!
//! 2026-12-08 TIMER-W5（G5 登记面五件零行为）：自 `tick_consumers.rs` 拆出同级常量锚
//! 子模块，主模块全量 `pub use` 保持对外符号零变更。本文件**纯常量与证据注记、零行为代码**；
//! G5 五件（FloatMini 仅 1 槽勘正＋CAgentField 19 类 `slot3`＋`NIpse::CRlAgent` `+0x58`
//! `CDynTable`／`0x6f0444e0` CListener `slot2` 清理链／`0x6fbe40a8`·`0x6fbe40a4` 双槽
//! 写方域／八微壳 `.reloc` 六通道全零死模板定性／NLZ `FUN_6f052b50`＝`bsr` 逐指令对合）
//! 仅作静态锚登记，`CAgentField`／`CRlAgent` 体系属 Agile 对象域，不在此建模、不建行为面。

/// 三事件 handler 链与定时器管理器域锚（Game.dll 1.27，sha256 `e04d1716…`）。
#[allow(dead_code)] // 锚表=文档面
pub mod va {
    /// 注册/注销站 `FUN_6f3551a0`（asm 定谳；三键 handler 唯一注册面）。
    pub const FN_HANDLER_STATION: u32 = 0x6f3551a0;
    /// 通道注册体 `FUN_6f30ed20`（E-0229 事实M 同原语；站内三连调）。
    pub const FN_CHANNEL_REGISTER: u32 = 0x6f30ed20;
    /// 通道注销体 `FUN_6f30f9a0`（注销支三连调）。
    pub const FN_CHANNEL_UNREGISTER: u32 = 0x6f30f9a0;
    /// GameTick handler 桩 `FUN_6f34d430`（9B：载荷指针→FUN_6f02efc0）。
    pub const FN_HANDLER_GAME_TICK: u32 = 0x6f34d430;
    /// IdleTick handler `FUN_6f34d440`。
    pub const FN_HANDLER_IDLE: u32 = 0x6f34d440;
    /// AsyncIdle handler `FUN_6f34d3d0`。
    pub const FN_HANDLER_ASYNC_IDLE: u32 = 0x6f34d3d0;
    /// CGameUI getter 门 `FUN_6f34f3a0`（两 idle handler 头段）。
    pub const FN_CGAMEUI_GETTER: u32 = 0x6f34f3a0;
    /// CGameUI 闲置累加 `FUN_6f361830`（+0x238 += 载荷）。
    pub const FN_IDLE_ACCUM_238: u32 = 0x6f361830;
    /// CGameUI 异步闲置累加 `FUN_6f3617d0`（+0x23c/+0x384 += 载荷）。
    pub const FN_ASYNC_ACCUM_23C: u32 = 0x6f3617d0;
    /// IdleTick 二跳门 `FUN_6f175cf0`（==1 才走 `FUN_6f175d00`；两体未开）。
    pub const FN_IDLE_SECOND_HOP_GATE: u32 = 0x6f175cf0;
    /// IdleTick 二跳体 `FUN_6f175d00`。
    pub const FN_IDLE_SECOND_HOP: u32 = 0x6f175d00;
    /// 3 秒周期闲置回调 `FUN_6f36ffb0`（实参=[game+0x28] word）。
    pub const FN_THREE_SEC_IDLE_CB: u32 = 0x6f36ffb0;
    /// 定时器步进门＝**宿主B 常规档步进** `FUN_6f02efc0`（[族+0x38]==0 放行
    /// ——TIMER-EV2 ①：edx=[族+0x40]=堆0、ecx=&dt 透传微壳）。
    pub const FN_TIMER_GATE: u32 = 0x6f02efc0;
    /// **宿主A 分层档步进** `FUN_6f02eef0`（[族+0x3c]==0 放行、ecx=&常量 dt、
    /// while 回环——旧读「定时器到期批处理」精化＝TIMER-EV2 ①）。TIMER-W4
    /// F4 全形注记（TIMER-EV3 ⑦⑧）：299 分块循环（`comiss t,[0x6fbb82d4]`→
    /// 微壳 FUN_6f0325c0(ecx=[族+0x44], &dt=&0x6fbb82d4)→RNG 0x68/0x110
    /// 两件套→soft_sub 读回 t−=299→ja 回环；t≤299→尾步进(&t) 不回环——
    /// EM8 t=600 位级：微壳恰 3 调 &dt=[BSS,BSS,&t]、dt=[299.0,299.0,2.0]）；
    /// 上游双域＝GameTick 9B 桩 0x6f34d433（add ecx,0x14 透传）→宿主B＋
    /// AsyncIdle handler 0x6f34d413（CGameUI 门→FUN_6f3617d0→宿主A）＋
    /// 显式配对步进三站（FUN_6f1c1f20 0x6f1c207d/87、FUN_6f2813ce
    /// 0x6f2813f8/402、FUN_6f2c3160 0x6f2c3270/7a——`mov ecx,0x6fb593bc;
    /// call 宿主B; mov ecx,0x6fb593bc; call 宿主A` 四指令交替形＝会话/装载
    /// 边界恒 dt 双族步进）。
    pub const FN_TIMER_EXPIRY_BATCH: u32 = 0x6f02eef0;
    /// CRT thunk→`[0x6fbb8268]`=**300.0f**（`mov edx,0x12c; mov
    /// ecx,0x6fbb8268; jmp FUN_6f053b90`——TIMER-W4 F3 值源初装源＝堆 ctor
    /// FUN_6f02c790 站 0x6f02c836 `[堆+0x48]←*第1参`，EM7 位型 0x43960000；
    /// TIMER-EV4 G1 确认 `[堆+0x48]`＝固定 300.0f 纪元回绕周期）。
    pub const FN_CRT_THUNK_VALUE_SRC_300: u32 = 0x6f001bf0;
    /// CRT thunk→`[0x6fbb82d4]`=**299.0f**（`mov edx,0x12b`——TIMER-W4 F4
    /// 宿主A 分层档块 dt，EM6 位型 0x43958000；写方闭合＝BSS disp32 接触站
    /// 恰 2 全 R＋imm32 全档恰 7）。
    pub const FN_CRT_THUNK_HOST_DT_299: u32 = 0x6f001e20;
    /// 值源维护四微壳 `0x6f036da0/db0/dc0/dd0`（TIMER-W4 F3＋**TIMER-EV4 E1 /
    /// G5-④ 静态面彻底收尾**）：字节同形 thiscall `[容器+0x44]←第1栈参` ret 4
    /// ＝`[堆+0x48]` 间接寻址形；全 DLL `434,027` 项 HIGHLOW `.reloc` 零命中
    /// （阳性对照 `0x6f043d80=19`/`0x6f043e10=15`/`0x6f0444e0=4` 全合），叠加
    /// EV3 E8/E9/VA/RVA/Export 五通道全零＝**六通道全零**，与紧邻四族步进核
    /// （`0x6f036e70/6f10/6fb0/7050`）1:1 对应，定性为 `CSiDispatch<T,long>`
    /// 四族未引用死模板成员函数体（登记面零行为）。
    pub const FN_VALUE_SRC_MICRO_SHELLS: [u32; 4] =
        [0x6f036da0, 0x6f036db0, 0x6f036dc0, 0x6f036dd0];
    /// 钟槽旁族四连 `0x6f036de0/df0/e00/e10`（TIMER-W4 F3＋**TIMER-EV4 E1 /
    /// G5-④**：`[容器+0x40]←*第1栈参` 指针取值形；与值源四微壳同为全 DLL `.reloc`
    /// 六通道全零死模板成员函数体，登记面零行为）。
    pub const FN_CLOCK_SLOT_SIDE_FAMILY: [u32; 4] =
        [0x6f036de0, 0x6f036df0, 0x6f036e00, 0x6f036e10];
    /// 邻接死模板对拍哨兵 `0x6f036d80`（TIMER-EV4 E1：与八微壳同列 `.reloc` 全零）。
    pub const FN_VALUE_SRC_DEAD_TEMPLATE_GUARD: u32 = 0x6f036d80;
    /// Game.dll 1.27 全镜像 HIGHLOW 重定位总数（TIMER-EV4 E1 / G5-④ 机械扫描基数）。
    pub const GAME_DLL_HIGHLOW_RELOC_TOTAL: u32 = 434_027;
    /// 堆对象 ctor `FUN_6f02c790`（TIMER-W4 F3：vt 硬写 0x6f952360/容器 vt
    /// 0x6f952358；`[堆+0x48]←*第1参` 初装站 0x6f02c836＋`[堆+0x40]←
    /// [0x6fbb81d4]=0.0f`）。
    pub const FN_HEAP_CTOR: u32 = 0x6f02c790;
    /// 值源初装 BSS 槽 `[0x6fbb8268]`（TIMER-W4 F3：CRT 0x6f001bf0 写方
    /// ＝300.0f；FUN_6f031ce0 双站 push＝堆0/堆1 同源）。
    pub const DAT_VALUE_SRC_BSS: u32 = 0x6fbb8268;
    /// 重臂延展 eps 钳常量 `[0x6fb59394]`＝1e-4f（TIMER-EV3 ②TIMER-W3 值域
    /// 勘正钉——raw `17 b7 d1 38`；位面=[`super::TIMER_REARM_EPS_BITS`]）。
    pub const DAT_REARM_EPS: u32 = 0x6fb59394;
    /// 会话/装载边界恒 dt 常量 `[0x6fb593bc]`＝0.1f（TIMER-W4 F4 注记——
    /// E-0327 §① 在档；三站显式配对步进 ecx 直载）。
    pub const DAT_SESSION_EDGE_DT: u32 = 0x6fb593bc;
    /// 步进微壳 `FUN_6f0325c0`（`mov edx,ecx; mov ecx,[ebp+8]; call
    /// FUN_6f036e70; ret 4`＝(ecx=&dt, edx=堆) 透传——TIMER-EV2 ①唯一直调方）。
    pub const FN_TIMER_STEP_MICRO: u32 = 0x6f0325c0;
    /// 定时器管理器单例指针 `DAT_6fbb82bc`（xrefs 233 站；TIMER-EV4 B2 实名
    /// ＝`.?AUAGILE_DATA@@`〔vt `0x6f95221c`〕，其 `+0x58/+0x5c/+0x60`＝
    /// `TSGrowableArray<AgileAgentQuery*>`〔count=16, vt `0x6f9521ec`〕，全面
    /// 翻案 EV2/EV3「`[族+0x60]=旗域、bit6 置站`」假说；CIpse 暂停旗在
    /// `[0x6fbc5fb0]+0x60`〔`0x14+0x4c`，同族 `+0xb4/+0x108/+0x15c/+0x1b0`〕）。
    pub const DAT_TIMER_MANAGER: u32 = 0x6fbb82bc;
    /// `[0x6fbb81d4]`=0.0f 恒常量（BSS 零 .text 写站；TIMER-ELAPSED-EV ③）。
    pub const DAT_FAMILY_LIST_A: u32 = 0x6fbb81d4;
    /// `[0x6fbb82d4]`＝宿主A 常量 dt 源（CRT 0x6f001e20 写 299.0f＝TIMER-W4 F4）。
    pub const DAT_FAMILY_LIST_B: u32 = 0x6fbb82d4;
    /// 弹出体四变体 `FUN_6f031fc0/6f0320d0/6f0321e0/6f0322f0`（二元最小堆
    /// pop+sift-down；键=[node+4] float 平键按 [node+0x14]——事实J）。
    pub const FN_HEAP_POP: [u32; 4] = [0x6f031fc0, 0x6f0320d0, 0x6f0321e0, 0x6f0322f0];
    /// 入堆 sift-up `FUN_6f032650`（ucomiss due 平键+序号 sbb tiebreak——
    /// TIMER-EV2 ② fire 收集契约「平局=序号」）。
    pub const FN_HEAP_INSERT: u32 = 0x6f032650;
    /// 「当前到期定时器」登记值槽 `[0x6fb59828]`（slot3 fire 体 0x6f043c20
    /// 写=node+0x1c 键值；接触站恰 4 枚全 W 零 R——TIMER-EV2 ⑤负结论带界）。
    pub const DAT_EXPIRED_REG_VALUE: u32 = 0x6fb59828;
    /// 「当前到期定时器」登记宿主槽 `[0x6fb59830]`（slot3 fire 体写=Extended）。
    pub const DAT_EXPIRED_REG_HANDLE: u32 = 0x6fb59830;
    /// 事件登记数组基 `[0x6fb59820]`（imm32 站 3 枚——TIMER-EV2 ⑤）。
    pub const DAT_EVENT_REG_ARRAY: u32 = 0x6fb59820;
    /// fire 体四变体 `FUN_6f0370f0/7140/7190/71e0`（族1=槽3 分发站/族2·3=
    /// 槽18/族4=直调 6f0fa680——事实J；**升序表不携带族序**：WS3 勘定
    /// 族2=0x6f037190、族3=0x6f037140，族序全链表=
    /// `WS3_FIRE_CHAIN`——E-0231 增补（WSIM-EV）§WS3）。
    pub const FN_FIRE: [u32; 4] = [0x6f0370f0, 0x6f037140, 0x6f037190, 0x6f0371e0];
    /// 重臂体四 `FUN_6f036450/4c0/530/5a0`（周期重排；emu E6 位级）。
    pub const FN_REARM: [u32; 4] = [0x6f036450, 0x6f0364c0, 0x6f036530, 0x6f0365a0];
    /// 族4 直调回调 `FUN_6f0fa680`（非 JASS 面）。业务全形已开（WSIM-EV
    /// WS4/班十七 z 轮＋**WS8 50 条全文**＝EV2 摘要 §D）：代计数回绕守卫
    /// （`[+0xb4]>0x7fffffff→0`）→组环 `[+0xa8]`×位图 `[+0x98]`→逐置位位
    /// `call FUN_6f0fa7b0(组<<5|位)`@0x6f0fa6e8→走查后逐 dword 位图清零＝
    /// 一次性变更旗语义。**勘自产（§WS8）**：R219 §D.3「本函数全镜像零直接
    /// call 站」＝产物范围截断伪影，WS8 全文重钉（族4 fire 体 0x6f0371e0 直调
    /// 在案）。转录＝`world_runtime::world_sim_sub::prmaps_patrol::
    /// dispatch_dirty_tiles`。
    pub const FN_FAMILY4_DIRECT: u32 = 0x6f0fa680;
    /// Extended StartCore `FUN_6f0430d0`（TIMER-EV4 H2 / EM3c：`idiv 120`→截低
    /// 16 位存 `word[+0x14]`→`soft_fmod` 存 `[+0x18]`→`movzx`→`cmp ecx,1; jb`；
    /// 负超时 `≤ -120` 非整倍因零扩展入分层且 `mod < 0` 成为引擎内进入臂D 唯一源）。
    pub const FN_EXTENDED_START_CORE: u32 = 0x6f0430d0;
    /// Extended 撤布防体 `FUN_6f0434f0`（TIMER-EV4 H1 / EM4a：清 `[+0xc]=0`/
    /// `[+8]=0`/`[+0x10]&=0xfffffff9`、置 node `0x10000`、owner 净 −1，零触
    /// `word[+0x16]` 与 bit4）。
    pub const FN_EXTENDED_DISARM: u32 = 0x6f0434f0;

    // ── TIMER-EV4 G5 登记面五件（零行为，CAgentField 体系不建模） ──

    /// G5-① `FloatMini` 虚表（TIMER-EV4 A1 勘误：仅 1 方法槽 `slot0=0x6f2298f0`，
    /// `[+4]=0x6fa75f88` 实为紧邻 `.?AVInteger@@` 虚表 `0x6f96fd88` 的 RTTI COL
    /// 指针——EV2/EV3 12 槽读法越界混表翻案；`FloatMiniB 0x6f995708` 紧邻
    /// `SmartPosition 0x6f995710` 互证）。
    pub const VT_FLOAT_MINI: u32 = 0x6f96fd80;
    /// G5-① `FloatMini::slot0` 值写原语（唯一方法槽）。
    pub const FN_FLOAT_MINI_SLOT0: u32 = 0x6f2298f0;
    /// G5-① 紧邻 `FloatMini+4` 的 `.?AVInteger@@` RTTI COL 指针。
    pub const RTTI_COL_INTEGER_ADJACENT: u32 = 0x6fa75f88;
    /// G5-① 紧邻 `FloatMini` 的 `.?AVInteger@@` 虚表。
    pub const VT_INTEGER: u32 = 0x6f96fd88;
    /// G5-① `CAgentField::slot3`（`+0xc`）：全档 `.rdata` 嵌入 19 处归属 19 类
    /// `CAgentField` 体系（全带合法 MSVC RTTI）；参数序勘正 `[ebp+8]=idx`、
    /// `[ebp+0xc]=host`（EM5a 真跑对合）；`0x6f043d70` 误归翻案（16B 取址器无
    /// `0xCC` 致 CC-walk 归并）。
    pub const FN_CAGENT_FIELD_SLOT3: u32 = 0x6f043d80;
    /// G5-① `0x6f043d80` 在 `.rdata` 中的合法 RTTI 虚表嵌入数（19 类）。
    pub const CAGENT_FIELD_SLOT3_VT_COUNT: usize = 19;
    /// G5-① 第 20 类 `.?AVProjectilePosition@@`（`vt 0x6f995738`，`slot2=0x6f043e10`）
    /// 的覆写 `slot3`（同形读 `[host+0x64/+0x74]`）。
    pub const FN_PROJECTILE_POS_SLOT3: u32 = 0x6f773930;
    /// G5-① `slot3` 宿主对象真身 `NIpse::CRlAgent` 虚表（内嵌 `+0x58 CDynTable<T*>`：
    /// `+0x64 data`、`+0x74 count`；`slot17=0x6f0f3350→0x6f0f2f00→0x6f0f2e50→
    /// case0 0x6f0f2630→0x6f0f2f90 push_back`）。
    pub const VT_NIPSE_CRL_AGENT: u32 = 0x6f952834;
    /// G5-① `slot3` 派生宿主 `CAgentBaseAbs` 虚表（继承 `slot17=0x6f0f3350`）。
    pub const VT_CAGENT_BASE_ABS: u32 = 0x6f95288c;
    /// G5-① `NIpse::CRlAgent` 内嵌 `CDynTable<T*>` 偏移（视口 `+0xc→+0x64`、`+0x1c→+0x74`）。
    pub const CRL_AGENT_DYNTABLE_OFFSET: u32 = 0x58;
    /// G5-① `AGILE_DATA` 虚表（`[0x6fbb82bc]`，TIMER-EV4 B2 翻案销案）。
    pub const VT_AGILE_DATA: u32 = 0x6f95221c;
    /// G5-① `AgileAgentQuery` 虚表（`AGILE_DATA +0x58/+0x5c/+0x60` 数组 16 枚条目）。
    pub const VT_AGILE_AGENT_QUERY: u32 = 0x6f9521ec;

    /// G5-② `CListener` 族共享 `slot2` 清理链 `FUN_6f0444e0`（体界 `[0x6f0444e0..0x6f044507)`：
    /// `call [vt+0x10]`→`[eax+0x54]`→`FUN_6f039540(this+8, 0)`→尾跳 `0x6f044500 jmp
    /// 0x6f043e10`→`0x6f10a830`→复位 `[+8/+0xc]=-1`；EM5b 端到端贯穿，静态可达）。
    pub const FN_CLISTENER_SLOT2_CLEANUP: u32 = 0x6f0444e0;
    /// G5-② `0x6f044500` 尾跳指令址（非独立 thunk＝`FUN_6f0444e0` 尾 `jmp 0x6f043e10`）。
    pub const SITE_CLISTENER_SLOT2_TAIL_JMP: u32 = 0x6f044500;
    /// G5-② 基类 `CAgentField::slot2` 句柄清理体 `FUN_6f043e10`（15 处 `.rdata` 嵌入）。
    pub const FN_CAGENT_FIELD_SLOT2_HANDLE_CLEAR: u32 = 0x6f043e10;
    /// G5-② 摘订阅通知原语壳 `FUN_6f039540`。
    pub const FN_CLISTENER_UNSUB_SHIM: u32 = 0x6f039540;
    /// G5-② `RangeListener::slot2`（`0x6f045c50`）唯一直接 `E8` 调用 `0x6f0444e0` 站点。
    pub const SITE_RANGELISTENER_SLOT2_CALL: u32 = 0x6f045cc5;
    /// G5-② 嵌入 `FUN_6f0444e0` 作 `slot2`（`+0x8`）的四张 `CListener` 族虚表：
    /// `CListener` / `AgentRefListener` / `IntegerListener` / `FloatListener`。
    pub const VT_CLISTENER_SLOT2_OWNERS: [u32; 4] =
        [0x6f9525d4, 0x6f9525f8, 0x6f952668, 0x6f9528ec];

    /// G5-③ 全局句柄表 ctor 快查槽 `[0x6fbe40a8]`（TIMER-EV4 D1：全 `.reloc` 196 站
    /// 全在 `.text`＝195 R ＋ 恰 1 W `@0x6f02d620`∈`FUN_6f02d4d0`；唯一装载链
    /// `0x6f031ce0→0x6f033890 (Tempest/tempest_thread.h:0x66)→0x6f02d4d0`）。
    pub const DAT_HANDLE_TABLE_FAST_SLOT: u32 = 0x6fbe40a8;
    /// G5-③ 全局句柄表拥有者槽 `[0x6fbe40a4]`（TIMER-EV4 D2：同指向 0xdcB 对象；
    /// `.reloc` 22 站、恰 4 W；析构经 `FUN_6f02e3c0` 不回清 `[0x6fbe40a8]`）。
    pub const DAT_HANDLE_TABLE_OWNER_SLOT: u32 = 0x6fbe40a4;
    /// G5-③ `[0x6fbe40a8]` 全镜像唯一写站（`mov [0x6fbe40a8], edi`）。
    pub const SITE_HANDLE_TABLE_FAST_WRITE: u32 = 0x6f02d620;
    /// G5-③ 0xdcB 句柄表对象 ctor `FUN_6f02d4d0`。
    pub const FN_HANDLE_TABLE_CTOR: u32 = 0x6f02d4d0;
    /// G5-③ 句柄表对象析构 `FUN_6f02e3c0`（释四对象池 `0x18/0x2c/0x20/0x34` 与双表）。
    pub const FN_HANDLE_TABLE_DTOR: u32 = 0x6f02e3c0;
    /// G5-③ `[0x6fbe40a4]` 拥有者槽全镜像恰 4 处写站（清零/装新/重置清零/setter）。
    pub const SITE_HANDLE_TABLE_OWNER_WRITES: [u32; 4] =
        [0x6f0325b1, 0x6f03390f, 0x6f036194, 0x6f036d94];

    /// G5-⑤ 软减核 `FUN_6f0528b0`（TIMER-EV4 F1 / EM1：与产品
    /// `crate::math::softfloat::soft_sub`／`soft_addsub` 全体逐指令同构、521/521
    /// 零分歧；`9.9 - 10.0 = 0xBDCCCD00`〔LE `00cdccbd`〕，勘正 `e0231.md` L1126
    /// 误抄 `0xBDCCCCCD`，旧证原文不动）。
    pub const FN_SOFT_SUB: u32 = 0x6f0528b0;
    /// G5-⑤ NLZ 原语 `FUN_6f052b50`（TIMER-EV4 F1：`bsr edx,[ebp-4]; je→mov eax,0x20;
    /// neg+lea +0x1f`，与 `u32::leading_zeros` 逐指令对合）。
    pub const FN_SOFT_NLZ: u32 = 0x6f052b50;
    /// G5-⑤ / G4 软取模 `FUN_6f053df0`（EM3a/b/c：整除域 14 点全 `+0.0f`、正域 170 点
    /// 零负、`-130.0 % 120.0 = 0xC1200005`）。
    pub const FN_SOFT_FMOD: u32 = 0x6f053df0;
}

/// GameTick 下游四步（walker → 步进体；事实G 同形族；TIMER-EV4 G1 锁定四族步进核
/// `0x6f036e70/6f10/6fb0/7050` call 序 100% 同构：两段收割夹重基）。
#[allow(dead_code)] // 锚表=文档面
pub const TIMER_FOUR_STEPS: [(u32, u32); 4] = [
    (0x6f0325c0, 0x6f036e70),
    (0x6f032600, 0x6f036fb0),
    (0x6f0325e0, 0x6f036f10),
    (0x6f032620, 0x6f037050),
];

/// 四族族对（收割体, 重基体；事实G 登记＋TIMER-EV2/EV3/EV4 体级定谳）。
///
/// **行序=TIMER-EV4 摘要「步进核」行序（walker 地址升序
/// `6f036e70/6f036f10/6f036fb0/6f037050`＝族1/族3/族2/族4）**：行1=族3
/// （0x6f035150/0x6f034fd0）、行2=族2（0x6f0351a0/0x6f035010）——WSIM-EV4
/// WS12 复钉（f2 弹环/重臂=0351a0/035010、f3=035150/034fd0，52 条同构机械
/// 对拍）。产品族序映射见 [`world_sim_sub::async_idle::WS12_LANE_BODIES`]
/// 与 [`world_sim_sub::rebuild_flush::REBUILD_FLUSH_PASSES`]（测试锁 join）。
///
/// **WS20（WSIM-EV5 R232）重臂列四体字节级同构定谳**：`0x6f034f90`（族1）
/// /`0x6f034fd0`（族3）/`0x6f035010`（族2）/`0x6f035050`（族4）capstone
/// 30 条指令流（含 ret）逐条相等 ISOMORPHIC_ALL=True（体内跳转归一、call
/// 保留解析目标），**唯一 call 同指 FUN_6f0528b0（软减）同位点**；体形四体
/// 全同＝count=[堆+0x20]>1 门→遍历 data[1..count)（[堆+0x10] 表 stride4）→
/// `node.due@[节点+4]←soft_sub(due,[堆+0x48] 值源)`→尾 [堆+0x44]++（TIMER-EV3
/// EM2 位级 12.5→2.5/100→101 在档；data[0] 遗留槽零读零写）。**语义＝纪元
/// 跨后旧绝对域 due 整体减值源（300.0f）平移进新纪元域**——TIMER-EV4 G1/
/// R226 `EPOCH_WRAP_PERIOD` 供给修正的旁证锚升级（值源=[堆+0x48] 与步进核
/// 值源同槽：g8 位钉 join；重臂族按同值源平移＝四族重基同源旁证）。
#[allow(dead_code)] // 锚表=文档面
pub const TIMER_FAMILY_PAIRS: [(u32, u32); 4] = [
    (0x6f035100, 0x6f034f90),
    (0x6f035150, 0x6f034fd0),
    (0x6f0351a0, 0x6f035010),
    (0x6f0351f0, 0x6f035050),
];

/// EvtSched 族基址布局（E-0231 z 轮零桥 asm 解码 6f02efc0）：族 2-4=内嵌
/// 数组 `[0x6fbc5fb0 槽值]+{0x14,0xBC,0x164}`，**步长恒 0xA8**；族 1=
/// `[mgr+0x40]` **指针间接**（与内嵌数组分立）。
pub const TIMER_FAMILY_STRIDE_E0231: u32 = 0xA8;
/// 族 2/3/4 相对基址（族 1=指针字段无相对基）。
pub const TIMER_FAMILY_OFFSETS_E0231: [u32; 3] = [0x14, 0xBC, 0x164];
/// 族 1 指针槽（静态管理器 0x6fbb82bc 对象的 +0x40 字段=0x6fbb82fc）。
pub const TIMER_FAMILY1_PTR_SLOT_E0231: u32 = 0x6fbb_82fc;
/// 四族数组基槽（`MOV ESI,[0x6fbc5fb0]`）。
pub const TIMER_FAMILY_ARRAY_SLOT_E0231: u32 = 0x6fbc_5fb0;

// ── WS3 族映射勘误终局与全链表（E-0231 增补（WSIM-EV）§WS3，R222 WSIM-W
//    纯消费写码窗；权威面=详情档 §WS3＋摘要 §E.1–E.4；写方/走查宿主全景=
//    §WS6/§WS10，R220/R221 取证窗定谳） ──

/// WS3 勘误终局（对班十九「族1=Relation Dispatch／族4=Behavior Dispatch (l)」
/// **名串序↔走查偏移序错位**翻案）：族1=五队列之外的**外部指针槽队列**
/// （`[AGILE_DATA+0x40]`=`[0x6fbb82fc]`——disp32 全镜像恰 4 取址读站：
/// 0x6f001fd6 `mov ecx,&slot`＋弹道带 0x6f6b21a0/0x6f6b292c/0x6f6b5a0e
/// `push &slot`＝通用实参读面，非写方〔§WS6 逃逸四站收口〕）；族2（mgr+0x14）
/// =Relation main；族3（mgr+0xBC）=Behavior main；族4（mgr+0x164）=PrMaps
/// Optimizer。班二十原语模板归属（0x6f1033f0=Relation／0x6f103320=Behavior／
/// 0x6f1034c0=PrMaps）本身正确（§WS3 勘误行）。
pub const WS3_FAMILY1_EXTERNAL_SLOT: u32 = 0x6fbb_82fc;
/// 族1 载体 disp32 取址读站恰 4（摘要 §E.1 全站；宿主未定界如实登记）。
pub const WS3_FAMILY1_SLOT_SITES: [u32; 4] = [0x6f001fd6, 0x6f6b21a0, 0x6f6b292c, 0x6f6b5a0e];

/// 族1 队列身份与写方（**§WS6 定谳，R219 沿留①闭合**）：写站＝'ipse' 会话
/// 创建体 `FUN_6f031ce0`（E-0253 同体）内两站 `0x6f031d85 [mgr+0x40]=eax`／
/// `0x6f031dc2 [mgr+0x44]=eax`（失败支 `0x6f031dd6 [mgr+0x44]=0`），调用站
/// `0x6f02cfbd`∈Agile mgr ctor `FUN_6f02cf00`；102 mgr 读宿主域污点扫描零写
/// 站＝写方必经本构造链（E-0250g 在库写站表零 +0x040/+0x044 互证）。队列名
/// 对（名串直读）：`[mgr+0x40]=Agile/Timer Dispatch/Queue`（`Signals`@
/// 0x6f952364＋`Queue`@0x6f952384）／`[mgr+0x44]=Agile/Timer Dispatch/Queue
/// (l)`（`Signals (l)`@0x6f9523a0＋`Queue (l)`@0x6f9523c4）；Ordinal_401
/// 分配 **0x54B**＝族步长 0xA8 之半；构造 `FUN_6f02c790`（=va::FN_HEAP_CTOR
/// 同体），构造后 `or [obj+0x4c],0x1000`。族1＋其 (l) 伴队与 Ipse 五队列
/// （[`WS3_QUEUE_CONSTRUCTIONS`]）合构七队列全景（[`WS10_QUEUE_WALK_HOSTS`]）。
pub const WS6_FAMILY1_WRITER: u32 = 0x6f031ce0;
/// 族1 载体写站（`[mgr+0x40]`/`[mgr+0x44]` 两站＋失败支）。
pub const WS6_FAMILY1_WRITE_SITES: [u32; 3] = [0x6f031d85, 0x6f031dc2, 0x6f031dd6];
/// 族1 队列名串地址四件（main `Signals`/`Queue`＋(l) `Signals (l)`/`Queue (l)`）。
pub const WS6_AGILE_QUEUE_NAME_STRINGS: [u32; 4] = [0x6f952364, 0x6f952384, 0x6f9523a0, 0x6f9523c4];
/// 族1 单队列分配尺寸（Ordinal_401(0x54,'Agile.cpp',0x182,0)）＝0xA8 之半。
pub const WS6_AGILE_QUEUE_ALLOC_SIZE: u32 = 0x54;

/// 四族全链表（走查壳, 步进体, fire 体；族序 1..4——§WS3「族↔走查↔fire 全链
/// 对合」；门体 `FUN_6f02efc0` 逐条重钉＝自检 h）。族2/族3 fire 体歧义在此
/// 消解：**族2=0x6f037190、族3=0x6f037140**（E-0250 类型#1 comp 队列=
/// 0x6f0325e0/0x6f036f10/0x6f037140 同体＝族3）——[`super::va::FN_FIRE`]
/// 升序四变体表不携带族序，族序以本表为准。族4 fire 尾段直调
/// `FUN_6f0fa680`（id 位集分发器→`FUN_6f0fa7b0` 平铺 id 巡检＝
/// `world_runtime::world_sim_sub::prmaps_patrol`）。
///
/// 对合：[`TIMER_FOUR_STEPS`]（walk↔步进两元组）与 `va::FN_FIRE` 集合逐值
/// 同（测试锁三表一致性）。
pub const WS3_FIRE_CHAIN: [(u32, u32, u32); 4] = [
    (0x6f0325c0, 0x6f036e70, 0x6f0370f0), // 族1（外部槽）：fire=CTriggerWar3 分发站 vt 槽3
    (0x6f032600, 0x6f036fb0, 0x6f037190), // 族2（mgr+0x14）Relation main：vt+0x48 槽18
    (0x6f0325e0, 0x6f036f10, 0x6f037140), // 族3（mgr+0xBC）Behavior main：vt+0x48 槽18
    (0x6f032620, 0x6f037050, 0x6f0371e0), // 族4（mgr+0x164）PrMaps Optimizer：直调 0x6f0fa680
];

/// GameTick 门体 walk 序机械事实（摘要 §E.2 重钉）：ESI=[0x6fbc5fb0]×1；
/// 族偏移 lea×3＝{0x14, 0xBC, 0x164}（族1 源形态×1＝`[ecx+0x40]`）。
pub const WS3_DOOR_LEA_OFFSETS: [u32; 3] = [0x14, 0xBC, 0x164];

/// AsyncIdle 泵（宿主A）走查偏移集＝Relation (l)/Behavior (l) 两队列
/// （摘要 §E.3：lea {0x68, 0x110}＝E-0250 C7 同；两 "(l)" 副本由泵驱动，
/// 非四 GameTick 族成员——泵另携族1(l) 队 `[AGILE_DATA+0x44]` 件，三 (l)
/// 队全景＝[`WS10_QUEUE_WALK_HOSTS`]）。
pub const WS3_ASYNC_IDLE_L_OFFSETS: [u32; 2] = [0x68, 0x110];

/// 七队列×走查宿主全景表（**§WS10 定谳，R220 沿留②闭合**；EV3 摘要 §B 四
/// 中继＋步进族 callers 全表）：(队列名, 槽/偏移, 走查宿主)。族1 对的槽=
/// `AGILE_DATA+0x40`/`+0x44`；族2/3/4 对的偏移相对 `[0x6fbc5fb0]`。重建体
/// `FUN_6f035f30` 冲刷族2(l)/族3(l)（各双趟，站 0x6f036056/0x6f036087／
/// 0x6f0360b8/0x6f0360ec）；步进族单向确认（中继→步进各恰一站：
/// 0x6f0325c8/0x6f032608/0x6f0325e8/0x6f032628）。
pub const WS10_QUEUE_WALK_HOSTS: [(&str, u32, &str); 7] = [
    (
        "Agile/Timer Dispatch/Queue",
        0x40,
        "GameTick 门体 FUN_6f02efc0",
    ),
    (
        "Agile/Timer Dispatch/Queue (l)",
        0x44,
        "AsyncIdle 泵 FUN_6f02eef0",
    ),
    (
        "Ipse/Relation Dispatch/Queue",
        0x14,
        "GameTick 门体 FUN_6f02efc0",
    ),
    (
        "Ipse/Relation Dispatch/Queue (l)",
        0x68,
        "AsyncIdle 泵＋重建冲刷 FUN_6f02eef0/6f035f30",
    ),
    (
        "Ipse/Behavior Dispatch/Queue",
        0xbc,
        "GameTick 门体 FUN_6f02efc0",
    ),
    (
        "Ipse/Behavior Dispatch/Queue (l)",
        0x110,
        "AsyncIdle 泵＋重建冲刷 FUN_6f02eef0/6f035f30",
    ),
    (
        "Ipse/PrMaps Optimizer/Queue",
        0x164,
        "GameTick 门体 FUN_6f02efc0",
    ),
];

/// 族序→七队列全景**主队行**索引（[`WS10_QUEUE_WALK_HOSTS`] 行 join——族1=
/// 行0 `mgr+0x40`、族2=行2 `mgr+0x14`、族3=行4 `mgr+0xbc`、族4=行6
/// `mgr+0x164`；对应 (l) 伴队行=族行+1〔族4 无 (l)〕）。GAME-TICK-W R226
/// 整合窗接线蓝图用：族执行位＝[`WS3_FIRE_CHAIN`]（walk/步进/fire 有序表）
/// ×本行队列身份 const join，零复制。
pub const WS10_MAIN_QUEUE_ROW_BY_FAMILY: [usize; 4] = [0, 2, 4, 6];

/// 五队列构造站（Ipse ctor `FUN_6f103d60`；摘要 §E.4 站窗±8＋名串 push 直读
/// 全表＝自检 i）：(构造站址, 模板 ctor, ECX 偏移, 名串)。上下文事实：
/// `[edi+8]=DAT_6fb66de8`／`[edi+0xc]=DAT_6fb593d0` 全局表装（班十九同）；
/// 构造上下文基 `0x6fbb8268`（堆对象；班十九同）；`byte[ebp-4]` 槽标
/// {1→+0x68 站后, 2→+0x110, 3→+0x164}。
pub const WS3_QUEUE_CONSTRUCTIONS: [(u32, u32, u32, &'static str); 5] = [
    (0x6f103db8, 0x6f1033f0, 0x14, "Ipse/Relation Dispatch/Queue"),
    (
        0x6f103dd8,
        0x6f1033f0,
        0x68,
        "Ipse/Relation Dispatch/Queue (l)",
    ),
    (0x6f103df8, 0x6f103320, 0xbc, "Ipse/Behavior Dispatch/Queue"),
    (
        0x6f103e18,
        0x6f103320,
        0x110,
        "Ipse/Behavior Dispatch/Queue (l)",
    ),
    (0x6f103e38, 0x6f1034c0, 0x164, "Ipse/PrMaps Optimizer/Queue"),
];

/// 节点作废位（`[node+0x10] |= 0x10000`——`CAiThread::ScheduleTimer@0x6f892360`
/// 重排时对旧节点的作废标记；E-0330 增补二 T04 真字节）。作废节点仍会被堆
/// 弹出，但使能门不过＝**零 fire、零重臂**（与「单发入自由链」分边）。
pub const NODE_CANCELLED_FLAG_010: u32 = 0x0001_0000;

/// 重臂延展 eps 钳值 `[0x6fb59394]` raw `17 b7 d1 38`＝**1e-4f**（LE
/// 0x38D1B717；TIMER-EV3 ②TIMER-W3 值域勘正钉——E-0310 §⑤/E-0309 增补五
/// 查库三档命中＋本窗位级对合；接触站族=10 站全 R／4 函数）。末层延展量=
/// `amount=max(mod, 本值)`（FUN_6f043260 cmova 钳形；EM5 位级）。
pub const TIMER_REARM_EPS_BITS: u32 = 0x38D1_B717;

/// [`TIMER_REARM_EPS_BITS`] 的 f32 面位型对合常量（const 求值位型==位钉，
/// 测试机械锁）。
pub const TIMER_REARM_EPS: f32 = 1e-4;

/// 纪元回绕周期值（f32 面）＝[`VALUE_SOURCE_INIT_BITS`] 位型的值读（位型
/// `0x43960000`＝300.0f）。TIMER-EV4 G1 定谳：`[堆+0x48]`＝**固定 300.0f
/// 纪元回绕周期**（CRT `0x6f001bf0`→`[0x6fbb8268]`→堆 ctor `FUN_6f02c790`
/// 初装；值源维护四微壳＝`.reloc` 六通道全零死模板＝运行期零写方）⇒ 步进核
/// 推进支门（`值源 <= cand`）的引擎真值形＝**推进支只在族钟真跨 300.0f 纪元
/// 时走**。GAME-TICK-W R226 执行域供给修正（AI-REDRESS-W R224 移交消化）：
/// 产品旧「值源=推进读数」供给把每 tick 都判成推进支（首 tick 恒等式
/// `src<=cand` 成立）⇒ 重基逐 tick 平移族钟至相对域，与 handler 窗重排的
/// 绝对域 due、空转支 `cand` 弹出基（TIMER-EV2 ② 引擎真值）三者相撞＝
/// `battle_ai_drive_e0330` 两红根源。子 300 场景＝空转支纯推进（零重基，
/// 族钟/dues 恒绝对域）＝引擎逐帧演化等价。
pub const EPOCH_WRAP_PERIOD: f32 = 300.0;

/// 值源初装位型＝**300.0f**（0x43960000；TIMER-W4 F3＋TIMER-EV4 G1——`[0x6fbb8268]`
/// ←CRT 0x6f001bf0 edx=0x12c，EM7 位级；堆 ctor 经 FUN_6f031ce0 双站初装堆0/堆1，
/// 固定 300s 纪元回绕周期）。
pub const VALUE_SOURCE_INIT_BITS: u32 = 0x4396_0000;

/// 宿主A 分层档块 dt 位型＝**299.0f**（0x43958000；TIMER-W4 F4——
/// `[0x6fbb82d4]`←CRT 0x6f001e20 edx=0x12b，EM6 位级；EM8 t=600→块序
/// [299.0,299.0,2.0]）。
pub const HOST_A_BLOCK_DT_BITS: u32 = 0x4395_8000;

/// 会话/装载边界恒 dt 位型＝**0.1f**（0x3DCCCCCD；TIMER-W4 F4——
/// `[0x6fb593bc]`，E-0327 §①；宿主A/B 三站显式配对步进 ecx 直载）。
pub const SESSION_EDGE_DT_BITS: u32 = 0x3DCC_CCCD;

/// TimerStart 自订阅键（事实K：FUN_6f0437e0(timeout,**0x80204**,timer,
/// periodic,0)——与 TriggerRegisterTimerEvent 的 FUN_6f25cce0 同原语同键）。
/// =`script_runtime::trigger_events::KEY_TIMER_EVENT` 的本模块钉值对合常量
/// （`#[path]` 双编译域无 crate 根就地产值；两侧各自测试锁 0x80204=传递对合）。
pub const TIMER_SELF_SUBSCRIPTION_KEY_E0231: u32 = 0x80204;

/// Start 族时长下限 eps＝**1e-4f**（0x38D1B717；`[0x6fb59394]`——E-0231
/// eps 钳同源常量，增补十一 B 14 向量 V3/V4/V9 钉面）。E-0264 增补十二：
/// Extended StartCore `0x6f0430d0` 非层臂同址四读站（0x6f043163/0x6f043179/
/// 0x6f0431b4/0x6f0431c8）＝层臂空转 max(120.0f,eps)＋非层臂真钳
/// max(soft_fmod(timeout,120.0),eps)。
pub const TIMER_DUR_EPS_FLOOR_1E4: f32 = 1e-4;
