//! JASS 脚本域注册体系静态契约（E-0211 P2 写码刀6）。
//!
//! 证据锚：docs/evidence/e0211.md 面1（native 注册表全表）+面2（Jass2
//! 编译器）+面3（VM 执行器带）+面4（触发器族）。全表 2446 行消费归后续刀
//! （权威=`evidence/summaries/e0211-natives.txt`）；本模块落形态契约+
//! 锚常量+返回型码映射，测试侧全 .text 机械扫描对合档录数字。

/// JASS native 注册器（统一形态 `68 <sig> / ba <name> / b9 <fn> / e8 →
/// 0x6f7e3710`；E-0172/E-0210/E-0213 同构锚）。签名返回型解析壳。
pub const FN_REGISTER: u32 = 0x6f7e_3710;
/// 注册器工人（EDI=fn/ESI=name；`mov ecx,5`→TLS 宿主→注册五参调用）。
pub const FN_REGISTER_WORKER: u32 = 0x6f7e_2d20;
/// TLS 槽索引全局（`[0x6fbb8628]`=TlsGetValue 槽号；脚本会话表=槽 5）。
pub const TLS_INDEX_GLOBAL: u32 = 0x6fbb_8628;
/// 脚本会话 TLS 槽号（字节钉定 `b9 05 00 00 00` 于 0x6f04efb0 族）。
pub const TLS_SLOT_SESSION: u32 = 5;
/// TLS 宿主 getter（`mov esi,ecx; mov ecx,[TLS]; call TlsGetValue;
/// mov eax,[EAX+ESI*4]`——E-0193 同锚=全局表按槽查询器）。
pub const FN_TLS_HOST: u32 = 0x6f04_efb0;
/// TlsGetValue 包装（E-0193/E-0213 终裁）。
pub const FN_TLS_GETVALUE: u32 = 0x6f15_8a30;

/// 名 intern 原语（stpl.h:0xad7/ad8=E-0149 同源）。
pub const FN_INTERN_NAME: u32 = 0x6f7d_ebe0; // 分发表 GetOrAdd 五参
/// AI 块空桩 fn（`33 c0 c3`=xor eax,eax;ret——AI 注册只做名/签名声明）。
pub const AI_STUB_FN: u32 = 0x6f70_a0c0;
/// AI 块注册宿主（VM 名带：同名块但 ecx 恒空桩派发器）。
pub const FN_AI_BAND_HOST: u32 = 0x6f6f_5d00;

/// 注册站域界（零桥实测：主块 0x6f1e9a55..0x6f1ef56d、AI 块
/// 0x6f6f5d0d..0x6f6fc1d5）。
pub const MAIN_BAND: (u32, u32) = (0x6f1e_9a55, 0x6f1e_f56d);
pub const AI_BAND: (u32, u32) = (0x6f6f_5d0d, 0x6f6f_c1d5);
/// 双块站数（**本刀机械复算勘正**：档录 v3 探针漏 6 名——Load{Boolean,
/// Integer,Real,Str}+GetTournamentFinish{NowRule,SoonTimeRemaining} 双块各 6
/// 站；实测主 1167/AI 1291（站口径=注册块起点 68 push 位；1161+6=1167 闭环）。名集结构维持：主⊆AI、仅 AI 124 名、AI 块 fn
/// 恒空桩——探针漏计不改结构结论，全表以 e0211-natives.txt+本勘正为准）。
pub const MAIN_BAND_SITES: usize = 1167;
pub const AI_BAND_SITES: usize = 1291;
pub const AI_ONLY_NAMES: usize = 124;

/// 分发表节点布局（TSHashTable GetOrAdd 插入；桶项 0xc）。
pub mod dispatch_node {
    pub const HASH: u32 = 0x4;
    pub const NAME: u32 = 0x18; // intern 名（Ordinal_507）
    pub const FN: u32 = 0x1c;
    pub const RET_CODE: u32 = 0x24;
}

/// 注册器签名扫描的返回型码映射（FUN_6f7e3710：')' 后字母→寄存器位形；
/// B→8/C→3/H→7/I→4/R→5/S→6/V→0）。
pub const fn return_type_code(sig_char: u8) -> Option<u8> {
    match sig_char {
        b'B' => Some(8),
        b'C' => Some(3),
        b'H' => Some(7),
        b'I' => Some(4),
        b'R' => Some(5),
        b'S' => Some(6),
        b'V' => Some(0),
        _ => None,
    }
}

// ===== 抽样 native 锚（档录样本行；全表 2446 行见摘要） =====

/// 档录样本：名→(实现 fn, 签名, 注册站)。
pub const SAMPLE_NATIVES: [(&str, u32, &str, u32); 8] = [
    ("Deg2Rad", 0x6f1d_f360, "(R)R", 0x6f1e_9a55),
    ("CreateTrigger", 0x6f1d_eda0, "()Htrigger;", 0x6f1e_a88d),
    (
        "TriggerAddAction",
        0x6f1f_9010,
        "(Htrigger;C)Htriggeraction;",
        0x6f1e_b0d5,
    ),
    ("Condition", 0x6f1d_b5c0, "(C)Hconditionfunc;", 0x6f1e_a4f5),
    (
        "TriggerRegisterPlayerUnitEvent",
        0x6f1f_9c60,
        "",
        0x6f1e_aaa9,
    ),
    ("ExecuteFunc", 0x6f1e_0650, "(S)V", 0x6f1e_f47d),
    ("GetHandleId", 0x6f1e_27a0, "(Hhandle;)I", 0x6f1e_9bbd),
    ("StartMeleeAI", 0x6f1f_8150, "(Hplayer;S)V", 0x6f1e_f3dd),
];

// ===== 面2/3/4：编译器/VM/触发器带 VA 契约（消费窗对照锚） =====

pub mod compiler {
    /// war3map.j=文本源码现场编译定案（scanner/Compile/Jass 直名）。
    pub const FN_SCRIPT_LOAD: u32 = 0x6f1e_f8b0; // common.j/blizzard.j 装载体
}

pub mod vm {
    /// VM 执行器带 0x6f26-0x6f27。
    pub const FN_CALL_SETUP: u32 = 0x6f27_a3f0; // 调用装配
    pub const FN_ACTION_LOOP: u32 = 0x6f27_a5e0; // 动作环（虚槽 7）
    pub const FN_COND_AGGREGATE: u32 = 0x6f27_9170; // 条件聚合
    pub const FN_PARAM_SLOT_15: u32 = 0x6f27_b9a0; // 15 参槽
    pub const FN_EXEC_BY_NAME: u32 = 0x6f1e_0650; // ExecuteFunc→名→fn
    pub const FN_GET_HANDLE_ID: u32 = 0x6f1e_27a0; // =恒等
}

pub mod trigger {
    /// CTriggerWar3 族 30 槽 RTTI（CTriggerWar3/Execution/Action/Condition）。
    pub const RTTI_FAMILY_SLOTS: u32 = 30;
}
