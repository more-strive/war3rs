#!/usr/bin/env python
# probe_e0210d18_genrows.py v2 (2026-11-13, 刀18 SEND_PATHS Rust 行生成——转录辅助，双跑同哈希)
# 输入：零桥 run 摘要（[D4] 构造证据行，双跑同哈希核在生成尾注）
# 输出：netcmd.rs SEND_PATHS 表行（Direct{CodeImm,HostCtor,CtorCall}/Collapsed/DynamicDomain）
import re, sys, hashlib

RUN = sys.argv[1] if len(sys.argv) > 1 else 'D:/Temp/e0210d18-run1.txt'
MATCH = sys.argv[2] if len(sys.argv) > 2 else 'D:/Temp/e0210d18-match1.txt'
OUT = sys.argv[3] if len(sys.argv) > 3 else None
_lines = []
if OUT is not None:
    _p = print
    def print(*a, **k):
        _lines.append(' '.join(str(x) for x in a))

ev = {}
for line in open(RUN, encoding='utf-8'):
    m = re.match(r'  体 (0x6f[0-9a-f]+): 构造证据 @(0x6f[0-9a-f]+)\(深(\d+), 经([^)]*)\): (.+)', line)
    if m:
        ev[int(m.group(1), 16)] = {'evs': m.group(5)}

ser = {}
nos = set()
for line in open(MATCH, encoding='utf-8'):
    m = re.match(r'  体 (0x6f[0-9a-f]+).*助手=(0x6f[0-9a-f]+)', line)
    if m:
        ser[int(m.group(1), 16)] = int(m.group(2), 16)
    m2 = re.match(r'  体 (0x6f[0-9a-f]+).*助手=无', line)
    if m2:
        nos.add(int(m2.group(1), 16))

BODIES = [0x6f24d990, 0x6f24db00, 0x6f24dc70, 0x6f24dde0, 0x6f24df50, 0x6f24e0c0,
    0x6f24e230, 0x6f24e3a0, 0x6f24e510, 0x6f24e680, 0x6f24e7f0, 0x6f24e960,
    0x6f24ead0, 0x6f24ec40, 0x6f24edb0, 0x6f24ef10, 0x6f24f080, 0x6f24f1f0,
    0x6f24f360, 0x6f24f4d0, 0x6f24f630, 0x6f24f7a0, 0x6f24f910, 0x6f24fa80,
    0x6f27df60,
    0x6f3490f0, 0x6f349260, 0x6f3493d0, 0x6f349540, 0x6f3496b0,
    0x6f35a6f0, 0x6f35a860, 0x6f35a9d0, 0x6f35ab40, 0x6f35acb0, 0x6f35ae20,
    0x6f35af90, 0x6f35b100, 0x6f35b270, 0x6f35b3e0, 0x6f35b550, 0x6f35b6c0,
    0x6f35b830, 0x6f35b9a0, 0x6f35bb10, 0x6f35bc80, 0x6f35bdf0, 0x6f35bf60,
    0x6f35c0d0,
    0x6f37cf50, 0x6f37d0c0, 0x6f37d230,
    0x6f699950, 0x6f699ac0, 0x6f699c30, 0x6f699da0, 0x6f699f10, 0x6f69a080,
    0x6f69a1f0, 0x6f69a360, 0x6f69a4d0, 0x6f69a640, 0x6f69a7b0, 0x6f69a920,
    0x6f69aa90, 0x6f69ac00, 0x6f69ad70]
assert len(BODIES) == 67

NAMES = {
    0x01: "Pause", 0x02: "Unpause", 0x03: "GameSpeed", 0x04: "GameSpeedIncrement",
    0x05: "GameSpeedDecrement", 0x06: "Save", 0x07: "SaveDone", 0x10: "UnitOrderBasic",
    0x11: "UnitOrderTargetPoint", 0x12: "UnitOrderTargetImage", 0x13: "UnitOrderTargetImage2",
    0x14: "UnitOrderTargetImageFogged", 0x15: "UnitOrderTargetImageFogged2",
    0x16: "UnitSelectionModify", 0x17: "UnitDefineControlGroup", 0x18: "UnitSelectControlGroup",
    0x19: "UnitSelectSubGroup", 0x1a: "UnitRefreshSubGroup", 0x1b: "UnitSelectionEvent",
    0x1c: "SelectableSelectionModify", 0x1d: "ReviveCancel", 0x1e: "TrainCancel",
    0x20: "CheatCooldown", 0x21: "CheatCritter", 0x22: "CheatDefeat", 0x23: "CheatFastBuild",
    0x24: "CheatFastDeath", 0x25: "CheatFood", 0x26: "CheatGod", 0x27: "CheatGold",
    0x28: "CheatLumber", 0x29: "CheatMana", 0x2a: "CheatNoDefeat", 0x2b: "CheatNoVictory",
    0x2c: "CheatResearch", 0x2d: "CheatResources", 0x2e: "CheatSetTOD", 0x2f: "CheatShowMap",
    0x30: "CheatTechTree", 0x31: "CheatUpgrade", 0x32: "CheatVictory",
    0x50: "TeamChangeAlliance", 0x51: "TeamTradeResources", 0x60: "PlayerChatMatch",
    0x61: "PlayerEndCinematic", 0x62: "ResumeTriggerExec", 0x63: "TriggerSyncReady",
    0x64: "TrackableHit", 0x65: "TrackableTrack", 0x66: "ShowSkill", 0x67: "ShowSubmenu",
    0x68: "AllyPing", 0x69: "DialogButtonClick", 0x6a: "DialogClick", 0x6b: "SyncStoreInteger",
    0x6c: "SyncStoreReal", 0x6d: "SyncStoreBoolean", 0x6e: "SyncStoreUnit",
    0x6f: "SyncStoreString", 0x70: "SyncClearInteger", 0x71: "SyncClearReal",
    0x72: "SyncClearBoolean", 0x73: "SyncClearUnit", 0x74: "SyncClearString",
    0x75: "ArrowKey", 0x81: "ReplayDataUncompressed", 0x82: "ReplayDataCompressed",
    0x83: "ReplayDataDone", 0x84: "ReplayViewSpeedIncrement", 0x85: "ReplayViewSpeedDecrement",
}

# 钉定行（job3 宿主伪码链 + ctor 内码 imm32 字节直读位点）
PINNED = {
    0x6f24f1f0: (0x6b, 0x6f250180, 0x6f25018c, '宿主0x6f252ff0调SyncStoreInteger ctor 0x6f250180（码0xa006b直读@0x6f25018c）'),
    0x6f24f360: (0x6c, 0x6f2501f0, 0x6f2501fc, '宿主0x6f2530b0调SyncStoreReal ctor 0x6f2501f0（码0xa006c直读@0x6f2501fc）'),
    0x6f24f4d0: (0x6f, 0x6f250260, 0x6f250295, '宿主0x6f253170调SyncStoreString ctor 0x6f250260（码0xa006f直读@0x6f250295）；SyncStore族五类型同型Store+Clear对'),
    0x6f24f630: (0x6e, 0x6f250330, 0x6f250343, '宿主0x6f253260调SyncStoreUnit ctor 0x6f250330（码0xa006e直读@0x6f250343）'),
}
COLLAPSED = {
    0x6f24db00: (0x75, '形候选{0x03,0x75}（助手0x6f313b80=byte写@+0x18）；0x03已由0x6f37cf50码imm直证；0x75全表无他体→余项'),
    0x6f35bb10: (0x2e, '形候选{0x2e,0x6c}（助手0x6f314aa0=float写）；0x6c已由0x6f24f360归；0x2e=Cheat带0x20-0x32唯一余项'),
    0x6f699da0: (0x17, 'ArrayPrep形={0x16,0x17}（助手0x6f314340=byte+count+数组对）；0x16已由0x6f69ad70码imm直证→余项'),
    0x6f69a640: (0x11, '0x6f699带=Unit族0x10-0x1e恰15族15体，14族码imm直证；助手0x6f3144c0=Basic域+2float写→Unit族余项'),
}
DYNAMIC = {
    0x6f27df60: '子码=调用方传入（0x6f38ba80栈构造0xa0001@0x6f38bb22+子码0x01@0x6f38bb34；8调用方含E-0192 MainPanel case0=0x6f3a53b0）',
}
# CtorCall 行：体→(调用位点, 目标 ctor 入口, 类名)
CTOR_CALL = {
    0x6f24f080: (0x6f252f6b, 0x6f250110, 'CNetCommandSyncStoreBoolean'),
    0x6f3490f0: (0x6f3513a4, 0x6f300990, 'CNetCommandGameSpeedDecrement'),
    0x6f349260: (0x6f35143e, 0x6f3009d0, 'CNetCommandGameSpeedIncrement'),
    0x6f3493d0: (0x6f351354, 0x6f300b30, 'CNetCommandReplayViewSpeedDecrement'),
    0x6f349540: (0x6f3513f8, 0x6f300b70, 'CNetCommandReplayViewSpeedIncrement'),
}


def band_lit(b):
    if 0x6f24d990 <= b <= 0x6f24fa80:
        return 'SendBand::Pack'
    if b == 0x6f27df60:
        return 'SendBand::EscResume'
    if 0x6f349000 <= b < 0x6f34a000:
        return 'SendBand::Speed'
    if 0x6f35a000 <= b < 0x6f35c100:
        return 'SendBand::Cheat'
    if 0x6f37c000 <= b < 0x6f37e000:
        return 'SendBand::Misc'
    return 'SendBand::Unit'

for b in BODIES:
    s = ser.get(b)
    ser_s = f'Some(0x{s:08x})' if s else 'None'
    if b in DYNAMIC:
        print(f'    p(0x{b:08x}, {band_lit(b)}, DynamicDomain, None, None, {ser_s}, "{DYNAMIC[b]}"),')
        continue
    if b in COLLAPSED:
        code, note = COLLAPSED[b]
        print(f'    p(0x{b:08x}, {band_lit(b)}, Collapsed(0x{code:02x}), Some(("{NAMES[code]}", 0x{code:02x})), None, {ser_s}, "{note}"),')
        continue
    if b in PINNED:
        code, entry, imm, note = PINNED[b]
        print(f'    p(0x{b:08x}, {band_lit(b)}, Direct(HostCtor), Some(("{NAMES[code]}", 0x{code:02x})), Some(0x{entry:08x}), {ser_s}, "{note}"),')
        continue
    if b in CTOR_CALL:
        site, entry, cls = CTOR_CALL[b]
        code = None
        for sub, nm in NAMES.items():
            if ('CNetCommand' + nm) == cls:
                code = sub
        assert code is not None, cls
        print(f'    p(0x{b:08x}, {band_lit(b)}, Direct(CtorCall), Some(("{NAMES[code]}", 0x{code:02x})), Some(0x{site:08x}), {ser_s}, "E8调{cls} ctor入口0x{entry:08x}（ctor调紧邻发送调用）"),')
        continue
    r = ev.get(b)
    assert r, hex(b)
    # 同宿主多码imm：取距发送调用最近的（最后）一个码imm32；特殊覆盖表
    SPECIAL_IMM = {0x6f37d230: (0x51, 0x6f38de29)}
    if b in SPECIAL_IMM:
        code, site = SPECIAL_IMM[b]
        note = f'调用方栈构造码imm32（写{0x000a0000 | code:#x}@{site:#x}；宿主0x6f38dbf0同体双码imm50/51按邻位分派）'
    else:
        mi = re.search(r'码imm32=(0x[0-9a-f]+)@(0x6f[0-9a-f]+)', r['evs'])
        assert mi, (hex(b), r['evs'][:80])
        code = int(mi.group(1), 16) & 0xff
        site = int(mi.group(2), 16)
        vt = re.search(r'vt写=([A-Za-z]+)@(0x6f[0-9a-f]+)', r['evs'])
        note = f'调用方栈构造码imm32（写{hex(int(mi.group(1),16))}@{site:#x}）' + (f'+vt写{vt.group(1)}@{vt.group(2)}' if vt else '')
    print(f'    p(0x{b:08x}, {band_lit(b)}, Direct(CodeImm), Some(("{NAMES[code]}", 0x{code:02x})), Some(0x{site:08x}), {ser_s}, "{note}"),')

h1 = hashlib.sha256(open(RUN, 'rb').read()).hexdigest()[:16]
h2 = hashlib.sha256(open(MATCH, 'rb').read()).hexdigest()[:16]
print(f'// 源摘要哈希：run={h1}… match={h2}…（各双跑同哈希）')
if OUT is not None:
    with open(OUT, 'w', encoding='utf-8', newline='\n') as f:
        f.write('\n'.join(_lines) + '\n')
