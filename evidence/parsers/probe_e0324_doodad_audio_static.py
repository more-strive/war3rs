# probe_e0324_doodad_audio_static.py -- E-0324 静态探针（D1-EV 纯取证窗，2026-12-02）
#   覆盖：Q1 机械名表对齐（可破坏物/可跟踪物/装饰物 33 缺口 + 声音/音乐 33 common.j / 37 全表缺口 + 跨族/交叉 12 名）
#        Q2 CDestructable / CDoodads / CTrackable 静态指令钉、vtable 槽表、常量与特殊字面量
#        Q3 CSound / CSoundInternal(0x1d4) / SndDef / 音乐 / 音量组 / AbilitySound / TriggerWaitForSound 静态指令钉
#   零桥、只读盘面文件（Game.dll + crates/war3/src/jass/native_table.rs）；双跑同 SHA-256。
# 用法：python -I evidence/parsers/probe_e0324_doodad_audio_static.py [Game.dll] [native_table.rs]
import hashlib
import os
import re
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

GAME_DLL_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def load_pe(path):
    data = open(path, "rb").read()
    e = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, e + 6)[0]
    optsz = struct.unpack_from("<H", data, e + 20)[0]
    base = struct.unpack_from("<I", data, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vsize, raw, rsize))
    return data, base, secs


def va2off(secs, va):
    for _, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def r32(data, secs, va):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} not in file"
    return struct.unpack_from("<I", data, off)[0]


def rf32(data, secs, va):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} not in file"
    return struct.unpack_from("<f", data, off)[0]


def rstr(data, secs, va, maxlen=96):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} not in file"
    return data[off : off + maxlen].split(b"\0", 1)[0].decode("ascii", "replace")


def disasm_one(md, data, secs, va):
    off = va2off(secs, va)
    assert off is not None, f"VA 0x{va:08x} not in file"
    ins = next(md.disasm(data[off : off + 16], va))
    return f"{ins.mnemonic} {ins.op_str}".strip()


def family(name, ai_only):
    has = lambda k: k in name
    sl = name.startswith("Save") or name.startswith("Load")
    if ai_only:
        return "AI 专属（仅 AI 块注册）"
    if has("AI"):
        return "AI 入口/难度"
    if sl and name.endswith("Handle"):
        return "存档句柄序列化（Save/Load*Handle）"
    if (
        has("Stored")
        or name.startswith(("Store", "HaveStored", "GetStored", "Flush", "RemoveSaved"))
        or has("GameCache")
        or has("Hashtable")
        or (sl and name.endswith(("Boolean", "Integer", "Real", "Str")))
    ):
        return "游戏缓存/同步存储/哈希表"
    if has("Quest") or has("Leaderboard") or has("Multiboard"):
        return "任务/排行榜/多面板"
    if has("Hero"):
        return "英雄"
    if has("Ability") or has("Spell") or has("Skill"):
        return "技能/能力"
    if has("Item"):
        return "物品"
    if has("Tech") or has("Upgrad"):
        return "科技升级"
    if has("TimeOfDay") or has("DayNight") or has("SkyModel"):
        return "昼夜/天空"
    if has("Weather") or has("Lightning") or has("Effect"):
        return "天气/闪电/特效"
    if has("Fog") or has("Visib"):
        return "战争迷雾/可见性"
    if has("Destructable") or has("Trackable") or has("Doodad"):
        return "可破坏物/可跟踪物/装饰物"
    if has("Sound") or has("Music") or has("Speech"):
        return "声音/音乐"
    if has("Dialog") or has("Text") or has("Message"):
        return "对话/文本"
    if has("Image"):
        return "图像"
    if has("Camera"):
        return "镜头"
    if has("Timer") or has("Time"):
        return "计时器/时间"
    if has("Trigger") or has("Event") or has("Condition") or has("BoolExpr") or name == "Filter":
        return "触发器/条件/事件"
    if has("Order"):
        return "命令/订单"
    if has("Select"):
        return "选择"
    if has("Widget") or has("Life") or has("Mana"):
        return "生命值/法力/血条"
    if has("Terrain") or has("Pathable") or has("Water"):
        return "地形/可通行/水面"
    if has("Unit"):
        return "单位"
    if has("Player"):
        return "玩家"
    if has("Group") or has("Location") or has("Rect") or has("Region"):
        return "组/点/矩形/区域"
    if has("Game") or has("Sync") or has("Save") or has("Load") or has("Pause") or has("Restart"):
        return "对局流程/存读档"
    if has("MapFlag") or has("Cheat") or has("Preload") or name.startswith("Debug"):
        return "地图标志/作弊/预载"
    return "其他（基础类型/句柄/杂项）"


def parse_native_table(path):
    src = open(path, encoding="utf-8").read()
    entries = {}
    for m in re.finditer(
        r'n\(\s*"([^"]+)"\s*,\s*"([^"]*)"\s*,\s*0x([0-9a-fA-F_]+)\s*,\s*(true|false)\s*,?\s*\)',
        src,
    ):
        entries[m.group(1)] = (int(m.group(3).replace("_", ""), 16), m.group(2), m.group(4) == "true")
    return entries


def main():
    root = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    dll_path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(root, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
    nt_path = sys.argv[2] if len(sys.argv) > 2 else os.path.join(root, "crates", "war3", "src", "jass", "native_table.rs")

    data, base, secs = load_pe(dll_path)
    dll_sha = hashlib.sha256(data).hexdigest()
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    passed = 0
    failed = 0

    def chk(cond, msg):
        nonlocal passed, failed
        if cond:
            passed += 1
            print(f"  [PASS] {msg}")
        else:
            failed += 1
            print(f"  [FAIL] {msg}")

    print("# E-0324 静态取证摘要（D1-EV：可破坏物/可跟踪物/装饰物 33 ＋ 声音/音乐 33/37 ＋ 跨族 4）")
    print(f"Game.dll sha256={dll_sha} ImageBase=0x{base:08x}")
    chk(dll_sha == GAME_DLL_SHA256, "Game.dll SHA-256 matches baseline e04d1716...")

    # ===== §1 Q1 机械名表对齐 =====
    print("\n## §1 Q1 机械名表对齐（native_table.rs × family()）")
    entries = parse_native_table(nt_path)
    chk(len(entries) == 1291, f"native_table.rs entries == 1291 (got {len(entries)})")

    doodad_all = sorted(k for k, (_, _, ai) in entries.items() if family(k, ai) == "可破坏物/可跟踪物/装饰物")
    audio_all = sorted(k for k, (_, _, ai) in entries.items() if family(k, ai) == "声音/音乐")
    doodad_armed = ["TriggerRegisterTrackableHitEvent", "TriggerRegisterTrackableTrackEvent"]
    audio_armed = [
        "ConvertSoundType",
        "CreateMIDISound",
        "CreateSoundFromLabel",
        "KillSoundWhenDone",
        "NewSoundEnvironment",
        "SetMapMusic",
        "StartSound",
        "StopSound",
    ]
    audio_non_common = [
        "ClearStackedSound",
        "ClearStackedSoundRect",
        "SetStackedSound",
        "SetStackedSoundRect",
    ]
    doodad_gap = [k for k in doodad_all if k not in doodad_armed]
    audio_gap_all = [k for k in audio_all if k not in audio_armed]
    audio_gap_common = [k for k in audio_gap_all if k not in audio_non_common]
    cross_extras = [
        "GetAbilitySound",
        "GetAbilitySoundById",
        "VolumeGroupSetVolume",
        "VolumeGroupReset",
    ]

    chk(len(doodad_all) == 35 and len(doodad_gap) == 33, f"DOODAD family 35|2|33 (all={len(doodad_all)} gap={len(doodad_gap)})")
    chk(len(audio_all) == 45 and len(audio_gap_all) == 37 and len(audio_gap_common) == 33,
        f"AUDIO family common.j=41|8|33 full=45|8|37 (all={len(audio_all)} gap_all={len(audio_gap_all)} gap_common={len(audio_gap_common)})")
    chk("PlaySound" not in entries, "PlaySound is BJ wrapper (not in NATIVE_TABLE)")

    def roster_sha1(names):
        s = "\n".join(f"{k}|0x{entries[k][0]:08x}|{entries[k][1]}" for k in names)
        return hashlib.sha1(s.encode("utf-8")).hexdigest()

    sha_d33 = roster_sha1(doodad_gap)
    sha_a33 = roster_sha1(audio_gap_common)
    sha_a37 = roster_sha1(audio_gap_all)
    sha_c66 = roster_sha1(doodad_gap + audio_gap_common)
    sha_c70 = roster_sha1(doodad_gap + audio_gap_all)
    sha_x4 = roster_sha1(cross_extras)
    print(f"ROSTER_SHA1 doodad_33={sha_d33}")
    print(f"ROSTER_SHA1 audio_33_common={sha_a33}")
    print(f"ROSTER_SHA1 audio_37_full={sha_a37}")
    print(f"ROSTER_SHA1 combined_66_common={sha_c66}")
    print(f"ROSTER_SHA1 combined_70_full={sha_c70}")
    print(f"ROSTER_SHA1 cross_extras_4={sha_x4}")

    print("\n### §1.1 DOODAD 33 未转录名表 + 2 已落交叉")
    for k in doodad_gap:
        va, sig, _ = entries[k]
        print(f"  DOODAD_GAP {k:34s} 0x{va:08x} {sig}")
    for k in doodad_armed:
        va, sig, _ = entries[k]
        print(f"  DOODAD_ARM {k:34s} 0x{va:08x} {sig}")

    print("\n### §1.2 AUDIO 37 未转录名表（33 common.j + 4 非 common.j）+ 8 已落交叉 + 4 跨族")
    for k in audio_gap_all:
        va, sig, _ = entries[k]
        tag = "AUDIO_GAP_COMMON" if k in audio_gap_common else "AUDIO_GAP_NONCMN"
        print(f"  {tag:16s} {k:34s} 0x{va:08x} {sig}")
    for k in audio_armed:
        va, sig, _ = entries[k]
        print(f"  {'AUDIO_ARM':16s} {k:34s} 0x{va:08x} {sig}")
    for k in cross_extras:
        va, sig, _ = entries[k]
        print(f"  {'CROSS_EXTRA':16s} {k:34s} 0x{va:08x} {sig}")

    # ===== §2 Q2 静态指令钉、vtable、常量、字面量 =====
    print("\n## §2 Q2 可破坏物 / 装饰物 / 可跟踪物 静态指令钉与常量")
    q2_consts = [
        (0x6FB5943C, 0x3C8EFA35, "DEG2RAD = pi/180"),
        (0x6FB593EC, 0x3F000000, "HALF = 0.5f (RestoreLife min / Rect center)"),
        (0x6FB59398, 0x3A83126F, "EPS_001 = 0.001f (RestoreLife zero-tol)"),
        (0x6FB593BC, 0x3DCCCCCD, "F32_01 = 0.1f (Destructable init slot)"),
        (0x6F96FC34, 0x3DCCCCCD, "SCALE_MIN = 0.1f"),
        (0x6F97B4A0, 0x41200000, "SCALE_MAX = 10.0f"),
        (0x6F950D84, 0x00000000, "ZERO = 0.0f"),
        (0x6F956678, 0x3A83126F, "EPS_Z = 0.001f (GetZ zero-radius tol)"),
        (0x6F952108, 0x3C000000, "INV_128 = 0.0078125f (GetZ radius/128)"),
    ]
    for va, exp, desc in q2_consts:
        got = r32(data, secs, va)
        chk(got == exp, f"CONST 0x{va:08x} == 0x{exp:08x} ({desc}, f32={rf32(data, secs, va)})")

    q2_strs = [
        (0x6FA5A0D0, "soundon", "CDoodad_SetAnim cmd1"),
        (0x6FA5A0D8, "soundoff", "CDoodad_SetAnim cmd2"),
        (0x6FA5A0E4, "show", "CDoodad_SetAnim cmd3 (clear bit27)"),
        (0x6FA5A0EC, "hide", "CDoodad_SetAnim cmd4 (set bit27)"),
        (0x6F98A390, "death", "CDoodad_SetAnim 5-char prefix soundoff"),
        (0x6F965C00, " ", "CDestructable_ParseAnimStr delim"),
    ]
    for va, exp, desc in q2_strs:
        got = rstr(data, secs, va)
        chk(got == exp, f"STR 0x{va:08x} == {exp!r} ({desc})")

    # CDestructable vtable 0x6fa4ffbc
    vt_dest = 0x6FA4FFBC
    vt_dest_slots = [
        (0x05C, 0x6F0385D0, "PrRelation/Remove tail (E-0292)"),
        (0x080, 0x6F6A1250, "Show (clear +0x20 bit0)"),
        (0x084, 0x6F2197B0, "Hide (set +0x20 bit0)"),
        (0x08C, 0x6F6A11C0, "SetAnimByIndex"),
        (0x090, 0x6F6A1120, "QueueAnimByIndex"),
        (0x0A8, 0x6F471A20, "SetInvulnerable (+0x20 bit3)"),
        (0x0B8, 0x6F6A44C0, "GetPosWrapper (+0x70)"),
        (0x124, 0x6F6A6600, "SetLife (E-0314 0.4f+0.001f)"),
        (0x128, 0x6F6A2FC0, "AddLifeDelta"),
        (0x12C, 0x6F6A4450, "GetLife (FloatMiniB +0x64)"),
        (0x130, 0x6F6A4470, "GetMaxLife (+0x6c)"),
        (0x13C, 0x6F635550, "IsDead (0.0f >= GetLife)"),
        (0x144, 0x6F6A66B0, "SetMaxLifeRaw (+0x6c)"),
        (0x148, 0x6F632A70, "PathingFootprintToggle"),
        (0x14C, 0x6F6334D0, "SetDeadVisualFlag"),
    ]
    for off, exp, desc in vt_dest_slots:
        got = r32(data, secs, vt_dest + off)
        chk(got == exp, f"CDestructable::vt[+0x{off:03x}] == 0x{exp:08x} ({desc})")

    q2_ins = [
        # Create*Destructable* -> DEG2RAD soft-mul + cores
        (0x6F1DDB6B, "push 0x6fb5943c", "CreateDeadDestructable DEG2RAD"),
        (0x6F1DDB88, "call 0x6f6a3600", "CreateDeadDestructable -> core"),
        (0x6F1DDBDB, "call 0x6f6a35d0", "CreateDeadDestructableZ -> core"),
        (0x6F1DDC78, "call 0x6f6a3b50", "CreateDestructable -> core"),
        (0x6F1DDCCB, "call 0x6f6a3b10", "CreateDestructableZ -> core"),
        (0x6F6A3630, "mov edx, 0x6fbb81d4", "CreateDeadDestructable life=0.0f"),
        (0x6F6A35E3, "mov edx, 0x6fbb81d4", "CreateDeadDestructableZ life=0.0f"),
        (0x6F6A37B3, "movss xmm0, dword ptr [ebp - 0x158]", "CreateFull fixedRot check"),
        (0x6F6A3833, "movss xmm2, dword ptr [0x6f97b4a0]", "CreateFull scale max 10.0f"),
        (0x6F6A383B, "movss xmm1, dword ptr [0x6f96fc34]", "CreateFull scale min 0.1f"),
        (0x6F6A387E, "dec eax", "CreateFull numVar-1"),
        (0x6F6A3887, "cmovb eax, dword ptr [ebp + 0x1c]", "CreateFull unsigned variation clamp"),
        (0x6F6A3896, "setae cl", "CreateFull isDead = (0.0f >= life)"),
        # RestoreLife / MaxLife / Life / Show / Invuln / Occluder / Name / TypeId
        (0x6F6A6059, "call dword ptr [eax + 0x13c]", "DestructableRestoreLife dead-only gate"),
        (0x6F6A6080, "movss xmm0, dword ptr [0x6fb59398]", "DestructableRestoreLife eps=0.001f"),
        (0x6F6A60B0, "comiss xmm0, dword ptr [0x6fb593ec]", "DestructableRestoreLife floor=0.5f"),
        (0x6F1E1F87, "call dword ptr [edx + 0x13c]", "GetDestructableLife dead->0.0f gate"),
        (0x6F1E1FCC, "call dword ptr [eax + 0x130]", "GetDestructableMaxLife -> vt+0x130"),
        (0x6F1E1FF4, "call 0x6f6a5240", "GetDestructableName -> SLK cache +0xb4"),
        (0x6F1E2026, "mov eax, dword ptr [eax + 0x40]", "GetDestructableOccluderHeight -> +0x40"),
        (0x6F1E2041, "mov eax, dword ptr [eax + 0x30]", "GetDestructableTypeId -> +0x30"),
        (0x6F1E7884, "shr eax, 3", "IsDestructableInvulnerable -> (+0x20>>3)&1"),
        (0x6F1EFCA3, "push 0x6fbb81d4", "KillDestructable -> vt+0x124(0.0f)"),
        (0x6F1F4A19, "push 0", "SetDestructableAnimation mode=0"),
        (0x6F1F26D9, "push 2", "QueueDestructableAnimation mode=2"),
        (0x6F6A63D8, "movss dword ptr [ecx + 0x5c], xmm0", "SetDestructableAnimationSpeed -> +0x5c"),
        (0x6F1F4B72, "push 1", "SetDestructableMaxLife mode=1 (scale life ratio)"),
        (0x6F1F4BA8, "mov dword ptr [edi + 0x40], ecx", "SetDestructableOccluderHeight write +0x40"),
        (0x6F1F7DEA, "jmp dword ptr [edx + 0x80]", "ShowDestructable(true) -> vt+0x80"),
        (0x6F1F7DF3, "jmp dword ptr [eax + 0x84]", "ShowDestructable(false) -> vt+0x84"),
        (0x6F6A1250, "and dword ptr [ecx + 0x20], 0xfffffffe", "CDest::Show clear bit0"),
        (0x6F2197B0, "or dword ptr [ecx + 0x20], 1", "CDest::Hide set bit0"),
        (0x6F471A29, "or dword ptr [ecx + 0x20], 8", "CDest::SetInvuln(1) set bit3"),
        (0x6F471A31, "and dword ptr [ecx + 0x20], 0xfffffff7", "CDest::SetInvuln(0) clear bit3"),
        # Enum / Event / Order / Rally / Doodad / Trackable
        (0x6F1E01E4, "push 0x6f1df8d0", "EnumDestructablesInRect callback"),
        (0x6F1E215B, "push 0xc", "GetEnumDestructable slot=12"),
        (0x6F1E247B, "push 9", "GetFilterDestructable slot=9"),
        (0x6F1E37F0, "sub eax, 0x80228", "GetOrderTargetDestructable event 0x80228"),
        (0x6F1E37F7, "sub eax, 0x25", "GetOrderTargetDestructable event 0x8024d"),
        (0x6F1E5D3A, "call 0x6f1cefd0", "GetTriggerDestructable deref+validate"),
        (0x6F1E5D41, "sbb eax, eax", "GetTriggerDestructable neg/sbb/and mask"),
        (0x6F1E5E95, "add eax, -7", "GetTriggeringTrackable event_id in {7,8}"),
        (0x6F214D20, "mov eax, 0x2b74726b", "CTrackable 4CC '+trk'"),
        (0x6F25CDE5, "push 0x80207", "TriggerRegisterTrackableHitEvent code 0x80207"),
        (0x6F25CE0E, "push 0x80208", "TriggerRegisterTrackableTrackEvent code 0x80208"),
        (0x6F752AE2, "push 0x6f75e8a0", "CDoodad_FindInRadius qsort cmp"),
        (0x6F76F38A, "cmovne edi, eax", "SetDoodadAnimation nearestOnly->count=1"),
        (0x6F75C755, "and dword ptr [ecx + eax + 0x84], 0xf7ffffff", "CDoodad_SetAnim show clear bit27"),
        (0x6F75C782, "or dword ptr [ecx + eax + 0x84], 0x8000000", "CDoodad_SetAnim hide set bit27"),
    ]
    for va, exp, desc in q2_ins:
        got = disasm_one(md, data, secs, va)
        chk(got == exp, f"INS 0x{va:08x} == '{exp}' ({desc})")

    # ===== §3 Q3 静态指令钉、布局、常量、字面量 =====
    print("\n## §3 Q3 声音 / 音乐 / 音量组 / 技能音效 静态指令钉与常量")
    q3_consts = [
        (0x6F950D8C, 0x3F800000, "ONE = 1.0f (VolumeGroupReset / Pitch no-op)"),
        (0x6F95AD98, 0x40000000, "TWO = 2.0f (SndDef_CalcPitch symmetric RNG)"),
        (0x6FB685C8, 0x3FC00000, "ATTEN_BASE = 1.5f (3D rolloff 1.5^(d/min-1))"),
        (0x6F9517B8, 0x42C80000, "ATTEN_SCALE = 100.0f"),
    ]
    for va, exp, desc in q3_consts:
        got = r32(data, secs, va)
        chk(got == exp, f"CONST 0x{va:08x} == 0x{exp:08x} ({desc}, f32={rf32(data, secs, va)})")

    q3_strs = [
        (0x6F98AF24, "effectSound", "GetAbilitySound* soundType!=1 col"),
        (0x6F98AF30, "effectSoundLooped", "GetAbilitySound* soundType==1 col"),
        (0x6F950B78, "%s_V%d", "PlayMusic* versioned lookup fmt"),
        (0x6F989ECC, ";", "PlayMusic* playlist separator"),
        (0x6F989E44, "Bad sound label", "SoundMgr_CreateSound bad label diag"),
        (0x6F989E54, "Bad file name", "SoundMgr_CreateSound bad file diag"),
        (0x6F989AF4, "master sounds disabled, aborting", "SoundMgr_Start_A master mute diag"),
    ]
    for va, exp, desc in q3_strs:
        got = rstr(data, secs, va)
        chk(got == exp, f"STR 0x{va:08x} == {exp!r} ({desc})")

    state_tbl = [struct.unpack_from("<i", data, va2off(secs, 0x6F988670) + i * 4)[0] for i in range(10)]
    chk(state_tbl == [-1, 0, -1, -1, 1, 3, -1, 2, -1, 0], f"Snd_SetState idx table @ 0x6f988670 == {state_tbl}")

    q3_ins = [
        # CSound type & 4 create paths
        (0x6F214CE0, "mov eax, 0x2b736e64", "CSound 4CC '+snd'"),
        (0x6F1DE802, "call 0x6f21a720", "CreateSound -> CSound::Create"),
        (0x6F1DEA35, "call 0x6f21a720", "CreateSoundFromLabel -> shared CSound::Create(eax=NULL)"),
        (0x6F1DE922, "call 0x6f21a820", "CreateSoundFilenameWithLabel -> CreateWithLabel"),
        (0x6F1DE4AA, "call 0x6f21a980", "CreateMIDISound -> CreateMIDI"),
        (0x6F21A734, "mov ecx, 0x100", "CreateSound stopWhenOutOfRange -> 0x100"),
        (0x6F21A746, "or eax, 1", "CreateSound eaxSetting!=NULL -> bit0=1 (file mode)"),
        (0x6F21A843, "mov ecx, 0x1101", "CreateFilenameWithLabel stopOut=1 -> 0x1101"),
        (0x6F21A849, "mov eax, 0x1001", "CreateFilenameWithLabel stopOut=0 -> 0x1001"),
        (0x6F21A98F, "push 1", "CreateMIDI looping=1 -> CreateFilenameWithLabel(..., NULL)"),
        # CSoundInternal 0x1d4 + SndDef defaults + exclusive gate [+0x13c]
        (0x6F3396C5, "push 0x1d4", "CSoundInternal size == 0x1d4"),
        (0x6F33971F, "test al, 0xbe", "CSoundInternal default flag bit 0x80 if (flags&0xbe)==0"),
        (0x6F3187D7, "mov dword ptr [ecx + 0x2c], 0x7f", "SndDef default volume=127"),
        (0x6F3187DE, "mov dword ptr [ecx + 0x30], 0x3f800000", "SndDef default pitch=1.0f"),
        (0x6F3187EC, "mov dword ptr [ecx + 0x38], 0x64", "SndDef default priority=100"),
        (0x6F318801, "mov dword ptr [ecx + 0x44], 0x447a0000", "SndDef default minDist=1000.0f"),
        (0x6F318808, "mov dword ptr [ecx + 0x48], 0x461c4000", "SndDef default maxDist=10000.0f"),
        (0x6F31880F, "mov dword ptr [ecx + 0x4c], 0x447a0000", "SndDef default distCutoff=1000.0f"),
        (0x6F318816, "mov dword ptr [ecx + 0x50], 0x49742400", "SndDef default distCutoffSq=1e6"),
        (0x6F31882B, "mov dword ptr [ecx + 0x5c], 0x7f", "SndDef default coneOutsideVol=127"),
        (0x6F31884E, "mov dword ptr [ecx + 0x70], 0xffffffff", "SndDef default lastVarIdx=-1"),
        (0x6F31FE2B, "cmova esi, dword ptr [ecx]", "fadeInRate unsigned clamp >= 1"),
        # Property setters & gates
        (0x6F33CF84, "cmp edx, 0xf", "SetSoundChannel range 0..15 unsigned"),
        (0x6F33CF89, "cmp dword ptr [ecx + 0x13c], 0", "SetSoundChannel exclusive SndDef gate"),
        (0x6F33CE04, "mulss xmm0, xmm0", "SetSoundDistanceCutoff precomputes cutoff^2 -> +0x50"),
        (0x6F33D04F, "and ecx, 1", "SetSoundParamsFromLabel preserves old WANT3D bit0"),
        (0x6F33D0B2, "or dword ptr [esi + 0x140], 2", "SetSoundPosition sets dirty bit1 & detaches unit"),
        (0x6F33D0DF, "or dword ptr [esi + 0x140], 0x10", "SetSoundConeOrientation sets dirty bit4"),
        (0x6F33D10A, "or dword ptr [esi + 0x140], 4", "SetSoundVelocity sets dirty bit2"),
        # Volume / Pitch / Duration / Stacked / Wait / Music / VolumeGroup / AbilitySound
        (0x6F16DF21, "cmp ecx, eax", "VolClampOrMap unsigned clamp <= 0x7f"),
        (0x6F173950, "comiss xmm1, xmm0", "SndChan_SetPitch floor 0.001f"),
        (0x6F17396C, "ucomiss xmm0, dword ptr [0x6f950d8c]", "SndChan_SetPitch 1.0f no-op quirk"),
        (0x6F324BD7, "test dword ptr [esi + 0x40], 0x1000", "SndDef_CalcPitch RANDOMPITCH gate"),
        (0x6F322A6A, "and eax, 0xffffdfff", "Snd_FlagsConvert NOECHODELAY clears 0x2000"),
        (0x6F22BBA3, "or dword ptr [ecx + 0x2c], 1", "SetSoundDuration sets cache bit0"),
        (0x6F2155A6, "test al, 1", "GetSoundDuration cache bit0/bit1 state machine"),
        (0x6F33CD65, "cmp ecx, eax", "SetMusicVolume unsigned clamp <= 127"),
        (0x6F33953C, "mov dword ptr [0x6fbe5d80], 0xffffffff", "ClearMapMusic resets index to -1"),
        (0x6F339B1E, "jmp 0x6f33c360", "EndThematicMusic -> ResumeMusic(1)"),
        (0x6F1FB706, "mov edx, 0x3e8", "VolumeGroupSetVolume fadeDuration=1000ms"),
        (0x6F33C353, "cmp esi, 8", "VolumeGroupReset loops 8 groups (0..7)"),
        (0x6F1E1604, "dec dword ptr [ebp + 0xc]", "GetAbilitySound soundType==1 branch"),
        (0x6F1E1633, "dec dword ptr [ebp + 0xc]", "GetAbilitySoundById soundType==1 branch"),
        (0x6F7E3BAB, "mov dword ptr [esi + 0x34], 1", "TriggerWaitForSound sets frame wait state=1"),
        (0x6F7E3BB5, "mov dword ptr [esi + 0x38], ebx", "TriggerWaitForSound stores sound ptr"),
        (0x6F7E3BB8, "mov dword ptr [esi + 0x40], eax", "TriggerWaitForSound stores offset f32"),
    ]
    for va, exp, desc in q3_ins:
        got = disasm_one(md, data, secs, va)
        chk(got == exp, f"INS 0x{va:08x} == '{exp}' ({desc})")

    print(f"\n-- 静态探针自检：{passed}/{passed + failed} PASS (FAIL={failed})")
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
