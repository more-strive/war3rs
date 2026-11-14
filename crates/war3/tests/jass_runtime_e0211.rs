//! JASS 最小脚本运行闭环验收（E-0211 消费刀·2026-11-13）。
//!
//! 六面：①签名机械解析全表自洽（1291 sig 零失败+返回类双口径对合）；
//! ②native 查询三态（Supported/Unsupported 两因/Unknown）；③已支持调用
//! （GetHandleId 恒等——唯一体级实现，E-0211 面2 FUN_6f1e6ec0=return
//! param_1 定案）；④未支持调用结构化（主带 fn 在档体未转录 / 仅 AI 空桩 /
//! 未注册名）；⑤机械扫描（声明提取+注册表对合+引用计数+语法问题面）；
//! ⑥语料读取与会话单次调用（BootyBay 真档全链+DotA 缺档负例+模拟
//! GameSession 单次调用可记录）。
//!
//! 语料锚（本刀零桥直读实测，与 mapload_e0212 同源提取链）：BootyBay
//! war3map.j 21075B/556 行/UTF-8/CRLF、native 声明 0 条（地图脚本不声明
//! native——声明面在 common.j，E-0197）、`CreateTrigger(` 行命中 13、
//! `GetHandleId(` 行命中 0（⇒ supported 引用=0 锚）。DotA 缺档（E-0212
//! 事实D）。

use std::path::Path;

use war3::jass::{self, NATIVE_NAMES};
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::script_runtime::{
    call_native, native_status, parse_sig, scan_source, CallError, CallOutcome, JassValue,
    NativeStatus, ParamKind, ProbeCall, RetKind, ScanIssue, ScriptRuntime, ScriptSource,
    UnsupportedReason, MAP_SCRIPT_NAME, SUPPORTED_IMPLS,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ===== ① 签名机械解析全表自洽 =====

#[test]
fn sig_parser_full_table_agreement() {
    let mut count = 0usize;
    for entry in jass::natives() {
        let sig = parse_sig(entry.sig)
            .unwrap_or_else(|| panic!("{} sig 解析失败：{:?}", entry.name, entry.sig));
        // 返回类双口径对合（parse_sig ↔ jass::NativeEntry::ret_code 返回型码）。
        let code = entry.ret_code().expect("表内 sig 返回类必可译");
        let got = match sig.ret {
            RetKind::Nothing => 0,
            RetKind::Boolean => 8,
            RetKind::Code => 3,
            RetKind::Handle => 7,
            RetKind::Integer => 4,
            RetKind::Real => 5,
            RetKind::Str => 6,
        };
        assert_eq!(got, code, "{} 返回类码不一致", entry.name);
        count += 1;
    }
    assert_eq!(count, NATIVE_NAMES, "全表遍历数=唯一名总数");
    // 形态锚（E-0211 档录样本+刀14 勘正六名连写形态）。
    let s = parse_sig("(R)R").unwrap();
    assert_eq!(s.params, vec![ParamKind::Real]);
    assert_eq!(s.ret, RetKind::Real);
    let s = parse_sig("()Htrigger;").unwrap();
    assert!(s.params.is_empty());
    assert_eq!(s.ret, RetKind::Handle);
    let s = parse_sig("(Hhashtable;II)B;").unwrap(); // 勘正六名连写形态
    assert_eq!(
        s.params,
        vec![ParamKind::Handle, ParamKind::Integer, ParamKind::Integer]
    );
    assert_eq!(s.ret, RetKind::Boolean);
    let s = parse_sig("(Htrigger;S)V").unwrap();
    assert_eq!(s.params, vec![ParamKind::Handle, ParamKind::Str]);
    assert_eq!(s.ret, RetKind::Nothing);
    // 本刀全表自洽扫描发现的连写形态：S+handle 无分号（AddSpecialEffectLoc）。
    let s = parse_sig("(SHlocation;)Heffect;").unwrap();
    assert_eq!(s.params, vec![ParamKind::Str, ParamKind::Handle]);
    assert_eq!(s.ret, RetKind::Handle);
    // 形外显式 None。
    assert!(parse_sig("(X)I").is_none());
    assert!(parse_sig("R)R").is_none());
}

// ===== ② native 查询三态 =====

#[test]
fn native_status_three_states() {
    // 白名单一致性：SUPPORTED_IMPLS 全在表内且唯一。
    for name in SUPPORTED_IMPLS {
        assert!(jass::native(name).is_some(), "{name} 不在注册表");
    }
    assert_eq!(SUPPORTED_IMPLS, &["GetHandleId"], "体级实现白名单唯一");

    // Supported：GetHandleId（fn=0x6f1e27a0，E-0211 面2 定案体）。
    match native_status("GetHandleId") {
        NativeStatus::Supported { entry } => {
            assert_eq!(entry.fn_va, 0x6f1e_27a0);
            assert_eq!(entry.sig, "(Hhandle;)I");
            assert!(!entry.ai_only);
        }
        other => panic!("GetHandleId 应 Supported：{other:?}"),
    }
    // Unsupported·BodyNotTranscribed：主带 fn 在档（CreateTrigger=0x6f1deda0）。
    match native_status("CreateTrigger") {
        NativeStatus::Unsupported { entry, reason } => {
            assert_eq!(reason, UnsupportedReason::BodyNotTranscribed);
            assert_eq!(entry.fn_va, 0x6f1d_eda0);
            assert_eq!(reason_text(reason), "注册 fn 在档，实现体未取证/未转录");
        }
        other => panic!("CreateTrigger 应 Unsupported·BodyNotTranscribed：{other:?}"),
    }
    // Unsupported·AiStubFn：仅 AI 注册（SetProduce，fn=AI 空桩 0x6f70a0c0）。
    match native_status("SetProduce") {
        NativeStatus::Unsupported {
            entry,
            reason: UnsupportedReason::AiStubFn,
        } => {
            assert!(entry.ai_only);
            assert_eq!(entry.fn_va, jass::AI_STUB_FN);
        }
        other => panic!("SetProduce 应 Unsupported·AiStubFn：{other:?}"),
    }
    // Unknown：不在 1291 表。
    match native_status("NotAJassNative") {
        NativeStatus::Unknown { name } => assert_eq!(name, "NotAJassNative"),
        other => panic!("未注册名应 Unknown：{other:?}"),
    }
}

fn reason_text(r: UnsupportedReason) -> &'static str {
    r.reason()
}

// ===== ③ 已支持调用（GetHandleId 恒等） =====

#[test]
fn call_supported_handle_id_identity() {
    // 恒等：Handle(h) → Integer(h)（体级证据 return param_1，零转换）。
    for h in [0u32, 1, 0x1d40_0c88, u32::MAX] {
        match call_native("GetHandleId", &[JassValue::Handle(h)]).unwrap() {
            CallOutcome::Returned(JassValue::Integer(v)) => assert_eq!(v, h as i32),
            other => panic!("恒等返回：{other:?}"),
        }
    }
    // 参数个数不符（sig=单参）。
    assert_eq!(
        call_native("GetHandleId", &[]),
        Err(CallError::ArityMismatch {
            name: "GetHandleId",
            expected: 1,
            got: 0
        })
    );
    // 参数类不符（Integer 非 Handle；Null 亦不匹配——null 传参语义未取证）。
    assert_eq!(
        call_native("GetHandleId", &[JassValue::Integer(7)]),
        Err(CallError::KindMismatch {
            name: "GetHandleId",
            index: 0,
            expected: ParamKind::Handle,
            got: "integer",
        })
    );
    assert_eq!(
        call_native("GetHandleId", &[JassValue::Null]),
        Err(CallError::KindMismatch {
            name: "GetHandleId",
            index: 0,
            expected: ParamKind::Handle,
            got: "null",
        })
    );
}

// ===== ④ 未支持调用结构化 =====

#[test]
fn call_unsupported_structured() {
    // 主带：参数对合通过后 → Unsupported{entry, fn_va 在档}（CreateTrigger
    // 零参签名——参数对合与白名单判定的顺序证据：零参即过对合）。
    match call_native("CreateTrigger", &[]).unwrap() {
        CallOutcome::Unsupported {
            entry,
            reason: UnsupportedReason::BodyNotTranscribed,
        } => {
            assert_eq!(entry.name, "CreateTrigger");
            assert_eq!(entry.fn_va, 0x6f1d_eda0, "fn_va 须随结果透出（在档契约）");
        }
        other => panic!("{other:?}"),
    }
    // 仅 AI：SetProduce (III)B——三 int 参对合后 → AiStubFn。
    match call_native(
        "SetProduce",
        &[
            JassValue::Integer(1),
            JassValue::Integer(2),
            JassValue::Integer(3),
        ],
    )
    .unwrap()
    {
        CallOutcome::Unsupported {
            entry,
            reason: UnsupportedReason::AiStubFn,
        } => assert_eq!(entry.name, "SetProduce"),
        other => panic!("{other:?}"),
    }
    // 参数对合先于白名单：ExecuteFunc (S)V 传 Integer → KindMismatch
    // （而非 Unsupported）。
    assert!(matches!(
        call_native("ExecuteFunc", &[JassValue::Integer(1)]),
        Err(CallError::KindMismatch { .. })
    ));
    // 参数对合通过后 Unsupported 仍成立（Str 参正确形态）。
    assert!(matches!(
        call_native("ExecuteFunc", &[JassValue::Str("main".into())]),
        Ok(CallOutcome::Unsupported { .. })
    ));
    // 未注册名。
    assert_eq!(
        call_native("FooBar", &[]),
        Err(CallError::UnknownNative("FooBar".to_string()))
    );
}

// ===== ⑤ 机械扫描 =====

#[test]
fn scan_declarations_issues_and_refs() {
    let src = "// 注释行（不产生任何计数）\r\n\
               constant native Deg2Rad takes real returns real\r\n\
               native CreateTrigger takes nothing returns trigger\r\n\
               native NopeNative takes nothing returns nothing\r\n\
               native\r\n\
               function foo takes nothing returns nothing\r\n\
               call CreateTrigger()\r\n\
               set x = GetHandleId( t )\r\n\
               endfunction\r\n\
               local string s = \"CreateTrigger(\" // 字符串内含名（首个 '(' 规则不计）\r\n";
    let report = scan_source(src);
    // 总行数=源码行数（机械口径；本源=10 行）。
    assert_eq!(report.lines, 10);
    assert_eq!(report.source_bytes, src.len());
    // 声明提取：3 成形 + 1 缺名（issue 而非声明）。
    assert_eq!(report.declarations.len(), 3);
    assert_eq!(
        report.declarations[0],
        war3::script_runtime::NativeDecl {
            line: 2,
            name: "Deg2Rad".to_string(),
            constant: true,
        }
    );
    assert_eq!(report.declarations[1].name, "CreateTrigger");
    assert!(!report.declarations[1].constant);
    assert_eq!(report.declarations[2].name, "NopeNative");
    // 问题面：缺名（L5）+未注册（L4 NopeNative）；Deg2Rad/CreateTrigger 在表无 issue。
    assert!(report
        .issues
        .contains(&ScanIssue::MalformedNativeDecl { line: 5 }));
    assert!(report.issues.contains(&ScanIssue::UnregisteredNative {
        line: 4,
        name: "NopeNative".to_string(),
    }));
    assert_eq!(report.issues.len(), 2);
    // 引用计数（token 级）：CreateTrigger×1（L7）、GetHandleId×1（L8）；
    // 字符串字面量内的 "CreateTrigger(" 不计（首个 '(' 前缀=\"CreateTrigger(\"
    // 含 '(' 且首字符为引号→非标识符；L2/L3 声明行无名( token）。
    let refs: Vec<(&&'static jass::NativeEntry, u32)> = report
        .native_refs
        .iter()
        .map(|r| (&r.entry, r.calls))
        .collect();
    let ct = refs.iter().find(|(e, _)| e.name == "CreateTrigger");
    assert_eq!(ct.map(|(_, c)| *c), Some(1), "refs={refs:?}");
    let gh = refs.iter().find(|(e, _)| e.name == "GetHandleId");
    assert_eq!(gh.map(|(_, c)| *c), Some(1));
    assert_eq!(report.native_refs.len(), 2);
}

#[test]
fn scan_clean_source_has_no_issues() {
    let report = scan_source("");
    assert_eq!(report.lines, 0);
    assert!(report.issues.is_empty());
    assert!(report.declarations.is_empty());
    assert!(report.native_refs.is_empty());
}

// ===== ⑥ 语料读取与会话单次调用 =====

/// 外层 war3.mpq 提取 BootyBay 容器字节（mapload_e0212 同源链；内存态）。
fn booty_bay_bytes() -> Vec<u8> {
    let p = Path::new(CORPUS).join("war3.mpq");
    assert!(p.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&p).expect("war3.mpq 开档");
    archive
        .read_file(&CryptTable::new(), b"(2)BootyBay.w3m")
        .expect("BootyBay 提取")
}

#[test]
fn corpus_map_script_read_and_scan() {
    let blob = booty_bay_bytes();
    let tmp = std::env::temp_dir().join("jass_runtime_e0211_bootybay.tmp");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("嵌套开档");
    let _ = std::fs::remove_file(&tmp);

    let runtime = ScriptRuntime::adopt(ScriptRuntime::from_map(&mut map));
    let report = runtime
        .scan_report()
        .expect("BootyBay war3map.j 在档可扫描");
    // 语料锚（零桥直读实测）：21075B/556 行。
    assert_eq!(report.source_bytes, 21_075);
    assert_eq!(report.lines, 556);
    // 地图脚本不声明 native（声明面在 common.j）——语料实测锚。
    assert!(report.declarations.is_empty(), "{:?}", report.declarations);
    // 注册表对合：零 UnregisteredNative（引擎编译器可接受的必要条件）。
    assert!(report
        .issues
        .iter()
        .all(|i| !matches!(i, ScanIssue::UnregisteredNative { .. })));
    // 引用计数：CreateTrigger 行命中基线 13（token 级 ≥ 行级子串口径）。
    let ct = report
        .native_refs
        .iter()
        .find(|r| r.entry.name == "CreateTrigger")
        .expect("BootyBay 必引用 CreateTrigger");
    assert!(ct.calls >= 13, "CreateTrigger 引用 {} < 13", ct.calls);
    // GetHandleId 零引用 ⇒ supported 引用=0（语料实测锚）。
    assert!(report
        .native_refs
        .iter()
        .all(|r| r.entry.name != "GetHandleId"));
}

#[test]
fn corpus_dota_script_absent() {
    // DotA 缺档负例（E-0212 事实D：六图五命中，DotA 未命中）。
    let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
    assert!(p.exists(), "缺基准语料 DotA v6.83d.w3x");
    let tmp = std::env::temp_dir().join("jass_runtime_e0211_dota.tmp");
    std::fs::write(&tmp, std::fs::read(&p).unwrap()).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("嵌套开档");
    let _ = std::fs::remove_file(&tmp);
    assert!(
        !map.contains(MAP_SCRIPT_NAME) || {
            // contains=hash 口径；Absent 判定以 read 结果为准（MapArchive 文档）。
            map.read(MAP_SCRIPT_NAME).is_err()
        }
    );
    match ScriptRuntime::from_map(&mut map) {
        ScriptSource::Absent => {}
        other => panic!("DotA war3map.j 应 Absent：{other:?}"),
    }
}

#[test]
fn not_utf8_script_is_structured_not_lossy() {
    // 非 UTF-8 字节：显式 NotUtf8（不 lossy 改字节——编码面未取证，如实失败）。
    let bad: &[u8] = b"// \xd6\xd0\xce\xc4 native Foo takes nothing returns nothing";
    match ScriptRuntime::from_map_script_bytes(bad) {
        ScriptSource::NotUtf8 { bytes } => assert_eq!(bytes, bad.len()),
        other => panic!("{other:?}"),
    }
}

/// 模拟 GameSession 侧（会话持有脚本运行时，对局建立后调用一次并保留记录）。
/// game_session.rs（P2 纵向窗2 在途）的 GameSession 已持 war3map.j 字节面——
/// 未来经 [`ScriptRuntime::from_map_script_bytes`] 一行接入，本测试钉定接点形状。
struct SessionProbe {
    script: ScriptRuntime,
    record: Option<war3::script_runtime::SessionRecord>,
}

impl SessionProbe {
    fn new(script: ScriptRuntime) -> Self {
        SessionProbe {
            script,
            record: None,
        }
    }

    fn tick_once(&mut self) -> war3::script_runtime::SessionRecord {
        self.record = Some(self.script.invoke_once());
        self.record.clone().unwrap()
    }
}

#[test]
fn session_invoke_once_records_scanned_summary() {
    let blob = booty_bay_bytes();
    let tmp = std::env::temp_dir().join("jass_runtime_e0211_sess.tmp");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("嵌套开档");
    let _ = std::fs::remove_file(&tmp);

    let mut session = SessionProbe::new(ScriptRuntime::adopt(ScriptRuntime::from_map(&mut map)));
    let record = session.tick_once();
    match &record.outcome {
        war3::script_runtime::SessionOutcome::Scanned(s) => {
            // 摘要与扫描报告对合（可记录结果=数字可复核）。
            let report = session.script.scan_report().unwrap();
            assert_eq!(s.source_bytes, report.source_bytes);
            assert_eq!(s.lines, report.lines);
            assert_eq!(s.native_declarations, report.declarations.len());
            assert_eq!(
                s.native_call_refs,
                report.native_refs.iter().map(|r| r.calls).sum::<u32>()
            );
            assert_eq!(s.distinct_natives_referenced, report.native_refs.len());
            // BootyBay：GetHandleId 零引用 ⇒ supported=0、unsupported=全额。
            assert_eq!(s.supported_call_refs, 0);
            assert_eq!(s.unsupported_call_refs, s.native_call_refs);
            assert!(s.native_call_refs > 0, "BootyBay 脚本必有 native 引用");
            // 受控探测：GetHandleId 恒等真调用（唯一体级实现痕迹）。
            assert_eq!(
                s.probe,
                ProbeCall {
                    native: "GetHandleId",
                    arg: 0,
                    returned: 0,
                }
            );
        }
        other => panic!("BootyBay 会话应 Scanned：{other:?}"),
    }
}

#[test]
fn session_invoke_once_no_script_states() {
    // 未装载（empty）与缺档（Absent）各自如实记录。
    let mut rt = ScriptRuntime::empty();
    let rec = rt.invoke_once();
    assert_eq!(
        rec.outcome,
        war3::script_runtime::SessionOutcome::NoScript {
            reason: war3::script_runtime::NoScriptReason::Absent,
            bytes: 0,
        }
    );
    let mut session = SessionProbe::new(ScriptRuntime::adopt(ScriptSource::Absent));
    let rec = session.tick_once();
    assert!(matches!(
        rec.outcome,
        war3::script_runtime::SessionOutcome::NoScript { bytes: 0, .. }
    ));
}

#[test]
fn runtime_call_dispatch_passthrough() {
    // 会话侧调用点（ScriptRuntime::call 薄透传）：已支持与未支持各一。
    let mut rt = ScriptRuntime::empty();
    assert!(matches!(
        rt.call("GetHandleId", &[JassValue::Handle(42)]),
        Ok(CallOutcome::Returned(JassValue::Integer(42)))
    ));
    assert!(matches!(
        rt.call("CreateTrigger", &[]),
        Ok(CallOutcome::Unsupported { .. })
    ));
    assert_eq!(
        rt.call("Nope", &[]),
        Err(CallError::UnknownNative("Nope".to_string()))
    );
}

// ===== ⑦ 编译器错误码锚与返回类对合（E-0211 增补J1 错误表消费刀） =====

#[test]
fn call_error_compile_code_anchors() {
    use war3::script_runtime::{
        ERR_INVALID_ARGUMENT_COUNT, ERR_INVALID_ARGUMENT_TYPE, ERR_UNREGISTERED_NATIVE,
    };
    // 未注册名→0x2f（编译器查注册表语义面；扫描声明面同锚）。
    let e = call_native("NoSuchNative", &[]).unwrap_err();
    assert!(matches!(e, CallError::UnknownNative(_)));
    assert_eq!(e.compile_code(), Some(ERR_UNREGISTERED_NATIVE));
    // 参数个数不符→0x25（'invalid number of arguments in call'）。
    let e = call_native("GetHandleId", &[]).unwrap_err();
    assert!(matches!(e, CallError::ArityMismatch { .. }));
    assert_eq!(e.compile_code(), Some(ERR_INVALID_ARGUMENT_COUNT));
    // 参数类不符→0x24（"invalid argument type '%s' in call"）。
    let e = call_native("GetHandleId", &[JassValue::Integer(1)]).unwrap_err();
    assert!(matches!(e, CallError::KindMismatch { .. }));
    assert_eq!(e.compile_code(), Some(ERR_INVALID_ARGUMENT_TYPE));
    // 三码↔引擎错误表模板闭合（jass::compiler 契约交叉验证）。
    for code in [
        ERR_UNREGISTERED_NATIVE,
        ERR_INVALID_ARGUMENT_TYPE,
        ERR_INVALID_ARGUMENT_COUNT,
    ] {
        let text = jass::compiler::error_text(code).expect("码在 49 行表内");
        assert!(text.contains("on line %d"), "{text}");
    }
    assert_eq!(
        jass::compiler::error_text(ERR_UNREGISTERED_NATIVE),
        Some("unregistered native function on line %d")
    );
    // 防御面（SigUnparsed/RetMismatch）无引擎码锚=compile_code None：SigUnparsed
    // 正常不可达（全表 1291 sig 自洽由 ① 钉定），RetMismatch 不变量由下测钉定。
}

#[test]
fn supported_impls_ret_kind_invariant() {
    // 白名单全员：按 sig 机械构造样本参数→调用→返回值类必须匹配 sig 返回类
    // （RetMismatch 防御面不变量；引擎侧锚=注册器返回型码入分发表节点 +0x24）。
    fn sample(kind: ParamKind) -> JassValue {
        match kind {
            ParamKind::Boolean => JassValue::Boolean(true),
            ParamKind::Code => JassValue::Code,
            ParamKind::Handle => JassValue::Handle(0),
            ParamKind::Integer => JassValue::Integer(0),
            ParamKind::Real => JassValue::Real(0.0),
            ParamKind::Str => JassValue::Str("".into()),
        }
    }
    for name in SUPPORTED_IMPLS {
        let entry = jass::native(name).expect("白名单成员必在注册表");
        let sig = parse_sig(entry.sig).expect("全表 sig 自洽");
        let args: Vec<JassValue> = sig.params.iter().map(|k| sample(*k)).collect();
        match call_native(name, &args) {
            Ok(CallOutcome::Returned(v)) => {
                assert_eq!(v.ret_kind(), Some(sig.ret), "{name} 返回类对合");
            }
            other => panic!("{name} 白名单调用必须返回值：{other:?}"),
        }
    }
}
