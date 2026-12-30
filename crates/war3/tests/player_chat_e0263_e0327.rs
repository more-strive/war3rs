//! Synthetic headless delivery through the E-0263 §6 matching arm and E-0327
//! B10 internal readback gates. The host registration order is a product contract.

use war3::jass::stream::load_stream;
use war3::script_runtime::boot::{CompiledProgram, RunOutcome};
use war3::script_runtime::compiler::{compile_unit, CompileOptions, SourceFile};
use war3::script_runtime::stream_vm::VmError;
use war3::script_runtime::tick_exec::{PlayerChatError, TickExecDomain};
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::world_runtime::player_trig_geom::trigger_event::EventContextExt;

const SCRIPT: &str = r#"
type trigger extends handle
type player extends handle
type event extends handle
type eventid extends handle
type unit extends handle

globals
    string prefix = "go"
    string messages = ""
    string patterns = ""
    eventid observed_event = null
    trigger observed_trigger = null
    player observed_player = null
    unit observed_unit = null
    integer trace = 0
    integer literal_message_reads = 0
    integer literal_pattern_reads = 0
endglobals

function Capture takes nothing returns nothing
    set messages = messages + "[" + GetEventPlayerChatString() + "]"
    set patterns = patterns + "[" + GetEventPlayerChatStringMatched() + "]"
    set observed_event = GetTriggerEventId()
    set observed_trigger = GetTriggeringTrigger()
    if GetEventPlayerChatString() == "go now!" then
        set literal_message_reads = literal_message_reads + 1
    endif
    if GetEventPlayerChatStringMatched() == "go now!" then
        set literal_pattern_reads = literal_pattern_reads + 1
    endif
endfunction

function First takes nothing returns nothing
    call Capture()
    set trace = trace * 10 + 1
endfunction

function Second takes nothing returns nothing
    call Capture()
    set trace = trace * 10 + 2
endfunction

function WithMissingSenderContext takes nothing returns nothing
    call Capture()
    set observed_player = GetTriggerPlayer()
endfunction

function ObserveOuter takes nothing returns nothing
    call Capture()
    set observed_player = GetTriggerPlayer()
    set observed_unit = GetTrainedUnit()
endfunction

function ObserveMessage takes nothing returns string
    return GetEventPlayerChatString()
endfunction

function ObservePattern takes nothing returns string
    return GetEventPlayerChatStringMatched()
endfunction

function Arm takes nothing returns nothing
    local trigger first = CreateTrigger()
    local trigger second = CreateTrigger()
    local string pattern = prefix + " now"
    call TriggerAddAction(first, function First)
    call TriggerAddAction(second, function Second)
    call TriggerRegisterPlayerChatEvent(first, Player(2), "go now!", true)
    call TriggerRegisterPlayerChatEvent(second, Player(2), pattern, false)
    call TriggerRegisterPlayerChatEvent(first, Player(2), "o", false)
    call TriggerRegisterPlayerChatEvent(first, Player(4), "go", true)
    call TriggerRegisterPlayerChatEvent(second, Player(5), "", true)
endfunction

function ArmContext takes nothing returns nothing
    local trigger broken = CreateTrigger()
    local trigger disabled = CreateTrigger()
    call TriggerAddAction(broken, function WithMissingSenderContext)
    call TriggerAddAction(disabled, function Second)
    call DisableTrigger(disabled)
    call TriggerRegisterPlayerChatEvent(broken, Player(2), "go", true)
    call TriggerRegisterPlayerChatEvent(disabled, Player(2), "go", true)
endfunction

function ArmNullPattern takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function First)
    call TriggerRegisterPlayerChatEvent(t, Player(2), "go", true)
    call TriggerRegisterPlayerChatEvent(t, Player(2), null, true)
endfunction
"#;

fn with_chat_program(test: impl FnOnce(&CompiledProgram<'_>, &mut TickExecDomain)) {
    let compiled = compile_unit(
        &[SourceFile {
            name: "chat.j",
            text: SCRIPT,
        }],
        &CompileOptions {
            is_native: &|name| war3::jass::native(name).is_some(),
        },
    )
    .unwrap();
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    let loaded = load_stream(&compiled.words, &|index| {
        compiled.symbol_names.get(index as usize).cloned()
    })
    .unwrap();
    let program = CompiledProgram {
        words: &compiled.words,
        loaded: &loaded,
        symbol_names: &compiled.symbol_names,
    };
    let mut domain = TickExecDomain::new();
    run(&mut domain, &program, "<init>");
    test(&program, &mut domain);
}

fn run(domain: &mut TickExecDomain, program: &CompiledProgram<'_>, name: &str) -> Option<i32> {
    match domain.run_named(program, name) {
        RunOutcome::Ran { result, .. } => result.unwrap().return_value,
        other => panic!("{name}: {other:?}"),
    }
}

fn global(domain: &TickExecDomain, name: &str) -> i32 {
    domain.global(name).unwrap().value
}

fn assert_chat_log(
    domain: &TickExecDomain,
    program: &CompiledProgram<'_>,
    messages: &str,
    patterns: &str,
) {
    for (name, expected) in [("messages", messages), ("patterns", patterns)] {
        assert_eq!(
            domain
                .string_text(program.symbol_names, global(domain, name))
                .as_deref(),
            Some(expected),
            "{name}",
        );
    }
}

#[test]
fn submitted_chat_matches_and_dispatches_each_registration() {
    with_chat_program(|program, domain| {
        run(domain, program, "Arm");

        let report = domain.emit_player_chat(program, 2, "go now!").unwrap();
        assert_eq!(report.sender_slot, 2);
        assert_eq!(
            report
                .matches
                .iter()
                .map(|m| m.registration_seq)
                .collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert_eq!(report.matches[0].trigger, report.matches[2].trigger);
        assert!(
            report.matches[1].pattern_id >= war3::script_runtime::stream_vm::RUNTIME_STRING_BASE
        );
        for hit in &report.matches {
            assert!(matches!(hit.outcome, DispatchOutcome::Fired(r) if r.eval_passed));
            assert!(matches!(hit.action_runs.as_slice(), [(_, Ok(_))]));
        }
        assert_eq!(global(domain, "trace"), 121);
        assert_eq!(global(domain, "literal_message_reads"), 3);
        assert_eq!(global(domain, "literal_pattern_reads"), 1);
        assert_eq!(global(domain, "observed_event"), 0x60);
        assert_eq!(
            global(domain, "observed_trigger"),
            report.matches[2].trigger
        );
        assert_chat_log(
            domain,
            program,
            "[go now!][go now!][go now!]",
            "[go now!][go now][o]",
        );

        let report = domain.emit_player_chat(program, 2, "say go now").unwrap();
        assert_eq!(
            report
                .matches
                .iter()
                .map(|m| m.registration_seq)
                .collect::<Vec<_>>(),
            [2, 3]
        );
        assert_eq!(global(domain, "trace"), 12121);
        assert_chat_log(
            domain,
            program,
            "[go now!][go now!][go now!][say go now][say go now]",
            "[go now!][go now][o][go now][o]",
        );

        assert!(domain
            .emit_player_chat(program, 1, "go")
            .unwrap()
            .matches
            .is_empty());
        let other_player = domain.emit_player_chat(program, 4, "go").unwrap();
        assert_eq!(other_player.matches[0].registration_seq, 4);
        assert_eq!(other_player.matches.len(), 1);

        assert!(domain
            .emit_player_chat(program, 5, "")
            .unwrap()
            .matches
            .is_empty());
        assert_eq!(global(domain, "trace"), 121211);
        let empty_pattern = domain.emit_player_chat(program, 5, "hello").unwrap();
        assert_eq!(empty_pattern.matches[0].registration_seq, 5);
        assert_eq!(global(domain, "trace"), 1212112);
        assert_eq!(global(domain, "literal_message_reads"), 3);
        assert_eq!(global(domain, "literal_pattern_reads"), 1);
        assert_chat_log(
            domain,
            program,
            "[go now!][go now!][go now!][say go now][say go now][go][hello]",
            "[go now!][go now][o][go now][o][go][]",
        );

        assert_eq!(run(domain, program, "ObserveMessage"), Some(0));
        assert_eq!(run(domain, program, "ObservePattern"), Some(0));
    });
}

#[test]
fn chat_restores_outer_context_after_vm_error_and_disabled_gate() {
    with_chat_program(|program, domain| {
        run(domain, program, "ArmContext");
        let message = domain.core.strings.intern("outer message");
        let pattern = domain.core.strings.intern("outer");
        let mut outer_ctx = EventContextExt {
            slot2_triggering_trigger: 345,
            ..EventContextExt::default()
        };
        assert!(outer_ctx.forward_player_chat_0x80260(
            "outer message",
            message,
            "outer",
            pattern,
            false
        ));
        domain.core.player_trig_geom_mut().triggers.event_ctx = outer_ctx.clone();
        domain.core.set_event_ctx(0x80222, 456);
        domain.core.set_ctx_slot3(789);

        let report = domain.emit_player_chat(program, 2, "go").unwrap();
        assert_eq!(report.matches.len(), 2);
        assert!(
            matches!(report.matches[0].action_runs.as_slice(), [(_, Err(VmError::NativeUnsupported { name, .. }))] if name == "GetTriggerPlayer")
        );
        assert!(
            matches!(report.matches[1].outcome, DispatchOutcome::Fired(r) if !r.kind_gate_open)
        );
        assert!(report.matches[1].action_runs.is_empty());
        assert_chat_log(domain, program, "[go]", "[go]");
        assert_eq!(domain.core.player_trig_geom().triggers.event_ctx, outer_ctx);

        run(domain, program, "ObserveOuter");
        assert_chat_log(domain, program, "[go][outer message]", "[go][outer]");
        assert_eq!(global(domain, "observed_event"), 0x60);
        assert_eq!(global(domain, "observed_trigger"), 345);
        assert_eq!(global(domain, "observed_player"), 789);
        assert_eq!(global(domain, "observed_unit"), 456);
    });
}

#[test]
fn chat_rejects_unusable_input_before_dispatch() {
    with_chat_program(|program, domain| {
        run(domain, program, "ArmNullPattern");
        assert_eq!(
            domain.emit_player_chat(program, -1, "go"),
            Err(PlayerChatError::InvalidSenderSlot(-1))
        );
        assert_eq!(
            domain.emit_player_chat(program, i32::MAX, "go"),
            Err(PlayerChatError::InvalidSenderSlot(i32::MAX))
        );
        assert_eq!(
            domain.emit_player_chat(program, 2, "g\0o"),
            Err(PlayerChatError::MessageContainsNul)
        );
        assert_eq!(
            domain.emit_player_chat(program, 2, "go"),
            Err(PlayerChatError::PatternUnavailable {
                registration_seq: 2,
                pattern_id: 0
            })
        );
        assert_eq!(global(domain, "trace"), 0);
        assert_chat_log(domain, program, "", "");
    });
}
