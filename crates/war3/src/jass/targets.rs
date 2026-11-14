//! JASS 注册器/VM/触发器带 VA 锚常量（E-0210/E-0211 面1：注册站/TLS 槽/双带界址/站数计数）。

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
