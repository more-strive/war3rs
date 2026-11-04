//! sound 域测试：播放位/读回三件 / Duration 联动 / 坏柄防御 / 音乐族
//! 无读回面的无回归走查（不炸 + 不污染声源态）。

use crate::{Interp, Value};

const NATIVES: &str = "
native CreateSound takes string f, boolean looping, boolean is3D, boolean stop, integer fin, integer fout, string eax returns sound
native CreateSoundFromLabel takes string label, boolean looping, boolean is3D, boolean stop, integer fin, integer fout returns sound
native SetSoundVolume takes sound s, integer v returns nothing
native SetSoundPitch takes sound s, real p returns nothing
native SetSoundPosition takes sound s, real x, real y, real z returns nothing
native SetSoundDuration takes sound s, integer d returns nothing
native GetSoundDuration takes sound s returns integer
native GetSoundFileDuration takes string f returns integer
native GetSoundIsPlaying takes sound s returns boolean
native GetSoundIsLoading takes sound s returns boolean
native StartSound takes sound s returns nothing
native StopSound takes sound s, boolean kill, boolean fade returns nothing
native KillSoundWhenDone takes sound s returns nothing
native AttachSoundToUnit takes sound s, unit u returns nothing
native SetMapMusic takes string m, boolean r, integer i returns nothing
native PlayMusic takes string m returns nothing
native StopMusic takes boolean fade returns nothing
native ResumeMusic takes nothing returns nothing
native PlayThematicMusic takes string m returns nothing
native EndThematicMusic takes nothing returns nothing
native SetMusicVolume takes integer v returns nothing
native GetAbilitySound takes string a, integer t returns string
";

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

fn bool(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(Value::Int(i)) => *i,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    }
}

#[test]
fn playing_state_toggles_by_start_stop() {
    let it = load(
        "
globals
sound s = null
boolean before = true
boolean mid = false
boolean after = true
boolean loading = true
endglobals
function main takes nothing returns nothing
    set s = CreateSound(\"war3mapImported\\\\hit.wav\", false, false, false, 0, 0, \"\")
    set before = GetSoundIsPlaying(s)
    call StartSound(s)
    set mid = GetSoundIsPlaying(s)
    call StopSound(s, false, false)
    set after = GetSoundIsPlaying(s)
    set loading = GetSoundIsLoading(s)
endfunction
    ",
    );
    assert!(!bool(&it, "before"));
    assert!(bool(&it, "mid"));
    assert!(!bool(&it, "after"));
    assert!(!bool(&it, "loading"), "假设档：恒 false");
}

/// Duration 联动：未设答 0、Set 后读回覆盖值（假设档语义锁）
#[test]
fn duration_set_get_roundtrip() {
    let it = load(
        "
globals
sound s = null
integer unset = -1
integer after = 0
integer file = -1
endglobals
function main takes nothing returns nothing
    set s = CreateSoundFromLabel(\"AbilitySound\", true, false, false, 0, 0)
    set unset = GetSoundDuration(s)
    call SetSoundDuration(s, 5000)
    set after = GetSoundDuration(s)
    set file = GetSoundFileDuration(\"whatever.mp3\")
endfunction
    ",
    );
    assert_eq!(int(&it, "unset"), 0);
    assert_eq!(int(&it, "after"), 5000);
    assert_eq!(int(&it, "file"), 0, "文件时长数据面未接线（假设档）");
}

/// 音乐族 12 件全走一遍：无读回 native，锁「不炸 + 不污染声源态」；
/// KillSoundWhenDone、AttachSoundToUnit(null) 与坏柄路径一并走查
#[test]
fn music_family_and_bad_handles_inert() {
    let it = load(
        "
globals
sound s = null
boolean sPlaying = false
string abilitySnd = \"?\"
endglobals
function main takes nothing returns nothing
    set s = CreateSound(\"a.wav\", true, true, true, 10, 20, \"DefaultEAX\")
    call SetSoundVolume(s, 100)
    call SetSoundPitch(s, 1.5)
    call SetSoundPosition(s, 100.0, 200.0, 300.0)
    call AttachSoundToUnit(s, null)
    call KillSoundWhenDone(s)
    call StartSound(s)
    call SetMapMusic(\"war3mapMusic\\\\Main.mp3\", true, 0)
    call PlayMusic(\"m1.mp3\")
    call PlayMusic(\"m2.mp3\")
    call StopMusic(true)
    call ResumeMusic()
    call PlayThematicMusic(\"t1.mp3\")
    call EndThematicMusic()
    call SetMusicVolume(90)
    // 坏柄全家：不炸、不改播放位
    call StartSound(null)
    call SetSoundVolume(null, 5)
    set sPlaying = GetSoundIsPlaying(s)
    set abilitySnd = GetAbilitySound(\"AHbz\", 0)
endfunction
    ",
    );
    assert!(bool(&it, "sPlaying"), "音乐族/坏柄不污染真声源态");
    match it.global("abilitySnd") {
        Some(Value::Str(s)) => assert!(s.is_empty(), "数据面未接线答空串（假设档）"),
        o => panic!("abilitySnd 应为串，实际 {o:?}"),
    }
}
