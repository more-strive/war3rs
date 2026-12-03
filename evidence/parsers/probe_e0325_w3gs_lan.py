#!/usr/bin/env python3
"""E-0325 增补一：局域网 W3GS（0xF7）UDP 6112 广播发现与 TCP 建房/加入/大厅同步协议真字节探针。

零桥纯静态读取 testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 e04d1716...0c3a），
以 PE32 + Capstone x86-32 验证：
1. NetProviderLTCP 工厂 (0x6f84ab40, 0x6bcB, NetProviderLTCP.cpp) 与 40 槽 vtable (0x6fa67654)；
2. UDP 6112 (0x17e0) 绑定 (0x6f84a960) 与接收回调 (0x6f84a720: 魔数 0xF7, max payload 0xffb)
   及 5 分支跳表 0x6f84b400 / 0x6f84b484 (0x2f..0x33)；
3. 全部 5 种 UDP 包帧头 + 载荷序列化体与 GameInfoBlock (0x6f83f3e0) 逐字段调用序列；
4. TCP 核心握手与大厅同步包 (0x01 PING, 0x04 SLOTINFOJOIN, 0x05 REJECTJOIN, 0x06 PLAYERINFO,
   0x07 PLAYERLEFT, 0x09 SLOTINFO, 0x0a COUNTDOWN_START, 0x0b COUNTDOWN_END, 0x0f CHAT_FROM_HOST,
   0x1e REQJOIN, 0x21 LEAVEGAME, 0x3d MAPCHECK, 0x42 MAPSIZE, 0x46 PONG) 及 3 个公共子块
   (0x6f83f530 玩家身份块, 0x6f83eb10 16B sockaddr, 0x6f83f5a0 20B SHA-1, 0x6f866690 聊天头)。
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
    o = va_to_off(secs, va)
    return struct.unpack_from("<I", data, o)[0]


def read_cstr(data, secs, va):
    o = va_to_off(secs, va)
    end = data.find(b"\x00", o, o + 256)
    return data[o:end].decode("latin1")


def disasm_until_ret(data, secs, va, max_bytes=420):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    o = va_to_off(secs, va)
    out = []
    for ins in md.disasm(data[o : o + max_bytes], va):
        out.append(ins)
        if ins.mnemonic in ("ret", "retn", "int3"):
            break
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


def main():
    data, digest, secs = load_pe(GAME_DLL)
    checks = []

    def check(cid, ok, detail):
        checks.append((cid, ok, detail))

    check("H0-game-dll-sha256", digest == EXPECTED_SHA256, f"sha256={digest}")

    # Q1: NetProviderLTCP factory, ctor, vtable
    fac = disasm_until_ret(data, secs, 0x6F84AB40, 200)
    src_name = read_cstr(data, secs, 0x6FA676F8)
    check(
        "Q1-factory-alloc-ctor",
        0x6BC in pushes_imm(fac) and 0x6F84A360 in calls_of(fac) and src_name == "NetProviderLTCP.cpp",
        f"alloc=0x6bc ctor=0x6f84a360 src={src_name}",
    )
    ctor = disasm_until_ret(data, secs, 0x6F84A360, 260)
    ctor_text = " | ".join(f"{i.mnemonic} {i.op_str}" for i in ctor)
    check(
        "Q1-ctor-vtable-base",
        "0x6fa67654" in ctor_text and 0x6F84E250 in calls_of(ctor),
        "vtable=0x6fa67654 base_ctor=0x6f84e250",
    )
    vt_slots = [read_u32(data, secs, 0x6FA67654 + i * 4) for i in range(20)]
    check(
        "Q1-vtable-key-slots",
        vt_slots[1] == 0x6F84AE40
        and vt_slots[3] == 0x6F84A960
        and vt_slots[4] == 0x6F84B7D0
        and vt_slots[5] == 0x6F84B850
        and vt_slots[15] == 0x6F84B2E0
        and vt_slots[17] == 0x6F84AFC0
        and vt_slots[18] == 0x6F84B1D0
        and vt_slots[19] == 0x6F84B130,
        f"init={vt_slots[1]:#x} udp_bind={vt_slots[3]:#x} search={vt_slots[4]:#x} adv={vt_slots[17]:#x} refresh={vt_slots[18]:#x} unadv={vt_slots[19]:#x}",
    )

    # Q2: UDP 6112 bind, 5s refresh timer, recv callback & 5-way jump table
    udp_bind = disasm_until_ret(data, secs, 0x6F84A960, 120)
    udp_bind_txt = " | ".join(f"{i.mnemonic} {i.op_str}" for i in udp_bind)
    check(
        "Q2-udp-bind-6112-cb",
        "0x17e0" in udp_bind_txt and "0x6f84a720" in udp_bind_txt,
        "port=6112(0x17e0) recv_cb=0x6f84a720",
    )
    adv_tail = disasm_until_ret(data, secs, 0x6F84B0B5, 160)
    check(
        "Q2-adv-5000ms-timer",
        0x1388 in pushes_imm(adv_tail) and 0x6F8499F0 in calls_of(adv_tail),
        "creategame_send=0x6f8499f0 refresh_interval_ms=5000(0x1388)",
    )
    recv_cb = disasm_until_ret(data, secs, 0x6F84A836, 220)
    recv_txt = " | ".join(f"{i.mnemonic} {i.op_str}" for i in recv_cb)
    check(
        "Q2-recv-header-magic-maxlen",
        "0xf7" in recv_txt and "0xffb" in recv_txt and 0x6F84B400 in calls_of(recv_cb),
        "magic=0xf7 max_payload=0xffb(4091) dispatch=0x6f84b400",
    )
    jt = [read_u32(data, secs, 0x6F84B484 + i * 4) for i in range(5)]
    check(
        "Q2-udp-5way-jumptable",
        jt == [0x6F84B418, 0x6F84B42D, 0x6F84B442, 0x6F84B457, 0x6F84B46C],
        f"0x2f..0x33={[hex(x) for x in jt]}",
    )

    # Q3: All 5 UDP packet serializers + GameInfoBlock
    W_U8 = 0x6F04DFA0
    W_U16 = 0x6F04E050
    W_U32 = 0x6F04E1D0
    W_BYTES = 0x6F04EA40
    W_CSTR = 0x6F04EA50
    W_PATCH_LEN = 0x6F04ECB0

    udp_specs = [
        ("Q3-udp-0x2f-searchgame", 0x6F84A260, 0x2F, 0x6F866840, [W_U32, W_U32, W_U32]),
        (
            "Q3-udp-0x30-gameinfo",
            0x6F84A170,
            0x30,
            0x6F866790,
            [W_U32, W_U32, W_U32, W_U32, 0x6F83F3E0, W_U32, W_U32, W_U32, W_U16],
        ),
        ("Q3-udp-0x31-creategame", 0x6F84A1C0, 0x31, 0x6F866800, [W_U32, W_U32, W_U32]),
        ("Q3-udp-0x32-refreshgame", 0x6F84A2B0, 0x32, 0x6F866870, [W_U32, W_U32, W_U32]),
        ("Q3-udp-0x33-decreategame", 0x6F84A210, 0x33, 0x6F866830, [W_U32]),
    ]
    for cid, wrap_va, opcode, body_va, expect_calls in udp_specs:
        w = disasm_until_ret(data, secs, wrap_va, 120)
        b = disasm_until_ret(data, secs, body_va, 200)
        w_calls = calls_of(w)
        b_calls = calls_of(b)
        w_pushes = pushes_imm(w)
        ok = (
            w_calls == [W_U8, W_U8, W_U16, body_va, W_PATCH_LEN]
            and 0xF7 in w_pushes
            and opcode in w_pushes
            and b_calls == expect_calls
        )
        check(cid, ok, f"wrap={wrap_va:#x} op={opcode:#x} body={body_va:#x} fields={len(b_calls)}")

    gib = disasm_until_ret(data, secs, 0x6F83F3E0, 120)
    check(
        "Q3-gameinfo-block-0x6f83f3e0",
        calls_of(gib) == [W_CSTR, W_CSTR, W_CSTR, W_U32, W_U32],
        "fields=[cstr game_name, cstr pwd, cstr stat_str, u32 slots_total, u32 game_type]",
    )

    # Q4: Core TCP handshake & lobby sync packet serializers + sub-blocks
    tcp_specs = [
        ("Q4-tcp-0x01-ping", 0x6F86B930, 0x01, 0x6F866CD0, [W_U32]),
        ("Q4-tcp-0x04-slotinfojoin", 0x6F86BED0, 0x04, 0x6F866F50, [W_U16, W_BYTES, W_U8, 0x6F83EB10]),
        ("Q4-tcp-0x05-rejectjoin", 0x6F86BE80, 0x05, 0x6F866F40, [W_U32]),
        ("Q4-tcp-0x06-playerinfo", 0x6F86BF70, 0x06, 0x6F866FB0, [W_U32, W_U8, 0x6F83F530, 0x6F83EB10, 0x6F83EB10]),
        ("Q4-tcp-0x07-playerleft", 0x6F86BFC0, 0x07, 0x6F866FF0, [W_U8, W_U32]),
        ("Q4-tcp-0x09-slotinfo", 0x6F86BC50, 0x09, 0x6F866E50, [W_U16, W_BYTES]),
        ("Q4-tcp-0x0a-countdown-start", 0x6F86BC00, 0x0A, 0x6F866E40, []),
        ("Q4-tcp-0x0b-countdown-end", 0x6F86BCA0, 0x0B, 0x6F866E80, []),
        (
            "Q4-tcp-0x1e-reqjoin",
            0x6F8576F0,
            0x1E,
            0x6F866B90,
            [W_U32, W_U32, W_CSTR, W_U16, W_U32, 0x6F83F530, 0x6F83EB10],
        ),
        ("Q4-tcp-0x21-leavegame", 0x6F857740, 0x21, 0x6F866BF0, [W_U32]),
        ("Q4-tcp-0x3d-mapcheck", 0x6F86BA70, 0x3D, 0x6F866D50, [W_U32, W_CSTR, W_U32, W_U32, W_U32, 0x6F83F5A0]),
        ("Q4-tcp-0x42-mapsize", 0x6F857470, 0x42, 0x6F866A10, [W_U32, W_U8, W_U32]),
        ("Q4-tcp-0x46-pong", 0x6F8578D0, 0x46, 0x6F866CE0, [W_U32]),
    ]
    for cid, wrap_va, opcode, body_va, expect_calls in tcp_specs:
        w = disasm_until_ret(data, secs, wrap_va, 120)
        b = disasm_until_ret(data, secs, body_va, 220)
        w_calls = calls_of(w)
        b_calls = calls_of(b)
        w_pushes = pushes_imm(w)
        ok = (
            w_calls == [W_U8, W_U8, W_U16, body_va, W_PATCH_LEN]
            and 0xF7 in w_pushes
            and opcode in w_pushes
            and b_calls == expect_calls
        )
        check(cid, ok, f"wrap={wrap_va:#x} op={opcode:#x} body={body_va:#x} fields={len(b_calls)}")

    # Sub-blocks & chat forward
    pblk = disasm_until_ret(data, secs, 0x6F83F530, 80)
    check(
        "Q4-sub-player-ident-0x6f83f530",
        calls_of(pblk) == [W_CSTR, W_U8, W_BYTES],
        "fields=[cstr name, u8 extra_len, bytes[extra_len]]",
    )
    sblk = disasm_until_ret(data, secs, 0x6F83EB10, 40)
    check(
        "Q4-sub-sockaddr-0x6f83eb10",
        calls_of(sblk) == [W_BYTES] and 0x10 in pushes_imm(sblk),
        "len=16B(0x10)",
    )
    hblk = disasm_until_ret(data, secs, 0x6F83F5A0, 40)
    check(
        "Q4-sub-sha1-0x6f83f5a0",
        calls_of(hblk) == [W_BYTES] and 0x14 in pushes_imm(hblk),
        "len=20B(0x14)",
    )
    chat_hdr = disasm_until_ret(data, secs, 0x6F866690, 80)
    check(
        "Q4-sub-chat-hdr-0x6f866690",
        calls_of(chat_hdr) == [W_U8, 0x6F04E350, W_U8],
        "fields=[u8 to_count, bytes[to_count], u8 from_pid]",
    )
    chat_fwd = disasm_until_ret(data, secs, 0x6F8736C4, 160)
    chat_fwd_pushes = pushes_imm(chat_fwd)
    check(
        "Q4-tcp-0x0f-chat-from-host",
        0xF7 in chat_fwd_pushes and 0x0F in chat_fwd_pushes and 0x6F1648E0 in calls_of(chat_fwd),
        "rewrite_op=0x0f send=0x6f1648e0 broadcast_0xff_or_pids",
    )

    passed = sum(1 for _, ok, _ in checks if ok)
    total = len(checks)
    lines = [
        "E-0325 Supplement 1: W3GS LAN UDP 6112 Discovery & TCP Lobby Protocol",
        f"Target: {GAME_DLL} sha256={digest}",
        f"Assertions: {passed}/{total} PASS",
        "",
    ]
    for cid, ok, detail in checks:
        lines.append(f"[{'PASS' if ok else 'FAIL'}] {cid}: {detail}")
    out_text = "\n".join(lines) + "\n"
    out_path = os.path.join("evidence", "summaries", "e0325-w3gs-lan.txt")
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
