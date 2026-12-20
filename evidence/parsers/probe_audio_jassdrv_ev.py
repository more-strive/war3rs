# -*- coding: utf-8 -*-
# AUDIO-JASSDRV-EV 探针（audio 台账轮 97·probe_audio_jassdrv_ev.py）：e0291 轮 96 沿留①
# ＝S1 0x6f6fc280 own-body 全 SEQ＝264B/89 ret_cc8（e0300 既档 extent join [0x6f6fc280,0x6f6fc388)
#   ·pre_cc 5·GS cookie [0x6fb6a774]）＝AI 脚本装载驱动体逐支读法
# ＝S2 串带与选择开关＝common.j 0x6f966490 双站（e0212 既档 join）/blizzard.j 0x6f96649c（e0212 join）
#   /0x6fa55bb4='common.ai'＋cmove edi,eax＝AI 单元选择开关（e0211「AI 单元={common.j,common.ai,
#   AI 脚本名}」既档逐位 join）
# ＝S3 装载语境站＝语法检查器调起站 0x6f6fc29b→0x6f6f5d00（e0330:20 既档 join·站级落实）/
#   FUN_6f6f5c40 两站 0x6f6fc2a5/0x6f6fc2d4（e0300 既档 join）/编译驱动站 0x6f6fc34c→0x6f7eacd0
#   ＋初始化站 0x6f6fc361→0x6f7e3920（e0211 join）/Storm!501 拷名站 0x6f6fc311 入 DAT_6fbedc98＋
#   [0x6fbedb6c]=0 清旗（e0211 join）
# ＝S4 thunk/释放域＝0x6f120634＝Storm!501（IAT 0x6f94e680 slot60 ord501 机读）/0x6f1206a6＝
#   Storm!280（IAT 0x6f94e6cc slot79 ord280 机读·读名释放双站＋失败垫站）/GS check 0x6f771125
#   三站/7 槽装载单元栈构造逐字段（edx=0x6f70a020）
# ＝S5 入口四通道全零定谳＝E8 零/E9 零/jcc 滑窗零（rel8 70-7F/EB＋rel32 0F80-8F 全 .text 扫描）/
#   dw 全文件零＝静态零进入通道（函数指针/vt/表槽候选·运行期可达性承原样沿留他机）＝语法检查器
#   单体带界 join（0x6f6f5d00 线性 walk→iend 0x6f6fc1f4＝e0330 span 邻接核）
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder gen_probe97.py 自 Game.dll 机械读数注入零手抄；--write 双跑＋--check 同哈希；
#   全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off

REPO = os.path.dirname(os.path.dirname(HERE))
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUMMARY_REL = os.path.join("evidence", "summaries", "audio-jassdrv-ev.txt")
NL = chr(10)
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256, "S0 target sha"

PIN = {"drv": {"start": 1869595264, "iend": 1869595528, "size": 264, "count": 89, "kind": "ret_cc8", "pre_cc": 5, "sha256": "19881a081228545a374a38cc81d578e462e03aa552c57cc13d79ae4d8dec1a80", "seq": [[1869595264, "55", "push", "ebp"], [1869595265, "8bec", "mov", "ebp, esp"], [1869595267, "83ec2c", "sub", "esp, 0x2c"], [1869595270, "a174a7b66f", "mov", "eax, dword ptr [0x6fb6a774]"], [1869595275, "33c5", "xor", "eax, ebp"], [1869595277, "8945fc", "mov", "dword ptr [ebp - 4], eax"], [1869595280, "53", "push", "ebx"], [1869595281, "56", "push", "esi"], [1869595282, "8b7508", "mov", "esi, dword ptr [ebp + 8]"], [1869595285, "8955d4", "mov", "dword ptr [ebp - 0x2c], edx"], [1869595288, "894dd8", "mov", "dword ptr [ebp - 0x28], ecx"], [1869595291, "e8609affff", "call", "0x6f6f5d00"], [1869595296, "b99064966f", "mov", "ecx, 0x6f966490"], [1869595301, "e89699ffff", "call", "0x6f6f5c40"], [1869595306, "8bd8", "mov", "ebx, eax"], [1869595308, "85db", "test", "ebx, ebx"], [1869595310, "7512", "jne", "0x6f6fc2c2"], [1869595312, "5e", "pop", "esi"], [1869595313, "5b", "pop", "ebx"], [1869595314, "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"], [1869595317, "33cd", "xor", "ecx, ebp"], [1869595319, "e8694e0700", "call", "0x6f771125"], [1869595324, "8be5", "mov", "esp, ebp"], [1869595326, "5d", "pop", "ebp"], [1869595327, "c20400", "ret", "4"], [1869595330, "57", "push", "edi"], [1869595331, "b89c64966f", "mov", "eax, 0x6f96649c"], [1869595336, "85f6", "test", "esi, esi"], [1869595338, "bfb45ba56f", "mov", "edi, 0x6fa55bb4"], [1869595343, "0f44f8", "cmove", "edi, eax"], [1869595346, "8bcf", "mov", "ecx, edi"], [1869595348, "e86799ffff", "call", "0x6f6f5c40"], [1869595353, "8bf0", "mov", "esi, eax"], [1869595355, "85f6", "test", "esi, esi"], [1869595357, "751b", "jne", "0x6f6fc2fa"], [1869595359, "50", "push", "eax"], [1869595360, "e8c143a2ff", "call", "0x6f1206a6"], [1869595365, "5f", "pop", "edi"], [1869595366, "5e", "pop", "esi"], [1869595367, "33c0", "xor", "eax, eax"], [1869595369, "5b", "pop", "ebx"], [1869595370, "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"], [1869595373, "33cd", "xor", "ecx, ebp"], [1869595375, "e8314e0700", "call", "0x6f771125"], [1869595380, "8be5", "mov", "esp, ebp"], [1869595382, "5d", "pop", "ebp"], [1869595383, "c20400", "ret", "4"], [1869595386, "68ffffff7f", "push", "0x7fffffff"], [1869595391, "ff75d4", "push", "dword ptr [ebp - 0x2c]"], [1869595394, "c7056cdbbe6f00000000", "mov", "dword ptr [0x6fbedb6c], 0"], [1869595404, "6898dcbe6f", "push", "0x6fbedc98"], [1869595409, "e81e43a2ff", "call", "0x6f120634"], [1869595414, "8b45d4", "mov", "eax, dword ptr [ebp - 0x2c]"], [1869595417, "8d4ddc", "lea", "ecx, [ebp - 0x24]"], [1869595420, "6a01", "push", "1"], [1869595422, "8945ec", "mov", "dword ptr [ebp - 0x14], eax"], [1869595425, "ba20a0706f", "mov", "edx, 0x6f70a020"], [1869595430, "8b45d8", "mov", "eax, dword ptr [ebp - 0x28]"], [1869595433, "6a00", "push", "0"], [1869595435, "c745dc9064966f", "mov", "dword ptr [ebp - 0x24], 0x6f966490"], [1869595442, "895de0", "mov", "dword ptr [ebp - 0x20], ebx"], [1869595445, "897de4", "mov", "dword ptr [ebp - 0x1c], edi"], [1869595448, "8975e8", "mov", "dword ptr [ebp - 0x18], esi"], [1869595451, "8945f0", "mov", "dword ptr [ebp - 0x10], eax"], [1869595454, "c745f400000000", "mov", "dword ptr [ebp - 0xc], 0"], [1869595461, "c745f800000000", "mov", "dword ptr [ebp - 8], 0"], [1869595468, "e87fe90e00", "call", "0x6f7eacd0"], [1869595473, "8bc8", "mov", "ecx, eax"], [1869595475, "33c0", "xor", "eax, eax"], [1869595477, "85c9", "test", "ecx, ecx"], [1869595479, "0f95c0", "setne", "al"], [1869595482, "8945d8", "mov", "dword ptr [ebp - 0x28], eax"], [1869595485, "85c9", "test", "ecx, ecx"], [1869595487, "7405", "je", "0x6f6fc366"], [1869595489, "e8ba750e00", "call", "0x6f7e3920"], [1869595494, "53", "push", "ebx"], [1869595495, "e83a43a2ff", "call", "0x6f1206a6"], [1869595500, "56", "push", "esi"], [1869595501, "e83443a2ff", "call", "0x6f1206a6"], [1869595506, "8b4dfc", "mov", "ecx, dword ptr [ebp - 4]"], [1869595509, "8b45d8", "mov", "eax, dword ptr [ebp - 0x28]"], [1869595512, "33cd", "xor", "ecx, ebp"], [1869595514, "5f", "pop", "edi"], [1869595515, "5e", "pop", "esi"], [1869595516, "5b", "pop", "ebx"], [1869595517, "e8a34d0700", "call", "0x6f771125"], [1869595522, "8be5", "mov", "esp, ebp"], [1869595524, "5d", "pop", "ebp"], [1869595525, "c20400", "ret", "4"]], "e8c": [], "e9c": [], "dw": [], "callee": [1863452212, 1863452326, 1869569088, 1869569280, 1870074149, 1870543136, 1870572752], "unit_stores": [[1869595285, "dword ptr [ebp - 0x2c], edx"], [1869595288, "dword ptr [ebp - 0x28], ecx"], [1869595422, "dword ptr [ebp - 0x14], eax"], [1869595435, "dword ptr [ebp - 0x24], 0x6f966490"], [1869595442, "dword ptr [ebp - 0x20], ebx"], [1869595445, "dword ptr [ebp - 0x1c], edi"], [1869595448, "dword ptr [ebp - 0x18], esi"], [1869595451, "dword ptr [ebp - 0x10], eax"], [1869595454, "dword ptr [ebp - 0xc], 0"], [1869595461, "dword ptr [ebp - 8], 0"], [1869595482, "dword ptr [ebp - 0x28], eax"]], "jcc_hits": []}, "thunks": {"s501": {"thunk": 1863452212, "iat": 1872029312, "slot": 60, "ordinal": 501}, "s280": {"thunk": 1863452326, "iat": 1872029388, "slot": 79, "ordinal": 280}}, "syntax_span": {"start": 1869569280, "rows": 5168, "iend": 1869595124}}

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def hx(v):
    return "0x%x" % v


JCC = ("jmp", "jne", "je", "jg", "jge", "jl", "jle", "ja", "jae", "jb", "jbe",
       "js", "jns", "jo", "jno", "jp", "jnp")
PROLOGUES = (bytes.fromhex("558bec"), bytes.fromhex("8bff55"), bytes.fromhex("6aff68"),
             bytes.fromhex("8bff8b"), bytes.fromhex("568bf1"), bytes.fromhex("538bd9"),
             bytes.fromhex("568bf9"), bytes.fromhex("578bf9"))


def walk(start, cap=40000, jmax_skip_jmp=False):
    seq = []
    va = start
    jmax = 0
    while True:
        b = rb(va, 16)
        if not b:
            return seq, va, "oob", jmax
        if b[0] == 0xCC:
            return seq, va, "hit_cc", jmax
        try:
            ins = next(md.disasm(b, va))
        except StopIteration:
            return seq, va, "bad_decode", jmax
        seq.append((ins.address, ins.bytes.hex(), ins.mnemonic, ins.op_str))
        nxt = va + ins.size
        if ins.mnemonic in JCC and ins.op_str.startswith("0x"):
            if not (jmax_skip_jmp and ins.mnemonic == "jmp"):
                jmax = max(jmax, int(ins.op_str, 16))
        if ins.mnemonic == "ret" or (ins.mnemonic == "jmp" and ins.op_str.startswith("0x")):
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xEB:
                va = nxt
                continue
            nb = rb(nxt, 1)
            cc = 0
            while nb == bytes([0xCC]):
                cc += 1
                nb = rb(nxt + cc, 1)
            if ins.mnemonic == "jmp" and ins.bytes[0] == 0xE9:
                t = int(ins.op_str, 16)
                external = not (start <= t < nxt)
                if cc >= 1:
                    return seq, nxt, "jmp_tail_cc%d" % cc, jmax
                if external and all(int(o, 16) < nxt for a, h, m, o in seq
                                    if m in JCC and o.startswith("0x")):
                    return seq, nxt, "jmp_tail_seamless", jmax
                va = nxt
                continue
            if jmax > ins.address:
                va = nxt
                continue
            if cc >= 1:
                return seq, nxt, "ret_cc%d" % cc, jmax
            nb3 = rb(nxt, 3) or b""
            if nb3[:3] in PROLOGUES:
                return seq, nxt, "ret_seamless_prologue", jmax
            return seq, nxt, "ret_true_pad", jmax
        va = nxt
        if len(seq) > cap:
            return seq, va, "too_long", jmax


def body_facts(start):
    seq, iend, kind, jmax = walk(start, jmax_skip_jmp=True)
    body = rb(start, iend - start)
    pre = 0
    while rb(start - pre - 1, 1) == bytes([0xCC]) and pre < 0x100:
        pre += 1
    return {"start": start, "iend": iend, "size": iend - start, "count": len(seq), "kind": kind,
            "seq": seq, "sha256": hashlib.sha256(body).hexdigest(), "pre_cc": pre}


def cstr(va, cap=80):
    b = rb(va, cap)
    if not b:
        return None
    k = b.find(bytes([0]))
    s = b[:k] if k >= 0 else b[:cap]
    if len(s) < 5:
        return None
    try:
        t = s.decode("ascii")
    except UnicodeDecodeError:
        return None
    if all(32 <= c < 127 for c in s):
        return t
    return None


def slim(f):
    return {"start": f["start"], "iend": f["iend"], "size": f["size"], "count": f["count"],
            "kind": f["kind"], "pre_cc": f["pre_cc"], "sha256": f["sha256"]}


def emit(s):
    OUT.append(s)


def run():
    chk(base == 0x6F000000, "S0 image base")
    emit("[S0] Game.dll sha256 e04d1716...0c3a 对拍＋ImageBase 0x6f000000")

    # ---- S1 own-body 全 SEQ ----
    p1 = PIN["drv"]
    chk(p1["start"] == 0x6F6FC280 and p1["size"] == 264 and p1["count"] == 89
        and p1["kind"] == "ret_cc8" and p1["iend"] == 0x6F6FC388, "S1 drv extent")
    chk(p1["pre_cc"] == 5, "S1 pre_cc wall")
    fd = body_facts(0x6F6FC280)
    chk(slim(fd)["sha256"] == p1["sha256"], "S1 drv sha live")
    live_cal = sorted({int(o, 16) for a, h, m, o in fd["seq"]
                       if m == "call" and o.startswith("0x")})
    chk(live_cal == p1["callee"] == [0x6F120634, 0x6F1206A6, 0x6F6F5C40, 0x6F6F5D00,
                                     0x6F771125, 0x6F7E3920, 0x6F7EACD0], "S1 callee live")
    emit("[PASS] S1.**0x6f6fc280 own-body 全 SEQ＝264B/89 ret_cc8**（pre_cc 5 墙·iend 0x6f6fc388＝"
         "e0300 既档 extent 264B/89 逐位 join·GS cookie [0x6fb6a774] xor ebp）＝**AI 脚本装载驱动体**"
         "（fastcall ecx/edx 寄参＋[ebp+8] 第三参·ret 4）＝直 callee 七件 {0x6f120634/0x6f1206a6/"
         "**0x6f6f5c40 双站**/**0x6f6f5d00**/0x6f771125 三站/**0x6f7e3920**/**0x6f7eacd0**}")

    # ---- S2 串带与选择开关 ----
    feat = {a: (m, o) for a, h, m, o in fd["seq"]}
    chk(feat[0x6F6FC2A0] == ("mov", "ecx, 0x6f966490"), "S2 common.j imm")
    chk(feat[0x6F6FC32B][0] == "mov" and feat[0x6F6FC32B][1].endswith("0x6f966490"),
        "S2 common.j slot")
    chk(feat[0x6F6FC2C3] == ("mov", "eax, 0x6f96649c"), "S2 blizzard.j")
    chk(feat[0x6F6FC2CA] == ("mov", "edi, 0x6fa55bb4"), "S2 common.ai imm")
    chk(feat[0x6F6FC2CF] == ("cmove", "edi, eax"), "S2 cmove select")
    chk(cstr(0x6F966490) == "common.j" and cstr(0x6F96649C) == "blizzard.j"
        and cstr(0x6FA55BB4) == "common.ai", "S2 strings live")
    emit("[PASS] S2.**串带与选择开关**＝'common.j'@0x6f966490 双站 {0x6f6fc2a0/0x6f6fc32b}（e0212 "
         "既档 0x6f6fc2a0/c32b join）＋'blizzard.j'@0x6f96649c 站 0x6f6fc2c3（e0212 join）＋**"
         "'common.ai'@0x6fa55bb4 站 0x6f6fc2ca＋cmove edi,eax 站 0x6f6fc2cf＝AI 单元选择开关**（"
         "第三参 esi==0→'blizzard.j'｜esi!=0→'common.ai'＝e0211『AI 单元={common.j, common.ai, "
         "AI 脚本名}』既档逐位 join·blizzard.j/common.ai 二选一由参数翻转）")

    # ---- S3 装载语境站 ----
    chk(feat[0x6F6FC29B] == ("call", "0x6f6f5d00"), "S3 syntax call")
    chk(feat[0x6F6FC2A5] == ("call", "0x6f6f5c40") and feat[0x6F6FC2D4] == ("call", "0x6f6f5c40"),
        "S3 read-len two stations")
    chk(feat[0x6F6FC34C] == ("call", "0x6f7eacd0") and feat[0x6F6FC361] == ("call", "0x6f7e3920"),
        "S3 compile+init stations")
    chk(feat[0x6F6FC311] == ("call", "0x6f120634"), "S3 storm501 copy")
    chk(feat[0x6F6FC302] == ("mov", "dword ptr [0x6fbedb6c], 0"), "S3 flag clear")
    chk(feat[0x6F6FC30C] == ("push", "0x6fbedc98"), "S3 DAT_6fbedc98 push")
    emit("[PASS] S3.**装载语境站五组**＝**语法检查器调起站 0x6f6fc29b call 0x6f6f5d00**（体首站·"
         "e0330:20『1,291 名占位块仅由编译器驱动 0x6f6fc280 调起』既档 join·站级落实）＋FUN_6f6f5c40 "
         "两站 {0x6f6fc2a5/0x6f6fc2d4}（e0300 既档 join＝common.j 读长＋选择名读长·Scripts\\\\ 前缀回落"
         "同族）＋**编译驱动站 0x6f6fc34c call 0x6f7eacd0＋初始化站 0x6f6fc361 call 0x6f7e3920**（e0211 "
         "『AI 侧→同 FUN_6f7eacd0(0,1)→FUN_6f7e3920』既档 join·setne al 成败布尔）＋**Storm!501 拷名"
         "站 0x6f6fc311 入 DAT_6fbedc98**＋[0x6fbedb6c]=0 清旗站 0x6f6fc302（e0211『Ordinal_501 拷 AI "
         "脚本名入 DAT_6fbedc98』既档 join）")

    # ---- S4 thunk/释放域＋装载单元 ----
    th = PIN["thunks"]
    for k, thv, iat, slot, ordn in (("s501", 0x6F120634, 0x6F94E680, 60, 501),
                                    ("s280", 0x6F1206A6, 0x6F94E6CC, 79, 280)):
        p = th[k]
        chk(p["thunk"] == thv and p["iat"] == iat and p["slot"] == slot and p["ordinal"] == ordn,
            "S4 %s pin" % k)
        b6 = rb(thv, 6)
        chk(b6[:2] == b"\xff\x25" and struct.unpack_from("<I", b6, 2)[0] == iat,
            "S4 %s iat live" % k)
    chk(feat[0x6F6FC367] == ("call", "0x6f1206a6") and feat[0x6F6FC36D] == ("call", "0x6f1206a6"),
        "S4 release two stations")
    chk(feat[0x6F6FC2E0] == ("call", "0x6f1206a6"), "S4 failure pad station")
    gs_sites = [a for a, h, m, o in fd["seq"] if m == "call" and o == "0x6f771125"]
    chk(gs_sites == [0x6F6FC2B7, 0x6F6FC2EF, 0x6F6FC37D], "S4 gs three sites")
    chk(feat[0x6F6FC321] == ("mov", "edx, 0x6f70a020"), "S4 unit edx")
    chk(feat[0x6F6FC31C] == ("push", "1") and feat[0x6F6FC329] == ("push", "0"), "S4 unit pushes")
    chk(len(p1["unit_stores"]) == 11, "S4 unit field stores")
    emit("[PASS] S4.**thunk/释放域与装载单元**＝**0x6f120634＝Storm!501**（jmp [0x6f94e680]·IAT "
         "slot60 ord501 机读定谳·拷名）＋**0x6f1206a6＝Storm!280**（jmp [0x6f94e6cc]·slot79 ord280 "
         "机读·读名释放双站 {0x6f6fc367/0x6f6fc36d}＋失败垫站 0x6f6fc2e0）＋GS check 0x6f771125 三站 "
         "{0x6f6fc2b7/0x6f6fc2ef/0x6f6fc37d}＝**装载单元栈构造 [ebp-0x24..-8]**（mov [ebp-0x] 形写站 "
         "11 站机读＝序言两寄参落栈 {0x6f6fc295/0x6f6fc298}＋装载单元八字段 {0x6f6fc31e..0x6f6fc345＝"
         "'common.j'/读长/选择名/读长/edx 参/ecx 参/0/0}＋成败布尔回写 0x6f6fc35a；edx=0x6f70a020 "
         "语法带参数站 0x6f6fc321＋push 1/push 0 双旗）＝e0211 装载链既档语境 join")

    # ---- S5 入口四通道全零＋语法检查器带界 ----
    chk(p1["e8c"] == [] and p1["e9c"] == [] and p1["dw"] == [] and p1["jcc_hits"] == [],
        "S5 four-channel zero")
    ss = PIN["syntax_span"]
    chk(ss["start"] == 0x6F6F5D00 and ss["iend"] == 0x6F6FC1F4, "S5 span pin")
    fx = walk(0x6F6F5D00)
    chk(fx[1] == 0x6F6FC1F4, "S5 span live")
    chk(rb(0x6F6FC27B, 5) == b"\xcc" * 5, "S5 pre wall live")
    emit("[PASS] S5.**入口四通道全零定谳＝静态零进入通道**（E8 零/E9 零/**jcc 滑窗零**（rel8 70-7F/"
         "EB＋rel32 0F80-8F 全 .text 逐字节扫描）/.text dw 零/全文件 dw 零）＝函数指针/vt/表槽位候选"
         "（编译驱动四 caller 之一 e0211 既档语境·运行期可达性承原样沿留他机）＝**语法检查器单体带界 "
         "join**（0x6f6f5d00 线性 walk %d 行→iend 0x6f6fc1f4＝e0330 占位块 span [0x6f6f5d00.."
         "0x6f6fc1e4] 邻接核·尾墙至 0x6f6fc280 pre_cc 5）" % ss["rows"])

    # ---- 语义定谳 ----
    emit("[定谳] **0x6f6fc280＝AI 脚本装载驱动体逐支读法**＝①体首 call 0x6f6f5d00 语法检查器调起"
         "（离线语法/类型检查域·e0330:20）②common.j 读长门（FUN_6f6f5c40·零→GS check 直返 0）③"
         "选择名读长门（第三参==0→'blizzard.j'｜!=0→'common.ai'·零→Storm!280 空垫＋返 0）④Storm!501 "
         "拷 AI 脚本名入 DAT_6fbedc98＋[0x6fbedb6c]=0 清旗 ⑤7 槽装载单元栈构造（common.j+读长/选择名+"
         "读长/ecx 参/edx 参/edx=0x6f70a020/双零槽＋push 1/push 0）⑥call 0x6f7eacd0 编译驱动（返回非零"
         "→setne 布尔）⑦非零→call 0x6f7e3920 初始化 ⑧双读名 Storm!280 释放 ⑨GS check＋成败布尔返"
         "（eax=[ebp-0x28]）＝e0211/e0212/e0300/e0330 四档既档称谓逐位 join·SEQ 空洞就此闭合")

    # ---- 沿留 ----
    emit("[沿留] ①0x6f70a020 体带界（装载单元 edx 参数·语法检查器带·域窗按需）②0x6f6fc280 静态零"
         "通道的运行期可达性通道（函数指针/表槽·他机承原样）③0x6f0280e0 948B 体逐支读法（boot 域窗"
         "按需）④0x6f7dbf10 E9 垫上层 2 站缝接源宿主谱（域窗按需）")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            emit("[FAIL] " + f)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


if __name__ == "__main__":
    if "--write" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        sys.stdout.write(out)
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else None
        with open(path, "w", encoding="utf-8", newline=chr(10)) as f:
            f.write(out)
        print("--write summary:", path, len(out.encode("utf-8")), "bytes", "sha256", h_new[:16],
              "prev", (h_old or "none")[:16], "SAME" if h_new == h_old else ("DIFF" if h_old else "NEW"))
    elif "--check" in sys.argv:
        buf = io.StringIO()
        _real = sys.stdout
        sys.stdout = buf
        try:
            run()
        finally:
            sys.stdout = _real
        out = buf.getvalue()
        path = os.path.join(REPO, SUMMARY_REL)
        h_new = hashlib.sha256(out.encode("utf-8")).hexdigest()
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest()
        print("--check", "CHECK SAME" if h_new == h_old else "CHECK DIFF", "sha256", h_new[:16])
        sys.exit(0 if h_new == h_old else 1)
    else:
        run()
