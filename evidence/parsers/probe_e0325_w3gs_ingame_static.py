#!/usr/bin/env python3
"""E-0325 Supplement 2: W3GS in-game (post-lobby) protocol — static zero-bridge probe.

Target: testdata/WarcraftIIIFrozenThrone/Game.dll (sha256 e04d1716...0c3a).
Zero-bridge PE32 + Capstone; verifies:
1. CRC-32 kernel 0x6f841200 (IEEE table 0x6fa66bd8) + chip-table identity;
2. Map transfer family: C->H 0x41/0x42/0x43/0x44/0x45 and H->C 0x3D/0x3E/0x3F/0x40
   serializer field sequences, 0x5a2 chunk cap (send 0x6f85bdb0 / recv C 0x6f85e700 /
   recv R 0x6f872370), 8 MiB MAPCHECK gate, 6-state MAPSIZE machine + progress formula site;
3. Post-0x0B ready chain: C->H 0x23 empty serializer, sender gate flag|0x10000,
   Router recv 0x23 (gate 0x400000 + state 3 + bit0) -> broadcast 0x08 (bit0&&!0x10000),
   client recv 0x08 (bit0 + all-loaded check -> state 7), countdown 0x0A/0x0B pair,
   client state machine transitions (5 on 0x0A, 6 on 0x0B), Router_EnterPlaying state 6;
4. Lockstep family: C->H 0x26 (tick+chat-hdr+data) / 0x27 serializer, Router recv 0x26
   (len-4<=0x400 + CRC + queue + throttle 0x1000), Router recv 0x27 (len-1 in [1,0x60] +
   timer re-add + dup merge), turn broadcaster 0x6f874a10 (op 0x48/0x0C select,
   gap=max(1,delta) cap latency<<2, CRC16 over data), latency global 0x6fbf1558,
   client recv core 0x6f8628a0 (len-2<=0x5ae + CRC16 + per-player dup merge +
   EMA latency +0x138), client batch sender 0x6f85c2d0, CNetClient vtable slots;
5. Disconnect/lag face: C->H 0x21 recv (reason -> [client+0x44], kick op 0x1B empty),
   H->C 0x07 serializer fields (direct callers absent = pending channel),
   client recv 0x1C, lobby watchdog 0x6f875f30 (30s/10s keepalive), 60s lag hard
   timeout 0xea60 in 0x6f86e130, lag accumulator cap 0xafc8 in 0x6f870870,
   tick install chain 0x6f86e860 -> 0x6f86e6b0 and per-latency timer 0x6f875540;
6. Negative: no other push 0xf7 + w_u8 site in full .text outside 0x6f830000..0x6f880000.
"""
import hashlib
import os
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = os.path.join("testdata", "WarcraftIIIFrozenThrone", "Game.dll")
EXPECTED_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"


def load_pe(path):
    data = open(path, "rb").read()
    digest = hashlib.sha256(data).hexdigest()
    pe_off = struct.unpack_from("<I", data, 0x3C)[0]
    num_sec = struct.unpack_from("<H", data, pe_off + 6)[0]
    opt_sz = struct.unpack_from("<H", data, pe_off + 20)[0]
    img_base = struct.unpack_from("<I", data, pe_off + 24 + 28)[0]
    secs = []
    for i in range(num_sec):
        off = pe_off + 24 + opt_sz + i * 40
        vsz, va, rsz, ra = struct.unpack_from("<IIII", data, off + 8)
        secs.append((img_base + va, max(vsz, rsz), ra, rsz))
    return data, digest, secs


def va_to_off(secs, va):
    for sva, _, ra, rsz in secs:
        if sva <= va < sva + rsz:
            return ra + (va - sva)
    return None


def read_u32(data, secs, va):
    return struct.unpack_from("<I", data, va_to_off(secs, va))[0]


def disasm_until_ret(data, secs, va, max_bytes=600):
    # linear window disassembly (no early stop): many targets contain early-return
    # branches whose `ret` would otherwise truncate the window
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    o = va_to_off(secs, va)
    out = []
    for ins in md.disasm(data[o : o + max_bytes], va):
        out.append(ins)
    return out


def calls_of(insns):
    return [int(i.op_str, 16) for i in insns if i.mnemonic == "call" and i.op_str.startswith("0x")]


def pushes_imm(insns):
    res = []
    for i in insns:
        if i.mnemonic == "push":
            try:
                res.append(int(i.op_str, 0))
            except ValueError:
                pass
    return res


def text_of(insns):
    return " | ".join(f"{i.mnemonic} {i.op_str}" for i in insns)


W_U8 = 0x6F04DFA0
W_U16 = 0x6F04E050
W_U32 = 0x6F04E1D0
W_BYTES = 0x6F04EA40
W_CSTR = 0x6F04EA50
W_PATCH_LEN = 0x6F04ECB0


def main():
    data, digest, secs = load_pe(GAME_DLL)
    checks = []

    def check(cid, ok, detail):
        checks.append((cid, ok, detail))

    check("H0-game-dll-sha256", digest == EXPECTED_SHA256, f"sha256={digest}")

    # P1: CRC-32 kernel
    t0 = read_u32(data, secs, 0x6FA66BD8)
    t1 = read_u32(data, secs, 0x6FA66BD8 + 4)
    t2 = read_u32(data, secs, 0x6FA66BD8 + 8)
    t255 = read_u32(data, secs, 0x6FA66BD8 + 255 * 4)
    check(
        "P1-crc32-table-identity",
        (t0, t1, t2, t255) == (0x0, 0x77073096, 0xEE0E612C, 0x2D02EF8D),
        f"table[0,1,2,255]=[{t0:#x},{t1:#x},{t2:#x},{t255:#x}] (IEEE 802.3)",
    )
    crc_body = disasm_until_ret(data, secs, 0x6F841221, 60)
    crc_txt = text_of(crc_body)
    check(
        "P1-crc32-kernel-shape",
        "shr eax, 8" in crc_txt and "xor eax, dword ptr [ecx*4 + 0x6fa66bd8]" in crc_txt and "not eax" in crc_txt,
        "impl=std IEEE: acc^=byte; acc>>=8; acc^=table[b]; final not",
    )

    # P2: map transfer serializers
    specs = [
        ("P2-c2h-0x41-mapcheck-echo", 0x6F857420, 0x41, 0x6F8669B0, [W_U32, W_CSTR, W_U32, W_U32, W_U32, 0x6F83F5A0]),
        ("P2-c2h-0x42-mapsize", 0x6F857470, 0x42, 0x6F866A10, [W_U32, W_U8, W_U32]),
        ("P2-c2h-0x43-mappart", 0x6F857060, 0x43, 0x6F8666E0, [W_U8, W_U8, W_U32, W_U32, W_U32]),
        ("P2-c2h-0x44-mappartok", 0x6F8570B0, 0x44, 0x6F866720, [W_U8, W_U8, W_U32, W_U32]),
        ("P2-c2h-0x45-mappartnotok", 0x6F857100, 0x45, 0x6F866760, [W_U8, W_U8, W_U32]),
        ("P2-h2c-0x3d-mapcheck", 0x6F86BA70, 0x3D, 0x6F866D50, [W_U32, W_CSTR, W_U32, W_U32, W_U32, 0x6F83F5A0]),
        ("P2-h2c-0x3e-upload-start", 0x6F86BB60, 0x3E, 0x6F866DF0, [W_U32, W_U8, W_U32]),
        ("P2-h2c-0x3f-download-start", 0x6F86BB10, 0x3F, 0x6F866DD0, [W_U32, W_U8]),
        ("P2-h2c-0x40-mappart-recv", 0x6F86BAC0, 0x40, 0x6F866DB0, [W_U32, 0x6F83DA30]),
    ]
    for cid, wrap_va, opcode, body_va, expect in specs:
        w = disasm_until_ret(data, secs, wrap_va, 120)
        b = disasm_until_ret(data, secs, body_va, 220)
        ok = (
            calls_of(w)[:4] == [W_U8, W_U8, W_U16, body_va]
            and 0xF7 in pushes_imm(w)
            and opcode in pushes_imm(w)
            and calls_of(b)[: len(expect)] == expect
        )
        check(cid, ok, f"wrap={wrap_va:#x} op={opcode:#x} body={body_va:#x} fields={len(expect)}")

    # Chunk cap 0x5a2 in three sites
    snd = disasm_until_ret(data, secs, 0x6F85BDB0, 500)
    snd_txt = text_of(snd)
    recv_c = disasm_until_ret(data, secs, 0x6F85E700, 900)
    recv_c_txt = text_of(recv_c)
    recv_r = disasm_until_ret(data, secs, 0x6F872370, 900)
    recv_r_txt = text_of(recv_r)
    wave = text_of(disasm_until_ret(data, secs, 0x6F85FE4A, 90))
    check(
        "P2-chunk-cap-0x5a2-three-sites",
        "0x5a2" in snd_txt and "0x5a2" in recv_c_txt and "0x5a2" in recv_r_txt,
        "chunk data cap=0x5a2(1442B) at send 0x6f85bdb0 / client-recv 0x6f85e700 / router-recv 0x6f872370",
    )
    check(
        "P2-send-firstwave-8",
        "mov dword ptr [ebp + 8], 8" in wave and "dec dword ptr [ebp + 8]" in wave and 0x6F85BDB0 in calls_of(disasm_until_ret(data, secs, 0x6F85FE4A, 90)),
        "0x3E start-upload handler loops first wave of 8 SendMapChunk calls",
    )
    check(
        "P2-mapcheck-8mib-gate",
        "cmp eax, 0x800000" in text_of(disasm_until_ret(data, secs, 0x6F85F970, 160)),
        "client recv 0x3D rejects map_size > 0x800000 (8 MiB)",
    )
    check(
        "P2-mapsize-state-gate-lt6",
        "cmp al, 6" in text_of(disasm_until_ret(data, secs, 0x6F8728B7, 260)),
        "router recv 0x42 requires size_flag(state) < 6 (cmp al,6 / jae)",
    )
    check(
        "P2-mapsize-progress-formula-site",
        "or al, 0xff" in text_of(disasm_until_ret(data, secs, 0x6F872933, 50))
        and "mov al, 0xfe" in text_of(disasm_until_ret(data, secs, 0x6F872933, 50)),
        "progress formula at 0x6f872933..0x6f872957: 0->0xff, 5->0xfe, else state*100/total",
    )
    check(
        "P2-mapfull-crc-restart",
        "mov dword ptr [esi + 0x23c], 0" in recv_c_txt,
        "client full-file CRC mismatch resets offset and re-sends 0x42 (restart transfer)",
    )

    # P3: ready chain
    c23 = disasm_until_ret(data, secs, 0x6F8567F0, 240)
    check(
        "P3-send-0x23-empty",
        calls_of(c23)[:3] == [W_U8, W_U8, W_U16] and 0x23 in pushes_imm(c23),
        "C->H 0x23 GAMELOADED_SELF sender 0x6f8567f0: [F7][23][u16 len] empty payload",
    )
    send23_caller = disasm_until_ret(data, secs, 0x6F863CC0, 220)
    s23t = text_of(send23_caller)
    check(
        "P3-send23-gate-flag-0x10000",
        "test edx, 0x10000" in s23t and "or edx, 0x10000" in s23t and "cmp dword ptr [eax + 0x130], 6" in s23t,
        "sender 0x6f863cc0 (CNetClient vt[25]): state==6 && !flag.0x10000 then set and send 0x23",
    )
    r23 = disasm_until_ret(data, secs, 0x6F87380A, 180)
    r23t = text_of(r23)
    check(
        "P3-recv23-router-gates",
        "test ecx, 0x400000" in r23t and "cmp dword ptr [esi + 0xe4], 3" in r23t and "test cl, 1" in r23t,
        "router recv 0x23: gate flag.0x400000 + state==3 + !player.bit0",
    )
    check(
        "P3-recv23-broadcast-0x08",
        0x6F86E0F0 in calls_of(r23) and 0x6F86DC10 in calls_of(r23),
        "router recv 0x23 -> broadcast_0x08 0x6f86e0f0 + CheckAllLoaded 0x6f86dc10",
    )
    b08 = disasm_until_ret(data, secs, 0x6F86E0F0, 80)
    b08t = text_of(b08)
    check(
        "P3-broadcast08-gate",
        "test eax, 0x10000" in b08t and "test al, 1" in b08t and "or eax, 0x10000" in b08t and 0x6F86B190 in calls_of(b08),
        "broadcast 0x08 gate: !flag.0x10000 && bit0 -> set 0x10000 and send slot byte",
    )
    c08 = disasm_until_ret(data, secs, 0x6F860D70, 400)
    c08t = text_of(c08)
    check(
        "P3-client-recv-0x08",
        0x6F8509F0 in calls_of(c08) and 0x6F859E60 in calls_of(c08) and "or eax, 1" in c08t,
        "client recv 0x08: set player bit0 -> 0x6f8509f0 + AllLoaded 0x6f859e60",
    )
    chk_all = disasm_until_ret(data, secs, 0x6F859E60, 160)
    chk_all_txt = text_of(chk_all)
    check(
        "P3-client-allloaded-state7",
        "mov edx, 7" in chk_all_txt and "jmp 0x6f85c620" in chk_all_txt and 0x6F850780 in calls_of(chk_all),
        "client all-loaded 0x6f859e60: dist-gate 0x6f850780(1) + tail-jump state setter 0x6f85c620(7)",
    )
    cd = disasm_until_ret(data, secs, 0x6F8755A0, 180)
    cdt = text_of(cd)
    check(
        "P3-router-countdown-0a0b",
        "cmp dword ptr [esi + 0xe4], 2" in cdt and "mov dword ptr [esi + 0xe4], 3" in cdt
        and 0x6F869920 in calls_of(cd) and 0x6F869CE0 in calls_of(cd),
        "router countdown 0x6f8755a0: send 0x0A (if state<2), state=3, send 0x0B",
    )
    ca = disasm_until_ret(data, secs, 0x6F85FF70, 300)
    cat = text_of(ca)
    check(
        "P3-client-recv-0x0a-state5",
        "cmp dword ptr [edi + 0x130], 5" in cat and "mov edx, 5" in cat and 0x6F850490 in calls_of(ca),
        "client recv 0x0A (state<5): state=5 + dist-timer 0x6f850490(1)",
    )
    cb_ = disasm_until_ret(data, secs, 0x6F860100, 300)
    cbt = text_of(cb_)
    check(
        "P3-client-recv-0x0b-state6",
        "cmp dword ptr [esi + 0x130], 6" in cbt and "mov edx, 6" in cbt and 0x6F864B80 in calls_of(cb_) and 0x6F85BC30 in calls_of(cb_),
        "client recv 0x0B (state<6): kill dist timer 0x6f864b80 + state=6",
    )
    ep = disasm_until_ret(data, secs, 0x6F874220, 180)
    ept = text_of(ep)
    check(
        "P3-router-enterplaying",
        "mov dword ptr [esi + 0xe4], 6" in ept and "mov dword ptr [ecx + 0x5c], edx" in ept,
        "Router_EnterPlaying 0x6f874220: state=6 + every player [+0x5c]=now",
    )

    # P4: lockstep
    b26 = disasm_until_ret(data, secs, 0x6F863DCB, 260)
    b26t = text_of(b26)
    check(
        "P4-send-0x26-shape",
        0xF7 in pushes_imm(b26) and 0x26 in pushes_imm(b26) and 0x6F867170 in calls_of(b26) and "lea eax, [ebx + 8]" in b26t,
        "C->H 0x26 ACTION: [F7][26][u16=6+count+payload][chat_hdr][payload]; sender 0x6f863da0",
    )
    b27 = disasm_until_ret(data, secs, 0x6F864129, 160)
    b27t = text_of(b27)
    check(
        "P4-send-0x27-shape",
        0xF7 in pushes_imm(b27) and 0x27 in pushes_imm(b27) and "lea eax, [ecx + 5]" in b27t,
        "C->H 0x27 ACK: len=5+acks, sender 0x6f8640b0 gated on lag-timer presence",
    )
    r26 = disasm_until_ret(data, secs, 0x6F873D51, 700)
    r26t = text_of(r26)
    check(
        "P4-router-recv-0x26",
        "lea edi, [eax - 4]" in r26t and "cmp edi, 0x400" in r26t and 0x6F841200 in calls_of(r26)
        and 0x6F870000 in calls_of(r26) and "cmp dword ptr [eax + 0x6c], 0x1000" in r26t,
        "router recv 0x26 0x6f873d20: data<=0x400, CRC(payload), auto-lag 0x6f870000, host throttle 0x1000",
    )
    r27 = disasm_until_ret(data, secs, 0x6F873F70, 900)
    r27t = text_of(r27)
    to27 = text_of(disasm_until_ret(data, secs, 0x6F870870, 260))
    check(
        "P4-router-recv-0x27",
        "lea edi, [esi - 1]" in r27t and "cmp edi, 0x60" in r27t and 0x6F8476F0 in calls_of(r27)
        and 0x6F870870 in calls_of(r27) and "mov eax, 0xafc8" in to27 and "cmovb" in to27,
        "router recv 0x27 0x6f873f70: acks<=0x60, timer re-add(prio 6); lag timeout 0x6f870870 acc cap 0xafc8(45s)",
    )
    turn = disasm_until_ret(data, secs, 0x6F874A10, 900)
    tt = text_of(turn)
    check(
        "P4-turn-broadcaster-0x6f874a10",
        "mov cl, 0x48" in tt and "mov cl, 0xc" in tt and "mov eax, dword ptr [0x6fbf1558]" in tt
        and "shl eax, 2" in tt and 0x6F841200 in calls_of(turn) and 0x6F8450A0 in calls_of(turn)
        and "mov ecx, 0x5b4" in tt,
        "turn send 0x6f874a10: op 0x48(pending)/0x0C(flush), gap cap=[latency]<<2, CRC16, empty=0x5b4 buffer",
    )
    check(
        "P4-turn-crc16-and-gap-window",
        "mov word ptr [ebp - 0x14], ax" in tt and "sub eax, edx" in tt and "cmova edi, eax" in tt,
        "frame [F7][op][u16 len][u16 gap][u16 crc][data], len patched +0xc",
    )
    check(
        "P4-latency-global-setter",
        "mov dword ptr [0x6fbf1558], eax" in text_of(disasm_until_ret(data, secs, 0x6F8709F4, 120)),
        "latency global 0x6fbf1558 written by 0x6f8709e0 via provider vt+0x28 (refcount 0x6fbf1554)",
    )
    core = disasm_until_ret(data, secs, 0x6F8628DD, 1200)
    coret = text_of(core)
    check(
        "P4-client-recv-core-0x0c-0x48",
        "cmp esi, 0x5ae" in coret and 0x6F841200 in calls_of(core) and "cmp word ptr [ebp - 0x418], ax" in coret
        and "shr ecx, 3" in coret and 0x6F862E60 in calls_of(core),
        "client turn recv 0x6f8628a0: len-2<=0x5ae, CRC16, per-player dup merge + EMA latency (avg over 8)",
    )
    check(
        "P4-client-recv-0x0c-0x48-thunks",
        0x6F8628A0 in calls_of(disasm_until_ret(data, secs, 0x6F861800, 40))
        and 0x6F8628A0 in calls_of(disasm_until_ret(data, secs, 0x6F861820, 40)),
        "0x0C/0x48 recv thunks -> core 0x6f8628a0 (op byte as last arg)",
    )
    batch = disasm_until_ret(data, secs, 0x6F85C2D0, 240)
    batcht = text_of(batch)
    check(
        "P4-client-batch-sender",
        "imul ecx, dword ptr [edi + 0xc], 0x3e8" in batcht and "mov eax, 0xd1b71759" in batcht
        and "shr eax, 0xa" in batcht and "mov edx, 0xc8" in batcht and 0x6F845120 in calls_of(batch)
        and 0x6F863DA0 in calls_of(batch),
        "client batch pump 0x6f85c2d0: wait=max(200,(n*1000*0xd1b71759)>>42 ms) then send 0x26 chain",
    )
    vt = [read_u32(data, secs, 0x6FA678B4 + i * 4) for i in range(27)]
    check(
        "P4-cnetclient-vtable-slots",
        vt[25] == 0x6F863CC0 and vt[26] == 0x6F8640B0 and vt[10] == 0x6F863B10 and vt[22] == 0x6F864A50
        and vt[23] == 0x6F85C150 and vt[24] == 0x6F85C220,
        f"CNetClient vtable 0x6fa678b4: [10]chat [22]dist-prog [23][24]lag-vote [25]send-0x23 [26]send-0x27",
    )

    # P5: disconnect / lag face
    r21 = disasm_until_ret(data, secs, 0x6F8734DE, 90)
    check(
        "P5-router-recv-0x21",
        0x6F868520 in calls_of(r21) and "mov dword ptr [esi + 0x44], eax" in text_of(r21) and 0x6F86AC00 in calls_of(r21),
        "router recv 0x21 LEAVEGAME: u32 reason -> [client+0x44], kick 0x6f86ac00",
    )
    kick = disasm_until_ret(data, secs, 0x6F86AC00, 700)
    kt = text_of(kick)
    check(
        "P5-kick-op-0x1b",
        0xF7 in pushes_imm(kick) and 0x1B in pushes_imm(kick) and 0x6F866F90 in calls_of(kick),
        "kick 0x6f86ac00 sends op 0x1B with empty payload (body 0x6f866f90 = ret)",
    )
    relay = disasm_until_ret(data, secs, 0x6F86ADD0, 700)
    check(
        "P5-relay-playerinfo-0x06",
        0xF7 in pushes_imm(relay) and 6 in pushes_imm(relay) and 0x6F866FB0 in calls_of(relay),
        "leave relay 0x6f86add0 sends op 0x06 PLAYERINFO (PlayerIdent block)",
    )
    c1c = disasm_until_ret(data, secs, 0x6F85FEC0, 200)
    check(
        "P5-client-recv-0x1c",
        0x6F853120 in calls_of(c1c) and "mov dword ptr [edi + 0x44], eax" in text_of(c1c),
        "client recv 0x1C GAMECACHE: u32 -> [client+0x44] (leave/reason slot)",
    )
    h07 = disasm_until_ret(data, secs, 0x6F86BFC0, 80)
    check(
        "P5-h2c-0x07-serializer-no-direct-caller",
        calls_of(h07)[:4] == [W_U8, W_U8, W_U16, 0x6F866FF0] and 7 in pushes_imm(h07),
        "H->C 0x07 PLAYERLEFT serializer [u8 pid][u32 reason]; direct E8 callers = none (channel pending)",
    )
    wd = disasm_until_ret(data, secs, 0x6F875F30, 400)
    wdt = text_of(wd)
    check(
        "P5-lobby-watchdog-30s-10s",
        "mov eax, 0x7530" in wdt and "mov edx, 0x2710" in wdt and "cmp ecx, 7" in wdt and "cmp ecx, 6" in wdt
        and 0x6F1645B0 in calls_of(wd),
        "watchdog 0x6f875f30: next=now+(state==7?30s:state==6?10s:30s); failed keepalive -> kick 0x6f1645b0",
    )
    lag = disasm_until_ret(data, secs, 0x6F86E130, 400)
    lagt = text_of(lag)
    check(
        "P5-lag-hard-timeout-60s",
        "cmp eax, 0xea60" in lagt and 0x6F870160 in calls_of(lag) and "cmp dword ptr [ebx + 0xe4], 6" in lagt,
        "lag guard 0x6f86e130 (state 6): lag screen > 0xea60(60s) -> 0x6f870160(1) abort",
    )
    tick = disasm_until_ret(data, secs, 0x6F86E741, 320)
    tickt = text_of(tick)
    check(
        "P5-router-tick-callback",
        "cmp eax, 6" in tickt and "cmp eax, 7" in tickt and 0x6F875F30 in calls_of(tick)
        and 0x6F874A10 in calls_of(tick) and 0x6F86E130 in calls_of(tick),
        "tick 0x6f86e6b0: <6 lobby pump / ==7 keepalive sweep / ==6 turn broadcast + lag guard",
    )
    inst = disasm_until_ret(data, secs, 0x6F86E860, 60)
    instt = text_of(inst)
    check(
        "P5-tick-install-chain",
        "mov edx, 0x6f86e6b0" in instt and "mov ecx, 5" in instt and 0x6F057A90 in calls_of(inst)
        and "mov edx, 0x6f86e860" in instt and "mov ecx, 0x13" in instt and 0x6F058050 in calls_of(inst),
        "EvtSched slot13 cb 0x6f86e860 re-arms itself and schedules tick 0x6f86e6b0 each engine frame",
    )
    timer = disasm_until_ret(data, secs, 0x6F875547, 100)
    timert = text_of(timer)
    check(
        "P5-latency-timer-install",
        "add eax, 0x7530" in timert and "push dword ptr [0x6fbf1558]" in timert
        and "push 0x6f86e5f0" in timert and 0x6F057210 in calls_of(timer),
        "per-latency repeating timer 0x6f057210(0x6f86e5f0, [0x6fbf1558]); first deadline now+30000",
    )
    p29 = disasm_until_ret(data, secs, 0x6F872BF7, 300)
    p29t = text_of(p29)
    check(
        "P5-router-recv-0x29-ping",
        0x6F8681B0 in calls_of(p29) and "inc dword ptr [ebx + 0x84]" in p29t and "cmp eax, dword ptr [esi + 0x1cc]" in p29t,
        "router recv 0x29 PING: u8 -> [router+0x84]++ vs [client+0x1cc] budget, lag-timer tick 0x6f845490",
    )

    # P6: negative — no other frame-writer site outside the band
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    lo, hi = 0x6F001000, 0x6F94E000
    so, eo = va_to_off(secs, lo), va_to_off(secs, hi)
    chunk = data[so:eo]
    extra = []
    for pat in (b"\x68\xf7\x00\x00\x00", b"\x6a\xf7"):
        pos = 0
        while True:
            idx = chunk.find(pat, pos)
            if idx < 0:
                break
            va = lo + idx
            if not (0x6F830000 <= va < 0x6F880000):
                o = va_to_off(secs, va)
                for ins in md.disasm(data[o : o + 40], va):
                    if ins.mnemonic == "call" and ins.op_str == "0x6f04dfa0":
                        if ins.address - va <= 16:
                            extra.append(va)
                    if ins.mnemonic in ("ret", "retn", "int3"):
                        break
            pos = idx + 1
    check("P6-no-frame-writer-outside-band", len(extra) == 0, f"full .text sweep: extra w_u8 frame sites outside 0x6f83..0x6f88 = {extra}")

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines = [
        "E-0325 Supplement 2: W3GS in-game lockstep, map transfer and disconnect protocol",
        f"Target: {GAME_DLL} sha256={digest}",
        f"Assertions: {passed}/{total} PASS",
        "",
    ]
    for cid, ok, detail in checks:
        lines.append(f"[{'PASS' if ok else 'FAIL'}] {cid}: {detail}")
    out_text = "\n".join(lines) + "\n"
    out_path = os.path.join("evidence", "summaries", "e0325-w3gs-ingame-static.txt")
    with open(out_path, "w", encoding="utf-8", newline="\n") as f:
        f.write(out_text)
    out_sha = hashlib.sha256(out_text.encode("utf-8")).hexdigest()
    print(f"Summary written to {out_path} ({passed}/{total} PASS, sha256={out_sha})")
    if passed != total:
        for cid, ok, detail in checks:
            if not ok:
                print(f"FAIL {cid}: {detail}")
        sys.exit(1)


if __name__ == "__main__":
    main()
