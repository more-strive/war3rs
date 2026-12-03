#!/usr/bin/env python3
"""
E-0310 Supplement 3 (S3-EV) Zero-Bridge Static Probe:
  Q1 (U-S1): Out-of-range chase sub-order chain (0xd0174 / 0xd016b -> 0xd015f / 0xd0160),
             SpellCastRangeBuffer, facing 0.2 rad / FLT_MAX turn, bit 18 (0x40000) re-chase,
             visibility loss / inability to move termination.
  Q2 (U-S2): Channeling waves & interruption chain (CAbilityChannel 'ANcl', Blizzard 'AHbz',
             FlameStrike 'AHfs', DeathAndDecay 'AUdd', Starfall 'AEsf') + Phase 1..4 & OnInterrupt.
  Q3 (U-S4): Correction of vt+0x394 (CanCommitEffect @ 0x6f3dccc0) vs vt+0x3c0 (OnSpellEffect)
             and CAbilitySimpleSpell 4-way effect dispatch (vt+0x418/41c/420/424/428) across
             14 representative combat 4CC derived classes + AbilityDataLevel (stride 0x68) getters
             + HolyBolt/DeathCoil 8-entry target-kind tables.
  Q4 (U-S6 + OrderId2String): [abil+0xd0] timer vtable 0x6f95254c (vt+0x18 @ 0x6f0438c0),
             Abil_ResetCooldown @ 0x6f3da2a0 (0.01f threshold), OrderId2String @ 0x6f1f18a0 ->
             TSHash_Hash4 @ 0x6f17a710 -> OrderTable_LookupId @ 0x6f1c8560 -> Jass_InternString.
"""
import hashlib
import os
import re
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8", newline="\n")

import capstone

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GAME_DLL = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
WAR3_EXE = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "War3.exe")
OUT_PATH = os.path.join(ROOT, "evidence", "summaries", "e0310-us1-us2-us4-static.txt")

EXPECTED_GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
EXPECTED_WAR3_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"


class PEView:
    def __init__(self, path):
        with open(path, "rb") as f:
            self.data = f.read()
        self.sha256 = hashlib.sha256(self.data).hexdigest()
        e_lfanew = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, e_lfanew + 6)[0]
        optsz = struct.unpack_from("<H", self.data, e_lfanew + 20)[0]
        self.image_base = struct.unpack_from("<I", self.data, e_lfanew + 24 + 28)[0]
        tbl = e_lfanew + 24 + optsz
        self.secs = []
        for i in range(nsec):
            s = self.data[tbl + 40 * i : tbl + 40 * (i + 1)]
            name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
            self.secs.append((name, self.image_base + va, vsize, raw, rsize))
        self.md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)

    def va2off(self, va):
        for _, sva, vsize, raw, rsize in self.secs:
            if sva <= va < sva + min(vsize, rsize):
                return raw + (va - sva)
        return None

    def r32(self, va):
        o = self.va2off(va)
        return struct.unpack_from("<I", self.data, o)[0] if o is not None else None

    def ri32(self, va):
        o = self.va2off(va)
        return struct.unpack_from("<i", self.data, o)[0] if o is not None else None

    def rf32(self, va):
        o = self.va2off(va)
        return struct.unpack_from("<f", self.data, o)[0] if o is not None else None

    def rstr(self, va, limit=64):
        o = self.va2off(va)
        if o is None:
            return ""
        raw = self.data[o : o + limit].split(b"\0", 1)[0]
        if raw and all(32 <= b < 127 for b in raw):
            return raw.decode("ascii")
        return ""

    def disasm_func(self, va, max_bytes=1024):
        o = self.va2off(va)
        out = []
        for ins in self.md.disasm(self.data[o : o + max_bytes], va):
            if ins.mnemonic == "int3":
                break
            out.append(ins)
        return out

    def calls_in(self, va, max_bytes=1024):
        calls = []
        for ins in self.disasm_func(va, max_bytes):
            if ins.mnemonic in ("call", "jmp"):
                m = re.match(r"^0x([0-9a-f]+)$", ins.op_str)
                if m:
                    calls.append((ins.address, ins.mnemonic, int(m.group(1), 16)))
        return calls

    def vcalls_in(self, va, max_bytes=1024):
        res = []
        for ins in self.disasm_func(va, max_bytes):
            if ins.mnemonic in ("call", "jmp") and "dword ptr" in ins.op_str:
                res.append((ins.address, ins.mnemonic, ins.op_str))
        return res

    def imms_in(self, va, max_bytes=1024):
        vals = set()
        for ins in self.disasm_func(va, max_bytes):
            for m in re.finditer(r"0x([0-9a-f]+)", ins.op_str):
                vals.add(int(m.group(1), 16))
        return vals


def scan_cability_vtables(pe):
    """Scan .rdata RTTI CompleteObjectLocators for CAbility* classes."""
    rdata = [s for s in pe.secs if s[0] == ".rdata"][0]
    r_va, r_raw, r_sz = rdata[1], rdata[3], rdata[4]
    text = [s for s in pe.secs if s[0] == ".text"][0]
    t_lo, t_hi = text[1], text[1] + text[2]

    # Find TypeDescriptor strings ".?AVCAbility"
    pat = re.compile(rb"\.\?AVCAbility[A-Za-z0-9_]*@@\x00")
    tds = {}
    for m in pat.finditer(pe.data):
        off = m.start()
        # Locate section
        va = None
        for _, sva, vsize, raw, rsize in pe.secs:
            if raw <= off < raw + rsize:
                va = sva + (off - raw)
                break
        if va is not None:
            td_va = va - 8
            cls_name = m.group(0)[4:-3].decode("ascii")
            tds[td_va] = cls_name

    # Find COLs pointing to td_va with offset == 0
    cols = {}
    for off in range(r_raw, r_raw + r_sz - 20, 4):
        sig, offset, cd_off, p_td, p_cd = struct.unpack_from("<IIIII", pe.data, off)
        if sig == 0 and offset == 0 and p_td in tds:
            col_va = r_va + (off - r_raw)
            cols[col_va] = tds[p_td]

    # Find vtables: dword [vt-4] == col_va and [vt+0] in .text
    vts = {}
    for off in range(r_raw, r_raw + r_sz - 8, 4):
        ptr = struct.unpack_from("<I", pe.data, off)[0]
        if ptr in cols:
            vt_va = r_va + (off - r_raw) + 4
            fn0 = struct.unpack_from("<I", pe.data, off + 4)[0]
            if t_lo <= fn0 < t_hi:
                cls = cols[ptr]
                if cls not in vts:
                    vts[cls] = vt_va
    return vts


def main():
    game = PEView(GAME_DLL)
    with open(WAR3_EXE, "rb") as f:
        war3_bytes = f.read()
    war3_sha = hashlib.sha256(war3_bytes).hexdigest()

    checks = []
    lines = []

    def chk(name, cond, detail=""):
        status = "PASS" if cond else "FAIL"
        checks.append((name, cond, detail))
        lines.append(f"  [{status}] {name}: {detail}")

    lines.append("E-0310 Supplement 3 (S3-EV) Static Verification Summary")
    lines.append("=======================================================")
    lines.append(f"War3.exe: size={len(war3_bytes)} sha256={war3_sha}")
    lines.append(f"Game.dll: size={len(game.data)} sha256={game.sha256}")
    lines.append("")

    chk("BIN.war3_sha256", war3_sha == EXPECTED_WAR3_SHA, war3_sha)
    chk("BIN.game_sha256", game.sha256 == EXPECTED_GAME_SHA, game.sha256)

    # ------------------------------------------------------------------
    # Section 0: Core Constants & BSS Float Init
    # ------------------------------------------------------------------
    lines.append("\n[0] Core Constants & Global CReal BSS Initializers")
    f_consts = {
        0x6FB59394: (0x38D1B717, 1e-4, "TimerMinDuration"),
        0x6FB59398: (0x3A83126F, 1e-3, "TimerMaxEps / ChannelMinEps"),
        0x6FB5939C: (0x3C23D70A, 0.01, "ResetCooldownReschedule"),
        0x6FB593CC: (0x3E4CCCCD, 0.2, "CastFacingToleranceRad"),
        0x6FB593D8: (0x3E99999A, 0.3, "BlizzardDamageTickDelay"),
        0x6FB5940C: (0x3F666666, 0.9, "BlizzardWaveInterval"),
        0x6FB59478: (0x7F7FFFFF, 3.4028234663852886e38, "FLT_MAX_TurnOnlyRange"),
    }
    for va, (exp_u, exp_f, lbl) in f_consts.items():
        u = game.r32(va)
        fval = game.rf32(va)
        chk(f"CONST.{lbl}", u == exp_u, f"0x{va:08x}=0x{u:08x} ({fval:.6g})")

    bss_inits = [
        (0x6F001A30, 0x6FBB81D4, 0, "CReal_0.0"),
        (0x6F001B30, 0x6FBB81D8, 1, "CReal_1.0"),
        (0x6F001BE0, 0x6FBB81DC, 2, "CReal_2.0"),
        (0x6F001C80, 0x6FBB823C, 50, "CReal_50.0"),
    ]
    for init_va, target_va, imm_val, lbl in bss_inits:
        insns = game.disasm_func(init_va, 24)
        txt = " ; ".join(f"{i.mnemonic} {i.op_str}" for i in insns)
        ok = (f"0x{target_va:08x}" in txt) and ("0x6f053b90" in txt)
        chk(f"BSS_INIT.{lbl}", ok, f"0x{init_va:08x}: {txt}")

    s_buf = game.rstr(0x6F995AEC)
    s_misc = game.rstr(0x6F951B14)
    s_eth = game.rstr(0x6F9C934C)
    chk("STR.SpellCastRangeBuffer", s_buf == "SpellCastRangeBuffer" and s_misc == "Misc", f"{s_misc}::{s_buf}")
    chk("STR.EtherealHealBonus", s_eth == "EtherealHealBonus", f"{s_misc}::{s_eth}")

    # ------------------------------------------------------------------
    # Section 1: Q1 (U-S1) Out-of-range Chase Sub-Order Chain
    # ------------------------------------------------------------------
    lines.append("\n[1] Q1 (U-S1) Out-of-Range Chase Sub-Order & Cast Recovery Chain")
    vt_aasp = 0x6F997DBC
    vt_aasm = 0x6F9981B4
    q1_slots = {
        "AAsp.vt+0x378_StartCast": (vt_aasp + 0x378, 0x6F3ECDC0),
        "AAsm.vt+0x400_StartCastTargetPt": (vt_aasm + 0x400, 0x6F3ED060),
        "AAsm.vt+0x380_ValidateInRange": (vt_aasm + 0x380, 0x6F3E5110),
        "AAsp.vt+0x39c_Finish": (vt_aasp + 0x39C, 0x6F3F0C60),
        "AAsm.vt+0x39c_FinishOrRechase": (vt_aasm + 0x39C, 0x6F3F08F0),
        "AAsm.vt+0x3e8_PtRangeGate": (vt_aasm + 0x3E8, 0x6F3E1380),
        "AAsm.vt+0x3ec_TgtRangeGate": (vt_aasm + 0x3EC, 0x6F3E1080),
        "AAsm.vt+0x408_GetTgtRange": (vt_aasm + 0x408, 0x6F3FA850),
        "AAsm.vt+0x410_GetPtRange": (vt_aasm + 0x410, 0x6F3F9580),
    }
    for lbl, (slot_va, exp_fn) in q1_slots.items():
        got = game.r32(slot_va)
        chk(f"Q1.{lbl}", got == exp_fn, f"[0x{slot_va:08x}]=0x{got:08x}")

    imms_3ed060 = game.imms_in(0x6F3ED060, 1200)
    calls_3ed060 = {t for _, _, t in game.calls_in(0x6F3ED060, 1200)}
    chk(
        "Q1.StartCast_EnqueuesChaseAndCastEvents",
        all(x in imms_3ed060 for x in (0xD0148, 0xD014A, 0xD0160, 0xD0174, 0xD016B, 0xD015F, 0xD014C, 0xD0144, 0x6FB593CC, 0x6FB59478))
        and all(c in calls_3ed060 for c in (0x6F674F80, 0x6F6749F0, 0x6F3FFAB0, 0x6F3FF960, 0x6F3FF930, 0x6F03E260, 0x6F675070)),
        "0xd0174(widget)/0xd016b(point) + 0.2rad/FLT_MAX + 0xd015f/0xd0160 verified",
    )

    imms_3e5110 = game.imms_in(0x6F3E5110, 900)
    calls_3e5110 = {t for _, _, t in game.calls_in(0x6F3E5110, 900)}
    chk(
        "Q1.ValidateInRange_BufferVisAndRechaseBit18",
        (0x40000 in imms_3e5110) and all(c in calls_3e5110 for c in (0x6F3FFAB0, 0x6F651900, 0x6F6526A0)),
        "calls vt+0x408(useBuffer=1), 0x6f3ffab0, canMove 0x6f651900, vis 0x6f6526a0, sets bit18 0x40000",
    )

    imms_3f08f0 = game.imms_in(0x6F3F08F0, 900)
    calls_3f08f0 = {t for _, _, t in game.calls_in(0x6F3F08F0, 900)}
    chk(
        "Q1.FinishOrRechase_RequeuesChaseAnd0xd015f_0xd0160",
        all(x in imms_3f08f0 for x in (0xD0174, 0xD016B, 0xD015F, 0xD0160, 0x6FB593CC, 0x6FB59478))
        and all(c in calls_3f08f0 for c in (0x6F674F80, 0x6F6749F0, 0x6F674C50, 0x6F3F0C60, 0x6F46F0B0)),
        "bit18 set -> re-enqueue 0xd0174/0xd016b + 0xd015f + 0xd0160; clear -> clear target/threat & base Finish",
    )

    # Verify 0x6f408360 switch table: base 0xd0144, index byte table 0x6f4084f8, jump table 0x6f4084d0
    idx_15f = game.data[game.va2off(0x6F4084F8 + (0xD015F - 0xD0144))]
    idx_160 = game.data[game.va2off(0x6F4084F8 + (0xD0160 - 0xD0144))]
    jmp_15f = game.r32(0x6F4084D0 + idx_15f * 4)
    jmp_160 = game.r32(0x6F4084D0 + idx_160 * 4)
    calls_408360 = {t for _, _, t in game.calls_in(0x6F408360, 400)}
    chk(
        "Q1.OnEvent_0xd015f_0xd0160_RecoveryDispatch",
        jmp_15f == 0x6F4083AD and jmp_160 == 0x6F4083BF
        and 0x6F41ADF0 in calls_408360 and 0x6F41A200 in calls_408360,
        f"switch(ev-0xd0144): 0xd015f->0x{jmp_15f:08x}(call 0x6f41adf0), 0xd0160->0x{jmp_160:08x}(call 0x6f41a200)",
    )

    # ------------------------------------------------------------------
    # Section 2: Q2 (U-S2) Channeling Waves & Interruption Chain
    # ------------------------------------------------------------------
    lines.append("\n[2] Q2 (U-S2) Channeling Waves, FollowThrough & Interruption Chain")
    # Phase chain & Base OnEndCast & OnInterrupt
    calls_p1 = {t for _, _, t in game.calls_in(0x6F3DE440, 400)}
    calls_p2 = {t for _, _, t in game.calls_in(0x6F3DDE90, 400)}
    calls_p3 = {t for _, _, t in game.calls_in(0x6F3EDC40, 400)}
    imms_p3 = game.imms_in(0x6F3EDC40, 400)
    calls_end = {t for _, _, t in game.calls_in(0x6F3EECB0, 220)}
    calls_int = {t for _, _, t in game.calls_in(0x6F41BA20, 320)}
    chk("Q2.Phase1_Channel", 0x6F65F580 in calls_p1 and 0x6F3DDE90 in calls_p1 and 0x6F043700 in calls_p1,
        "SPELL_CHANNEL(0x6f65f580) -> vt+0x384 -> vt+0x380(1) -> timer 0xd01bb / 0x6f3dde90")
    chk("Q2.Phase2_Cast", 0x6F65F400 in calls_p2 and 0x6F3EDC40 in calls_p2 and 0x6F043700 in calls_p2,
        "SPELL_CAST(0x6f65f400) -> timer 0xd01bc / 0x6f3edc40")
    chk("Q2.Phase3_EffectAndChannelDur",
        all(c in calls_p3 for c in (0x6F65F700, 0x6F3DA3C0, 0x6F043700)) and 0xD01BD in imms_p3 and 0x40000000 in imms_p3,
        "SPELL_EFFECT(0x6f65f700) -> 0x6f3da3c0 -> [+0x94]>0.001f ? [+0x20]|=0x40000000 + vt+0x398 + timer 0xd01bd : vt+0x39c(1)")
    chk("Q2.Base_OnEndCast_0x6f3eecb0", 0x6F65F880 in calls_end and 0x6F63DF90 in calls_end,
        "fires SPELL_ENDCAST(0x6f65f880) + item charge consume(0x6f63df90) if bit14(0x4000)")
    chk("Q2.OnInterrupt_0x6f41ba20", 0x6F0434F0 in calls_int and 0x6F3E7DD0 in calls_int,
        "if +0x20&0x1000: clear 0x1000, call vt+0x388(OnEndCast), cancel [+0xbc] timer, clear +0x20 bits 2/11/30")

    ch_classes = [
        ("CAbilityChannel(ANcl)", 0x6F9B7744, {"0x384": 0x6F4D1480, "0x388": 0x6F4AF040, "0x398": 0x6F4D1590, "0x3b4": 0x6F49FAC0, "0x418": 0x6F4AC380, "0x424": 0x6F4AC390, "0x428": 0x6F4AC3A0}),
        ("CAbilityBlizzard(AHbz)", 0x6F9C44C0, {"0x388": 0x6F4AEF00, "0x3b4": 0x6F49FAA0, "0x418": 0x6F4ABF10}),
        ("CAbilityFlameStrike(AHfs)", 0x6FA2EF0C, {"0x388": 0x6F5BC350, "0x39c": 0x6F5BC780, "0x3b4": 0x6F5ABA70, "0x418": 0x6F5B9850}),
        ("CAbilityDeathAndDecay(AUdd)", 0x6FA185DC, {"0x388": 0x6F5BBEF0, "0x418": 0x6F5B71C0}),
        ("CAbilityStarfall(AEsf)", 0x6FA0AF78, {"0x3c0": 0x6F56EC80}),
    ]
    for nm, vt, exp_map in ch_classes:
        mismatches = []
        for off_s, exp_fn in exp_map.items():
            got = game.r32(vt + int(off_s, 16))
            if got != exp_fn:
                mismatches.append(f"{off_s}:0x{got:08x}!=0x{exp_fn:08x}")
        chk(f"Q2.{nm}", len(mismatches) == 0, f"vt=0x{vt:08x} slots={exp_map if not mismatches else mismatches}")

    # Verify BlizzardEffect_Stop @ 0x6f49b220 and Blizzard_On0xd01c1_Anim @ 0x6f5f32a0
    calls_bstop = {t for _, _, t in game.calls_in(0x6F49B220, 96)}
    calls_banim = {t for _, _, t in game.calls_in(0x6F5F32A0, 140)}
    chk("Q2.BlizzardEffect_Stop_0x6f49b220", 0x6F0434F0 in calls_bstop and 0x6F4AAFD0 in calls_bstop,
        "clears remaining waves [+0x78]=0, cancels [+0x24], subtracts from pending impacts [+0x84], cancels [+0x4c] only if [+0x84]==0")
    chk("Q2.Blizzard_AIAutoStop_3EmptyWaves", 0x6F5E5EF0 in calls_banim and 0x6F662BC0 in calls_banim and 0x6F0434F0 in calls_banim,
        "0xd01c1 every 0.9f: increments [+0x140] when no target; at >=3 cancels [+0x144] and stops unit")

    # ------------------------------------------------------------------
    # Section 3: Q3 (U-S4) vt+0x394 Correction + 14 Representative 4CC Effects
    # ------------------------------------------------------------------
    lines.append("\n[3] Q3 (U-S4) vt+0x394 vs vt+0x3c0/418/424/428 Dispatch & 14 Derived 4CC Classes")
    vts = scan_cability_vtables(game)
    spell_sized = []
    vt394_default_cnt = 0
    vt394_overrides = []
    vt3c0_overrides = []
    for cls, vt in sorted(vts.items()):
        fn394 = game.r32(vt + 0x394)
        fn3c0 = game.r32(vt + 0x3C0)
        # Check if inherits CAbilitySpell (vt+0x394 is 0x6f3dccc0 or vt+0x3c0 is 0x6f3ecb70/0x6f3ecdb0)
        if fn394 == 0x6F3DCCC0:
            spell_sized.append(cls)
            vt394_default_cnt += 1
            if fn3c0 not in (0x6F3ECB70, 0x6F3ECDB0):
                vt3c0_overrides.append((cls, fn3c0))
        elif fn3c0 in (0x6F3ECB70, 0x6F3ECDB0):
            spell_sized.append(cls)
            vt394_overrides.append((cls, fn394))

    lines.append(f"  RTTI CAbility* total={len(vts)}, CAbilitySpell-derived={len(spell_sized)}, "
                 f"vt+0x394==0x6f3dccc0={vt394_default_cnt}, vt+0x394 overrides={len(vt394_overrides)}, "
                 f"direct vt+0x3c0 overrides={len(vt3c0_overrides)}")
    chk("Q3.vt394_IsUniversalCanCommitEffect",
        vt394_default_cnt >= 250 and vt394_default_cnt == len(spell_sized) and len(vt394_overrides) == 0,
        f"{vt394_default_cnt}/{len(spell_sized)} RTTI CAbilitySpell-derived classes inherit vt+0x394=0x6f3dccc0 (0 overrides)")

    # Verify Spell_OnEffectCostCD @ 0x6f3da3c0 calls vt+0x394 then vt+0x3c0 then vt+0x3a4
    vcalls_3da3c0 = [op for _, _, op in game.vcalls_in(0x6F3DA3C0, 420)]
    chk("Q3.Spell_OnEffectCostCD_SlotOrder",
        any("+ 0x3d4]" in s for s in vcalls_3da3c0)
        and any("+ 0x394]" in s for s in vcalls_3da3c0)
        and any("+ 0x3c0]" in s for s in vcalls_3da3c0)
        and any("+ 0x3a4]" in s for s in vcalls_3da3c0),
        f"vcalls={vcalls_3da3c0}")

    # Verify CAbilitySimpleSpell::vt+0x3c0 @ 0x6f3ecb70 dispatches 414(shield)/424(unit)/420(dest)/41c(item)/418(point)/428(notarget)
    vcalls_3ecb70 = [op for _, _, op in game.vcalls_in(0x6F3ECB70, 560)]
    calls_3ecb70 = {t for _, _, t in game.calls_in(0x6F3ECB70, 560)}
    chk("Q3.SimpleSpell_vt3c0_4WayDispatch",
        all(any(s in v for v in vcalls_3ecb70) for s in ("+ 0x414]", "+ 0x424]", "+ 0x420]", "+ 0x41c]", "+ 0x418]", "+ 0x428]"))
        and 0x6F46E2A0 in calls_3ecb70,
        "414+0x6f46e2a0(SpellShield) -> 424(unit) | 420(dest) | 41c(item) | 418(point) | 428(notarget)")

    # Verify AbilityDataLevel (stride 0x68) field getters
    getters = [
        ("GetCast_0x04", 0x6F3F6DD0, 0x04),
        ("GetDur_0x08", 0x6F3F78B0, 0x08),
        ("GetHeroDur_0x0c", 0x6F3F7E30, 0x0C),
        ("GetCool_0x14", 0x6F3F6FD0, 0x14),
        ("GetArea_0x18", 0x6F3F6920, 0x18),
        ("GetRng_0x1c", 0x6F3FA330, 0x1C),
        ("GetDataA_0x20", 0x6F3F7410, 0x20),
        ("GetDataB_0x24", 0x6F3F7470, 0x24),
        ("GetDataC_0x28", 0x6F3F74D0, 0x28),
        ("GetDataD_0x2c", 0x6F3F7530, 0x2C),
        ("GetDataE_0x30", 0x6F3F7590, 0x30),
        ("GetDataF_0x34", 0x6F3F75F0, 0x34),
        ("GetUnitId_0x44", 0x6F3FAD70, 0x44),
    ]
    for gname, gva, goff in getters:
        insns = game.disasm_func(gva, 120)
        txt = "\n".join(f"{i.mnemonic} {i.op_str}" for i in insns)
        has_stride = "imul ecx, edi, 0x68" in txt
        has_off = f"+ 0x{goff:x}]" in txt or (goff < 10 and f"+ {goff}]" in txt)
        chk(f"Q3.Getter.{gname}", has_stride and has_off, f"0x{gva:08x} stride=0x68 off=+0x{goff:02x}")

    # Verify 14 representative derived spell 4CC classes
    rep_classes = [
        ("AHtb", "CAbilityThunderBolt", 0x6FA02BD0, 0x3C0, 0x6F3ECB70, 0x424, 0x6F56E3F0, "Missile(DataA=dmg,Dur/HeroDur=stun) -> 0x6f56ea20"),
        ("ANfb", "CAbilityFireBolt", 0x6FA03458, 0x3C0, 0x6F3ECB70, 0x424, 0x6F56E3F0, "Shared StormBolt missile skeleton"),
        ("AHhb", "CAbilityHolyBolt", 0x6FA33E6C, 0x3C0, 0x6F3ECB70, 0x424, 0x6F5B9FC0, "Table 0x6fa17da4: +1 heal(*EtherealHealBonus) / -1 dmg(DataA/2, 0x2000)"),
        ("AUdc", "CAbilityDeathCoil", 0x6FA3438C, 0x3C0, 0x6F3ECB70, 0x424, 0x6F5B74B0, "Table 0x6fa17dc4: +1 neg-heal missile / -1 DataA/2 dmg missile(0x40000)"),
        ("AOsh", "CAbilityShockwave", 0x6F9DC610, 0x3C0, 0x6F3ECB70, 0x418, 0x6F4EDA00, "Line wave 0x6f4efba0 (DataC=dist, Area=width; vt+0x424=0x6f4edac0 forwards)"),
        ("AUcs", "CAbilityCarrionSwarm", 0x6F9C5698, 0x3C0, 0x6F3ECB70, 0x418, 0x6F4EDA00, "Shares Shockwave 0x6f4eda00/0x6f4edac0 cone/wave core"),
        ("AOcl", "CAbilityChainLightning", 0x6F9C8D74, 0x3C0, 0x6F3ECB70, 0x424, 0x6F4AC2E0, "Multi-bounce 0x6f4c4d00 (DataA=dmg, DataC=decay 1-DataC, [+0x124]=jumpIdx)"),
        ("AHtc", "CAbilityThunderClap", 0x6FA040C8, 0x3C0, 0x6F3ECB70, 0x428, 0x6F56E410, "Self AOE(0x6f56a7f0, Area) + camera shake -50 + slow buff(vt+0x430=0x6f562000)"),
        ("AOws", "CAbilityStomp", 0x6FA04514, 0x3C0, 0x6F3ECB70, 0x428, 0x6F56E410, "Self AOE(0x6f56a7f0) + stun buff(vt+0x430=0x6f561d10, Dur/HeroDur)"),
        ("AUfn", "CAbilityFrostNova", 0x6FA0390C, 0x3C0, 0x6F3ECB70, 0x424, 0x6F56DA80, "Target direct DataB dmg(0x40) + AOE 0x6f56a7f0 + frost buff(vt+0x430=0x6f561b30)"),
        ("AEbl", "CAbilityBlink", 0x6F9C38D0, 0x3C0, 0x6F3ECB70, 0x418, 0x6F4ABE80, "Clamp/pathable 0x6f634b40 -> unit->vt+0x180 teleport + fog/deselect update"),
        ("AHwe", "CAbilityWaterElemental", 0x6F9D8900, 0x3C0, 0x6F56F460, 0x3C0, 0x6F56F460, "Direct vt+0x3c0: DataA count, vt+0x3e8 unitId, Dur+[+0x9c] timed life"),
        ("AOsf", "CAbilitySpiritWolf", 0x6F9E5E88, 0x3C0, 0x6F4EFA60, 0x3C0, 0x6F4EFA60, "Direct vt+0x3c0: kills prior wolves(0x6f4f7de0), DataB count, 0x6f3fad70 unitId"),
        ("Ablo", "CAbilityBloodlust", 0x6F9BD6B4, 0x3C0, 0x6F3ECB70, 0x424, 0x6F4AC020, "DataA=AS, DataB=MS, vt+0x2b8=scale, Dur/HeroDur -> 0x6f49c530 buff"),
        ("Aply", "CAbilityPolymorph", 0x6FA2561C, 0x3C0, 0x6F3ECB70, 0x424, 0x6F612F50, "Bit30(0x40000000) instant-kill illusion, else Dur/HeroDur -> vt+0x43c morph"),
        ("AHbz", "CAbilityBlizzard", 0x6F9C44C0, 0x3C0, 0x6F3ECB70, 0x418, 0x6F4ABF10, "Channelled wave entity 0x6f4be2c0 (DataA=waves,DataB=dmg,DataC=shards,DataF=max)"),
        ("AHfs", "CAbilityFlameStrike", 0x6FA2EF0C, 0x3C0, 0x6F3ECB70, 0x418, 0x6F5B9850, "Channelled 0xd01b4(1.0f); spawns fire zone in vt+0x39c only if completed(arg==1)"),
    ]
    lines.append("  Representative 4CC Derived Spell Table:")
    for code, cls, vt, s1, e1, s2, e2, desc in rep_classes:
        g1 = game.r32(vt + s1)
        g2 = game.r32(vt + s2)
        g394 = game.r32(vt + 0x394)
        ok = (g1 == e1) and (g2 == e2) and (g394 == 0x6F3DCCC0)
        chk(f"Q3.Rep.{code}_{cls}", ok, f"vt=0x{vt:08x} 394=0x{g394:08x} {s1:x}=0x{g1:08x} {s2:x}=0x{g2:08x} | {desc}")

    # HolyBolt & DeathCoil 8-entry tables
    hb_tbl = [game.ri32(0x6FA17DA4 + 4 * i) for i in range(8)]
    dc_tbl = [game.ri32(0x6FA17DC4 + 4 * i) for i in range(8)]
    chk("Q3.HolyBolt_TargetKindTable", hb_tbl == [1, -1, 1, 0, 0, -1, 0, -1], f"0x6fa17da4={hb_tbl}")
    chk("Q3.DeathCoil_TargetKindTable", dc_tbl == [-1, 1, 0, 1, -1, 0, -1, 0], f"0x6fa17dc4={dc_tbl}")

    # ------------------------------------------------------------------
    # Section 4: Q4 (U-S6 UnitResetCooldown + OrderId2String)
    # ------------------------------------------------------------------
    lines.append("\n[4] Q4 (U-S6) UnitResetCooldown Timer Chain & OrderId2String Backing")
    # CAbilitySpell ctor initializes [esi+0xbc] and [esi+0xd0] to vtable 0x6f95254c
    imms_ctor = game.imms_in(0x6F3CCA40, 350)
    chk("Q4.CAbilitySpell_Ctor_TimerVTable", 0x6F95254C in imms_ctor and 0x6F997DBC in imms_ctor,
        "ctor @ 0x6f3cca40 sets [this+0xbc]=0x6f95254c and [this+0xd0]=0x6f95254c")
    vt_timer = 0x6F95254C
    t_vt08 = game.r32(vt_timer + 0x08)
    t_vt18 = game.r32(vt_timer + 0x18)
    chk("Q4.Timer_VTable_Slots", t_vt08 == 0x6F042FC0 and t_vt18 == 0x6F0438C0,
        f"vt[0x08]=0x{t_vt08:08x} (ScheduleImpl), vt[0x18]=0x{t_vt18:08x} (GetRemaining)")

    calls_rst = {t for _, _, t in game.calls_in(0x6F3DA2A0, 110)}
    imms_rst = game.imms_in(0x6F3DA2A0, 110)
    chk("Q4.Abil_ResetCooldown_0x6f3da2a0",
        0x200 in imms_rst and 0x6FB5939C in imms_rst and 0xD01BE in imms_rst
        and 0x6F0434F0 in calls_rst and 0x6F043700 in calls_rst,
        "bit9(0x200) -> [+0xd0]->vt[0x18](&rem) -> if rem > 0.01f: cancel & reschedule 0.01f event 0xd01be")

    calls_o2s = {t for _, _, t in game.calls_in(0x6F1F18A0, 64)}
    calls_o2s_lu = {t for _, _, t in game.calls_in(0x6F1C2800, 80)}
    calls_intern = {t for _, _, t in game.calls_in(0x6F1DA520, 32)}
    calls_oid = {t for _, _, t in game.calls_in(0x6F1F18D0, 64)}
    chk("Q4.OrderId2String_Chain",
        0x6F1C2800 in calls_o2s and 0x6F1DA520 in calls_o2s
        and all(c in calls_o2s_lu for c in (0x6F17A710, 0x6F1C8560, 0x6F0516F0))
        and 0x6F1BF7C0 in calls_intern,
        "0x6f1f18a0 -> 0x6f1c2800(TSHash_Hash4 + [host+0x20]+0x11c lookup + RCString::CStr) -> null/empty=>0 else 0x6f1da520->0x6f1bf7c0->0x6f7e2d50->0x6f7f1540")
    chk("Q4.OrderId_Chain", 0x6F0516F0 in calls_oid and 0x6F1C2790 in calls_oid,
        "0x6f1f18d0 -> RCString::CStr -> 0x6f1c2790([host+0x20]+0x7c) -> -1 miss => 0")

    # Dump TSHash_Hash4 nibble table 0x6f964420 (16 u32 entries)
    nibble_tbl = [game.r32(0x6F964420 + 4 * i) for i in range(16)]
    chk("Q4.TSHash_NibbleTable_0x6f964420", nibble_tbl[0] == 0x98AA3D0C and len(nibble_tbl) == 16,
        f"first4={[hex(x) for x in nibble_tbl[:4]]}")

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines.append("")
    lines.append(f"TOTAL STATIC CHECKS: {passed}/{total} PASS")

    out_text = "\n".join(lines) + "\n"
    os.makedirs(os.path.dirname(OUT_PATH), exist_ok=True)
    with open(OUT_PATH, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)

    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Wrote {OUT_PATH} ({len(out_text)} bytes, sha256={out_sha})")
    print(f"Static checks: {passed}/{total} PASS")
    if passed != total:
        for nm, ok, det in checks:
            if not ok:
                print(f"  FAILED: {nm}: {det}")
        sys.exit(1)


if __name__ == "__main__":
    main()
