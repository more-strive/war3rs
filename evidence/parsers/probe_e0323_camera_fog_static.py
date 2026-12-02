# -*- coding: utf-8 -*-
"""E-0323 静态取证探针：镜头 Camera 37 缺口 ＋ 战争迷雾/可见性 Fog/Visibility 24 缺口 ＝ 61 native（零桥 Capstone）。

用法：
  python -I evidence/parsers/probe_e0323_camera_fog_static.py          # 打印并自检
  python -I evidence/parsers/probe_e0323_camera_fog_static.py --write  # 落盘摘要（需 FAIL=0）
  python -I evidence/parsers/probe_e0323_camera_fog_static.py --check  # 校验盘面摘要字节一致

只读盘面 Game.dll 1.27.0.52240、War3Patch.mpq(Scripts\\common.j) 与 crates/war3/src/jass/native_table.rs，
零 REA job、零 crates/ 行为改动、零 War3.exe 启动或 attach。
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)

from probe_e0308_hero_static import PeImage, GAME_DLL_REL, EXPECTED_GAME_SHA256  # noqa: E402
from probe_e0319_cache_hashtable_static import read_common_j, read_native_table  # noqa: E402

SUMMARY_REL = os.path.join("evidence", "summaries", "e0323-camera-fog-static.txt")

# 与 crates/war3/tests/native_coverage_audit_e0211.rs::family() 机械同构：
# 首命中规则中 ("Fog" || "Visib") 早于 "Camera"，故本窗精确抽取 37 + 24 = 61 未转录名。
CAM_ARMED_9 = [
    "ConvertCameraField",
    "GetCameraBoundMaxX",
    "GetCameraBoundMaxY",
    "GetCameraBoundMinX",
    "GetCameraBoundMinY",
    "GetCameraMargin",
    "SetCameraBounds",
    "SetCameraPosition",
    "SetCameraQuickPosition",
]

FOG_ARMED_5 = [
    "ConvertFogState",
    "ConvertMapVisibility",
    "IsFogEnabled",
    "IsFogMaskEnabled",
    "SetTextTagVisibility",
]

CAM_37 = [
    "AdjustCameraField",
    "CameraSetSmoothingFactor",
    "CameraSetSourceNoise",
    "CameraSetSourceNoiseEx",
    "CameraSetTargetNoise",
    "CameraSetTargetNoiseEx",
    "CameraSetupApply",
    "CameraSetupApplyForceDuration",
    "CameraSetupApplyForceDurationWithZ",
    "CameraSetupApplyWithZ",
    "CameraSetupGetDestPositionLoc",
    "CameraSetupGetDestPositionX",
    "CameraSetupGetDestPositionY",
    "CameraSetupGetField",
    "CameraSetupSetDestPosition",
    "CameraSetupSetField",
    "CreateCameraSetup",
    "GetCameraEyePositionLoc",
    "GetCameraEyePositionX",
    "GetCameraEyePositionY",
    "GetCameraEyePositionZ",
    "GetCameraField",
    "GetCameraTargetPositionLoc",
    "GetCameraTargetPositionX",
    "GetCameraTargetPositionY",
    "GetCameraTargetPositionZ",
    "PanCameraTo",
    "PanCameraToTimed",
    "PanCameraToTimedWithZ",
    "PanCameraToWithZ",
    "ResetToGameCamera",
    "SetCameraField",
    "SetCameraOrientController",
    "SetCameraRotateMode",
    "SetCameraTargetController",
    "SetCinematicCamera",
    "StopCamera",
]

FOG_24 = [
    "CreateFogModifierRadius",
    "CreateFogModifierRadiusLoc",
    "CreateFogModifierRect",
    "DestroyFogModifier",
    "EnableWorldFogBoundary",
    "FogEnable",
    "FogMaskEnable",
    "FogModifierStart",
    "FogModifierStop",
    "GetCustomCampaignButtonVisible",
    "IsFoggedToPlayer",
    "IsLocationFoggedToPlayer",
    "IsLocationVisibleToPlayer",
    "IsUnitFogged",
    "IsUnitVisible",
    "IsVisibleToPlayer",
    "ResetTerrainFog",
    "SetCustomCampaignButtonVisible",
    "SetFogStateRadius",
    "SetFogStateRadiusLoc",
    "SetFogStateRect",
    "SetTerrainFog",
    "SetTerrainFogEx",
    "SetUnitFog",
]

# 域邻接但按 family() 归他族的 native（不计入 61，显式列档防重证/漏证）
ADJACENT_OTHER_FAMILY = [
    ("IsLocationMaskedToPlayer", "玩家"),
    ("IsMaskedToPlayer", "玩家"),
    ("IsUnitMasked", "单位"),
    ("SetCinematicScene", "其他"),
    ("EndCinematicScene", "其他"),
    ("DisplayCineFilter", "其他"),
    ("SetCineFilterTexture", "对话/文本"),
    ("SetCineFilterBlendMode", "其他"),
    ("SetCineFilterDuration", "其他"),
    ("SetCineFilterStartColor", "其他"),
    ("SetCineFilterEndColor", "其他"),
    ("SetCineFilterStartUV", "其他"),
    ("SetCineFilterEndUV", "其他"),
    ("SetCineFilterTexMapFlags", "地图标志/作弊/预载"),
]


def audit_family_match(name, ai_only):
    """镜像 native_coverage_audit_e0211.rs::family() 至 Camera 为止的精确首命中规则。"""
    save_load = name.startswith("Save") or name.startswith("Load")
    if ai_only:
        return "OTHER"
    if "AI" in name:
        return "OTHER"
    if save_load and name.endswith("Handle"):
        return "OTHER"
    if ("Stored" in name or name.startswith("Store") or name.startswith("HaveStored")
            or name.startswith("GetStored") or name.startswith("Flush")
            or name.startswith("RemoveSaved") or "GameCache" in name or "Hashtable" in name
            or (save_load and any(name.endswith(s) for s in ("Boolean", "Integer", "Real", "Str")))):
        return "OTHER"
    if any(k in name for k in ("Quest", "Leaderboard", "Multiboard", "Hero", "Ability", "Spell", "Skill",
                               "Item", "Tech", "Upgrad", "TimeOfDay", "DayNight", "SkyModel",
                               "Weather", "Lightning", "Effect")):
        return "OTHER"
    if "Fog" in name or "Visib" in name:
        return "FOG"
    if any(k in name for k in ("Destructable", "Trackable", "Doodad", "Sound", "Music", "Speech",
                               "Dialog", "Text", "Message", "Image")):
        return "OTHER"
    if "Camera" in name:
        return "CAM"
    return "OTHER"


def read_f32(pe, va):
    return struct.unpack("<f", struct.pack("<I", pe.u32(va)))[0]


def summarize_fn(pe, va, maxb=0x200):
    ins = pe.dis(va, maxb)
    calls = []
    jmps = []
    for a, sz, mn, op, t in ins:
        if mn == "call" and op.startswith("0x"):
            calls.append(int(op, 16))
        elif mn == "jmp" and op.startswith("0x"):
            tgt = int(op, 16)
            if tgt < va or tgt > va + maxb:
                jmps.append(tgt)
    nbytes = (ins[-1][0] + ins[-1][1] - va) if ins else 0
    raw = pe.data[pe.va2off(va):pe.va2off(va) + nbytes]
    return len(ins), nbytes, hashlib.sha1(raw).hexdigest()[:12], calls, jmps


def main():
    lines = []
    emit = lines.append
    n_pass = 0
    n_fail = 0

    def chk(label, cond, detail=""):
        nonlocal n_pass, n_fail
        if cond:
            n_pass += 1
            emit("  [PASS] %s%s" % (label, (" — " + detail) if detail else ""))
        else:
            n_fail += 1
            emit("  [FAIL] %s%s" % (label, (" — " + detail) if detail else ""))

    game_path = os.path.join(ROOT, GAME_DLL_REL)
    pe = PeImage(game_path)
    game_sha = hashlib.sha256(pe.data).hexdigest()

    emit("E-0323 静态取证摘要（镜头 Camera 37 ＋ 战争迷雾/可见性 Fog/Visibility 24 ＝ 61 native）")
    emit("=" * 78)
    emit("[Identity]")
    emit("  Game.dll      : %s" % GAME_DLL_REL)
    emit("  Game.dll size : %d" % len(pe.data))
    emit("  Game.dll sha256: %s" % game_sha)
    chk("Game.dll sha256 matches 1.27.0.52240 baseline", game_sha == EXPECTED_GAME_SHA256)

    cj_src, cj_bytes = read_common_j()
    cj_sha = hashlib.sha256(cj_bytes).hexdigest()
    cj_text = cj_bytes.decode("utf-8", errors="replace")
    cj_map = {}
    for m in re.finditer(r"(?:constant\s+)?native\s+(\w+)\s+takes\s+([^\r\n]+?)\s+returns\s+(\w+)", cj_text):
        cj_map[m.group(1)] = (m.group(2).strip(), m.group(3).strip())
    emit("  common.j src  : %s (%d B, sha256=%s, %d natives)" % (cj_src, len(cj_bytes), cj_sha[:16], len(cj_map)))

    nt_rows = read_native_table()
    nt_map = {r[0]: (r[1], r[2], r[3]) for r in nt_rows}
    emit("  native_table  : %d rows" % len(nt_rows))

    # --- Q1: 机械名表对齐 ---
    emit("")
    emit("[Q1] 机械名表对齐（native_table.rs × family() × common.j）")
    cam_all = sorted([n for n, (_, _, ai) in nt_map.items() if audit_family_match(n, ai) == "CAM"])
    fog_all = sorted([n for n, (_, _, ai) in nt_map.items() if audit_family_match(n, ai) == "FOG"])
    chk("CAM family total == 46", len(cam_all) == 46, "got=%d" % len(cam_all))
    chk("FOG family total == 29", len(fog_all) == 29, "got=%d" % len(fog_all))
    chk("CAM_37 + CAM_ARMED_9 == CAM family (46)", sorted(CAM_37 + CAM_ARMED_9) == cam_all)
    chk("FOG_24 + FOG_ARMED_5 == FOG family (29)", sorted(FOG_24 + FOG_ARMED_5) == fog_all)
    chk("CAM_37 disjoint FOG_24", len(set(CAM_37) & set(FOG_24)) == 0)
    chk("CAM_37 all in common.j", all(n in cj_map for n in CAM_37))
    chk("FOG_24 all in common.j", all(n in cj_map for n in FOG_24))

    # 入口 VA 有序名表 + sha1 钉死
    va_lines_cam = []
    va_lines_fog = []
    emit("")
    emit("  --- CAM 37 有序名表与入口指纹 ---")
    for idx, name in enumerate(CAM_37, 1):
        sig, va, _ = nt_map[name]
        nins, nb, h12, calls, jmps = summarize_fn(pe, va, 0x200)
        va_lines_cam.append("%s:0x%08x:%s" % (name, va, sig))
        tgts = ",".join("0x%08x" % c for c in (calls + jmps)[:4])
        emit("  %2d. %-36s 0x%08x %-24s %3dins/%3dB sha1=%s -> [%s]" % (
            idx, name, va, sig, nins, nb, h12, tgts))

    emit("")
    emit("  --- FOG 24 有序名表与入口指纹 ---")
    for idx, name in enumerate(FOG_24, 1):
        sig, va, _ = nt_map[name]
        nins, nb, h12, calls, jmps = summarize_fn(pe, va, 0x200)
        va_lines_fog.append("%s:0x%08x:%s" % (name, va, sig))
        tgts = ",".join("0x%08x" % c for c in (calls + jmps)[:4])
        emit("  %2d. %-36s 0x%08x %-30s %3dins/%3dB sha1=%s -> [%s]" % (
            idx, name, va, sig, nins, nb, h12, tgts))

    cam_list_sha1 = hashlib.sha1("\n".join(va_lines_cam).encode()).hexdigest()
    fog_list_sha1 = hashlib.sha1("\n".join(va_lines_fog).encode()).hexdigest()
    all_list_sha1 = hashlib.sha1("\n".join(va_lines_cam + va_lines_fog).encode()).hexdigest()
    emit("")
    emit("  CAM_37_VA_SHA1 = %s" % cam_list_sha1)
    emit("  FOG_24_VA_SHA1 = %s" % fog_list_sha1)
    emit("  ALL_61_VA_SHA1 = %s" % all_list_sha1)

    emit("")
    emit("  --- 域邻接但归他族（不计入 61；防漏证/重证） ---")
    for name, fam in ADJACENT_OTHER_FAMILY:
        sig, va, _ = nt_map[name]
        in_cj = "Y" if name in cj_map else "N"
        emit("    %-32s 0x%08x %-24s family=%-10s cj=%s" % (name, va, sig, fam, in_cj))
    chk("adjacent Masked/Cine natives all present in native_table & common.j",
        all(n in nt_map and n in cj_map for n, _ in ADJACENT_OTHER_FAMILY))

    # --- Q2: CCameraWar3 / CCameraSetup 静态钉值 ---
    emit("")
    emit("[Q2] 镜头子系统静态锚点（CCameraWar3 / CCameraSetup / 字段表 / 常量 / 怪癖）")
    # 4CC & Vtables
    tag_cam = pe.u32(0x6f343181)  # mov eax, '+cam'
    tag_cst = pe.u32(0x6f214bb1)  # mov eax, '+cst'
    vt_cam_tag = pe.u32(0x6f98b37c + 0x1c)
    vt_cst_tag = pe.u32(0x6f97020c + 0x1c)
    chk("CCameraWar3 4CC == '+cam' (0x2b63616d)", tag_cam == 0x2b63616d, "0x%08x" % tag_cam)
    chk("CCameraSetup 4CC == '+cst' (0x2b637374)", tag_cst == 0x2b637374, "0x%08x" % tag_cst)
    chk("CCameraWar3 vtable 0x6f98b37c[+0x1c] == 0x6f343450", vt_cam_tag == 0x6f343450)
    chk("CCameraSetup vtable 0x6f97020c[+0x1c] == 0x6f2197e0", vt_cst_tag == 0x6f2197e0)

    # CCameraWar3 10-field clamp bounds (from FUN_6f3428e0)
    bounds_table = [
        (0, "TARGET_DISTANCE", 0x0fc, "float", 0x6fa538b0, 0x6fa538b4, 100.0, 10000.0),
        (1, "FARZ",            0x114, "float", 0x6fa538b8, 0x6fa538bc, 100.0, 10000.0),
        (2, "ANGLE_OF_ATTACK", 0x174, "angle", 0x6fa538e0, 0x6fa538e4, float("-inf"), float("inf")),
        (3, "FIELD_OF_VIEW",   0x144, "angle", 0x6fa538c0, 0x6fa538c4, 20.0, 120.0),  # stored in deg, *pi/180 in init
        (4, "ROLL",            0x18c, "angle", 0x6fa538d0, 0x6fa538d4, float("-inf"), float("inf")),
        (5, "ROTATION",        0x15c, "angle", 0x6fa538d8, 0x6fa538dc, float("-inf"), float("inf")),
        (6, "ZOFFSET",         0x1b4, "float", None,       0x6fa538ec, -4096.0, 4096.0),
        (7, "NEARZ(internal)", 0x12c, "float", 0x6fa538c8, 0x6fa538cc, 0.0, 100.0),
        (8, "LISTENER_DIST",   0x0cc, "float", 0x6fa538f0, 0x6fa538f4, 100.0, 10000.0),
        (9, "LISTENER_AOA",    0x0e4, "angle", 0x6fa538f8, 0x6fb6a51c, 0.0, 1.5707963705062866),
    ]
    emit("  CCameraWar3 10-field 偏移与钳位表（FUN_6f3428e0 / FUN_6f343000 / FUN_6f345760）：")
    for fid, fname, off, kind, min_va, max_va, exp_min, exp_max in bounds_table:
        v_max = read_f32(pe, max_va)
        v_min = -v_max if min_va is None else read_f32(pe, min_va)
        emit("    field=%d %-16s CCam+0x%03x (%s) clamp=[%r, %r]" % (fid, fname, off, kind, v_min, v_max))
        chk("field %d (%s) bounds match" % (fid, fname), v_min == exp_min and v_max == exp_max)

    # 关键浮点常量
    c_pi = read_f32(pe, 0x6f95a588)
    c_180 = read_f32(pe, 0x6f95a58c)
    c_eps = read_f32(pe, 0x6f956678)
    c_smooth_max = read_f32(pe, 0x6f97b4a0)
    c_pan_speed = min(read_f32(pe, 0x6f98b410), read_f32(pe, 0x6f951ea8))
    c_noise_k = [read_f32(pe, a) for a in (0x6f9517a0, 0x6f98b414, 0x6f97b49c, 0x6f95be1c)]
    c_src_eps = read_f32(pe, 0x6f95a884)
    c_tgt_eps = read_f32(pe, 0x6fb59468)
    emit("  关键常量：pi=%r, 180=%r, dur_eps=%r, smooth_max=%r, pan_speed=%r" % (
        c_pi, c_180, c_eps, c_smooth_max, c_pan_speed))
    emit("  噪声系数：mag_scale=(%r, %r), vel_scale=(%r, %r), src_eps=%r, tgt_eps=%r" % (
        c_noise_k[0], c_noise_k[1], c_noise_k[2], c_noise_k[3], c_src_eps, c_tgt_eps))
    chk("pi/180/dur_eps/smooth_max/pan_speed exact",
        c_180 == 180.0 and abs(c_eps - 0.001) < 1e-7 and c_smooth_max == 10.0 and c_pan_speed == 3000.0)

    # ResetToGameCamera 6 档缩放表
    zoom_dist = [read_f32(pe, 0x6f9714d0 + 4 * i) for i in range(4)] + [1275.0, 1200.0]
    zoom_aoa = [read_f32(pe, 0x6f9714c0 + 4 * i) for i in range(4)] + [332.0, 335.0]
    emit("  ResetToGameCamera 6 档距离 = %s" % zoom_dist)
    emit("  ResetToGameCamera 6 档仰角 = %s" % zoom_aoa)
    chk("ResetToGameCamera zoom_dist[0]==1650 & zoom_aoa[0]==304", zoom_dist[0] == 1650.0 and zoom_aoa[0] == 304.0)

    # CameraSetupApply* ROLL 时长读 +0xe0 怪癖字节钉死（0x6f20a26a: 8d 8e e0 00 00 00）
    roll_dur_ins = pe.dis(0x6f20a26a, 6)
    chk("FUN_6f209f40 ROLL duration quirk: 0x6f20a26a == 'lea ecx, [esi + 0xe0]'",
        len(roll_dur_ins) >= 1 and roll_dur_ins[0][4] == "lea ecx, [esi + 0xe0]",
        roll_dur_ins[0][4] if roll_dur_ins else "empty")

    # 跳转表长度核验
    jt_get = [pe.u32(0x6f343114 + 4 * i) for i in range(10)]
    jt_set_imm = [pe.u32(0x6f345c24 + 4 * i) for i in range(10)]
    jt_set_twn = [pe.u32(0x6f345c4c + 4 * i) for i in range(10)]
    jt_cs_set = [pe.u32(0x6f229cc0 + 4 * i) for i in range(8)]
    jt_cs_get = [pe.u32(0x6f2145dc + 4 * i) for i in range(8)]
    chk("GetCameraField/SetCameraField 10-entry jump tables valid",
        all(0x6f343000 <= x < 0x6f343114 for x in jt_get)
        and all(0x6f345760 <= x < 0x6f345c24 for x in jt_set_imm)
        and all(0x6f34596e <= x < 0x6f345c24 for x in jt_set_twn))
    chk("CCameraSetup SetField/GetField 8-entry jump tables valid",
        all(0x6f229bb0 <= x < 0x6f229cc0 for x in jt_cs_set)
        and all(0x6f2144e0 <= x < 0x6f2145dc for x in jt_cs_get))

    # --- Q3: CFogModifier / CFogOfWarMap 静态钉值 ---
    emit("")
    emit("[Q3] 战争迷雾与可见性静态锚点（CFogModifier / CFogOfWarMap / 场景雾 / 勘正）")
    tag_fgm = pe.u32(0x6f214be1)
    vt_fgm_tag = pe.u32(0x6f9704d8 + 0x1c)
    vt_fgm_slots = {off: pe.u32(0x6f9704d8 + off) for off in (0x5c, 0x60, 0x64, 0x68, 0x6c)}
    chk("CFogModifier 4CC == '+fgm' (0x2b66676d)", tag_fgm == 0x2b66676d, "0x%08x" % tag_fgm)
    chk("CFogModifier vtable 0x6f9704d8[+0x1c] == 0x6f219810", vt_fgm_tag == 0x6f219810)
    chk("CFogModifier vtable +5c/+60/+64/+68/+6c pinned",
        vt_fgm_slots == {
            0x5c: 0x6f0385d0,
            0x60: 0x6f21aa60,
            0x64: 0x6f21a9a0,
            0x68: 0x6f21a890,
            0x6c: 0x6f229e30,
        })
    emit("  CFogModifier 虚表 0x6f9704d8：+5c=%08x(Destroy) +60=%08x(Rect) +64=%08x(Radius) +68=%08x(RadiusLoc) +6c=%08x(SetPos)" % (
        vt_fgm_slots[0x5c], vt_fgm_slots[0x60], vt_fgm_slots[0x64], vt_fgm_slots[0x68], vt_fgm_slots[0x6c]))

    # E-0319 tag=6 互证：SaveFogStateHandle / LoadFogStateHandle 置 ecx=6
    save_fs_ins = [t for _, _, _, _, t in pe.dis(0x6f1f3690, 0x20)]
    load_fs_ins = [t for _, _, _, _, t in pe.dis(0x6f1f05f0, 0x20)]
    chk("E-0319 tag=6 cross-check: SaveFogStateHandle/LoadFogStateHandle pass ecx=6",
        "mov ecx, 6" in save_fs_ins and "mov ecx, 6" in load_fs_ins)

    # 空桩验证：SetTerrainFog (0x6f1f6ba0) & SetUnitFog (0x6f1f7680) 单字节 c3
    b_stf = pe.data[pe.va2off(0x6f1f6ba0)]
    b_suf = pe.data[pe.va2off(0x6f1f7680)]
    chk("SetTerrainFog (0x6f1f6ba0) & SetUnitFog (0x6f1f7680) are 1-byte 'ret' stubs",
        b_stf == 0xc3 and b_suf == 0xc3, "0x%02x / 0x%02x" % (b_stf, b_suf))

    # 场景雾 ResetTerrainFog profile 键
    tf_keys = [pe.cstr(a) for a in (0x6f98dc6c, 0x6f951bc4, 0x6f951bec, 0x6f951be4, 0x6f951bd8, 0x6f951be0)]
    chk("ResetTerrainFog profile keys == TerrainZFog/{Style,Color,Density,Start,End}",
        tf_keys == ["TerrainZFog", "Style", "Color", "Density", "Start", "End"], str(tf_keys))

    # 三态查询表 .rdata 0x6f966160..0x6f966190
    tbl12 = [pe.u32(0x6f966180 + 4 * i) for i in range(4)] + \
            [pe.u32(0x6f966170 + 4 * i) for i in range(4)] + \
            [pe.u32(0x6f966160 + 4 * i) for i in range(4)]
    chk("FUN_6f1c3010 4x3 state matrix == [4,4,4 | 4,4,1 | 4,2,2 | 4,2,1]",
        tbl12 == [4, 4, 4, 4, 4, 1, 4, 2, 2, 4, 2, 1], str(tbl12))

    emit("")
    emit("[Summary] PASS=%d FAIL=%d" % (n_pass, n_fail))
    out_text = "\n".join(lines) + "\n"
    out_bytes = out_text.encode("utf-8")
    out_sha = hashlib.sha256(out_bytes).hexdigest()

    if "--write" in sys.argv:
        if n_fail != 0:
            print(out_text)
            print("ABORT --write: FAIL=%d" % n_fail)
            return 1
        out_path = os.path.join(ROOT, SUMMARY_REL)
        with open(out_path, "wb") as f:
            f.write(out_bytes)
        print("WROTE %s (%d B, sha256=%s, PASS=%d FAIL=%d)" % (SUMMARY_REL, len(out_bytes), out_sha, n_pass, n_fail))
        return 0
    if "--check" in sys.argv:
        out_path = os.path.join(ROOT, SUMMARY_REL)
        disk = open(out_path, "rb").read()
        disk_sha = hashlib.sha256(disk).hexdigest()
        ok = (disk == out_bytes) and (n_fail == 0)
        print("CHECK %s: %s (sha256=%s, PASS=%d FAIL=%d)" % (
            SUMMARY_REL, "OK" if ok else "MISMATCH", disk_sha, n_pass, n_fail))
        return 0 if ok else 1

    print(out_text)
    print("SHA256=%s" % out_sha)
    return 0 if n_fail == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
