# probe_battle_carry8_ev.py -- BATTLE-CARRY8-EV（battle 台账 R541）零桥 capstone PE 直读取证探针：
#   R534 沿留移交②「FUN_6f8a4580 体级」＋③「FUN_6f675d20 体级」闭合＝两体 own-body 全转录
#   ＋借出链 callee 18 件 extent 表＋'uref' tag getter 族普查（62 member·0x6f6673d0 'tskA' 既档 join）
#   ＋caller/dword 全谱普查＋宿主五件 extent（FUN_6f8aa730 第一 ret 假界真界勘正）
#   ＋FUN_6f89ec60 三 ret 既档教训复钉＋邻接微体 0x6f675d50 新登记。
#   全部钉值来自本机 capstone 对 Game.dll 真字节的机械读数（期望值即断言）。
#   通道：零桥 capstone＋PE 直读；零 REA job；零 War3.exe 启动/attach；零运行期探针；零视觉判读。
# 用法：python -I probe_battle_carry8_ev.py [--write] [--check]
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME_DLL = "testdata/WarcraftIIIFrozenThrone/Game.dll"
EXPECT_SHA256 = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY_PATH = "evidence/summaries/battle-carry8-ev.txt"

CHECKS = []
FAILS = []


def ck(name, cond, detail=""):
    CHECKS.append((name, cond, detail))
    if not cond:
        FAILS.append((name, detail))


DATA = open(GAME_DLL, "rb").read()
sha = hashlib.sha256(DATA).hexdigest()
ck("P0.game_dll_sha256", sha == EXPECT_SHA256, sha)

_e = struct.unpack_from("<I", DATA, 0x3C)[0]
_nsec = struct.unpack_from("<H", DATA, _e + 6)[0]
_optsz = struct.unpack_from("<H", DATA, _e + 20)[0]
_base = struct.unpack_from("<I", DATA, _e + 24 + 28)[0]
_tbl = _e + 24 + _optsz
SECS = []
for i in range(_nsec):
    s = DATA[_tbl + 40 * i : _tbl + 40 * (i + 1)]
    _name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    _vsize, _va, _rsize, _raw = struct.unpack_from("<IIII", s, 8)
    SECS.append((_name, _base + _va, _vsize, _raw, _rsize))


def va2off(va):
    for _n, sva, vsize, raw, rsize in SECS:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def raw(va, n):
    off = va2off(va)
    return None if off is None else DATA[off : off + n]


TEXT = [s for s in SECS if s[0] == ".text"][0]
MD = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def walk(start, maxbytes=16384):
    """标准界走查：ret 后随 cc 或次体 558bec 序言即止。"""
    off = va2off(start)
    code = DATA[off : off + maxbytes]
    out = []
    for x in MD.disasm(code, start):
        out.append((x.address, x.size, x.mnemonic, x.op_str))
        if x.mnemonic == "ret":
            k = x.address - start + x.size
            nxt = code[k : k + 3]
            if nxt[:1] == b"\xcc" or nxt[:3] == b"\x55\x8b\xec" or k >= len(code):
                break
    return out


def walk_cc(start, maxbytes=32768):
    """cc-only 界走查：仅 ret 后随 cc×2 即止（无缝续体/第一 ret 假界形态用）。"""
    off = va2off(start)
    code = DATA[off : off + maxbytes]
    out = []
    for x in MD.disasm(code, start):
        out.append((x.address, x.size, x.mnemonic, x.op_str))
        if x.mnemonic == "ret":
            k = x.address - start + x.size
            if code[k : k + 2] == b"\xcc\xcc":
                break
    return out


def pin(ins, addr, mnem, op):
    hit = [t for t in ins if t[0] == addr]
    ok = len(hit) == 1 and hit[0][2] == mnem and hit[0][3] == op
    ck("pin 0x%08x %s %s" % (addr, mnem, op), ok,
       "got=%s" % (("%s %s" % (hit[0][2], hit[0][3]) if hit else "ABSENT")))


def pin_bytes(addr, expect):
    got = raw(addr, len(expect))
    ck("bytes 0x%08x=%s" % (addr, expect.hex()), got == expect,
       "got=%s" % (got.hex() if got else None))


def census(target):
    img = DATA[TEXT[3] : TEXT[3] + TEXT[4]]
    h8, h9 = [], []
    for i in range(len(img) - 5):
        op = img[i]
        if op in (0xE8, 0xE9):
            rel = struct.unpack_from("<i", img, i + 1)[0]
            src = TEXT[1] + i
            if src + 5 + rel == target:
                (h8 if op == 0xE8 else h9).append(src)
    return h8, h9


def dword_refs(target):
    tb = struct.pack("<I", target)
    out = []
    for _n, sva, vsize, rawoff, rsize in SECS:
        img = DATA[rawoff : rawoff + rsize]
        pos = 0
        while True:
            j = img.find(tb, pos)
            if j < 0:
                break
            out.append((sva + j, _n))
            pos = j + 1
    return out


def start_verified(station):
    """站址起点核验：从站址前 k 字节各起一次线性解码，站址须作为某次解码的指令起点出现。"""
    for k in range(1, 17):
        base = station - k
        off = va2off(base)
        if off is None:
            continue
        code = DATA[off : off + 64]
        addrs = set()
        for x in MD.disasm(code, base):
            addrs.add(x.address)
            if x.address > station:
                break
        if station in addrs:
            return True
    return False


def host_of(station):
    """回扫宿主归属：站前回扫 cc×2+558bec 候选，取能线性解码到达站址的最深候选。"""
    off = va2off(station)
    cands = []
    for k in range(1, 4097):
        p = off - k
        if p < 2:
            break
        if DATA[p : p + 3] == b"\x55\x8b\xec" and DATA[p - 1] == 0xCC and DATA[p - 2] == 0xCC:
            cands.append(station - k)
    best = None
    for c in cands:
        co = va2off(c)
        code = DATA[co : co + (station - c) + 64]
        reached = False
        for x in MD.disasm(code, c):
            if x.address == station:
                reached = True
                break
            if x.address > station:
                break
        if reached and (best is None or c > best):
            best = c
    return best


# ---------- S1 R533 既钉读站复钉（FUN_6f8a1cb0 extent 零重证） ----------
I1 = walk(0x6F8A1CB0)
end1 = I1[-1][0] + I1[-1][1]
ck("S1.extent", end1 == 0x6F8A1D75 and len(I1) == 72 and end1 - 0x6F8A1CB0 == 197,
   "got [0x6f8a1cb0,0x%08x) %d条" % (end1, len(I1)))
pin(I1, 0x6F8A1D23, "test", "dword ptr [ebx + 0x2d0], 0x100")
pin(I1, 0x6F8A1D4B, "call", "0x6f8a4580")
pin(I1, 0x6F8A1D69, "call", "0x6f675d20")
pin(I1, 0x6F8A1D72, "ret", "4")

# ---------- S2 FUN_6f8a4580 own-body 全转录（534B/176 条） ----------
I2 = walk(0x6F8A4580)
end2 = I2[-1][0] + I2[-1][1]
ck("S2.extent", end2 == 0x6F8A4796 and len(I2) == 176 and end2 - 0x6F8A4580 == 534,
   "got [0x6f8a4580,0x%08x) %d条" % (end2, len(I2)))
ck("S2.body_sha256",
   hashlib.sha256(raw(0x6F8A4580, 534)).hexdigest()
   == "0be081c025effce9178d5cf0b26446e741af4a5dc7f2bd8548798f06dacecfc3")
ck("S2.tail_cc10", raw(0x6F8A4796, 10) == b"\xcc" * 10, (raw(0x6F8A4796, 10) or b"").hex())
pin_bytes(0x6F8A47A0, bytes.fromhex("558bec6aff68"))
# 帧头：SEH（handler 0x6f941e10 站级）＋cookie 0x6fb6a774（e0168 既档全局）＋arg 布局
pin(I2, 0x6F8A4583, "push", "-1")
pin(I2, 0x6F8A4585, "push", "0x6f941e10")
pin(I2, 0x6F8A4594, "mov", "eax, dword ptr [0x6fb6a774]")
pin(I2, 0x6F8A459B, "mov", "dword ptr [ebp - 0x10], eax")
pin(I2, 0x6F8A45AB, "mov", "ebx, ecx")
pin(I2, 0x6F8A45AD, "mov", "esi, dword ptr [ebp + 8]")
pin(I2, 0x6F8A45B2, "mov", "dword ptr [ebp - 0x40], esi")
# 相位 1＝FUN_6f6698f0 记录→{+0x34}&{+0x30} 门→FUN_6f044150 句柄对解析→FUN_6f8aa520 第二注册（e0278 §Q6 同形）
pin(I2, 0x6F8A45B5, "call", "0x6f6698f0")
pin(I2, 0x6F8A45BA, "mov", "edx, dword ptr [eax + 0x34]")
pin(I2, 0x6F8A45BD, "and", "edx, dword ptr [eax + 0x30]")
pin(I2, 0x6F8A45C0, "mov", "dword ptr [ebp - 0x4c], eax")
pin(I2, 0x6F8A45C6, "cmp", "edx, -1")
pin(I2, 0x6F8A45CB, "call", "0x6f044150")
pin(I2, 0x6F8A45D4, "push", "esi")
pin(I2, 0x6F8A45D5, "mov", "ecx, eax")
pin(I2, 0x6F8A45D7, "call", "0x6f8aa520")
# 相位 2＝'uref' AGILE 借出核（e0211 既档形：tag getter→0x6f0219f0 注册节点→[+0x70]→0x6f038b20 +agl 栈上下文
# →0x6f1012b0 借出→[+0x54]=实例→vt+0x1c tag getter 虚调→0x6f02fbf0 类型门→inc [实例+4]）
pin(I2, 0x6F8A45E1, "mov", "dword ptr [ebp - 4], 1")
pin(I2, 0x6F8A45E8, "call", "0x6f6675d0")
pin(I2, 0x6F8A45ED, "mov", "ecx, eax")
pin(I2, 0x6F8A45EF, "call", "0x6f0219f0")
pin(I2, 0x6F8A45F4, "push", "dword ptr [eax + 0x70]")
pin(I2, 0x6F8A45F7, "call", "0x6f6675d0")
pin(I2, 0x6F8A45FC, "mov", "edx, eax")
pin(I2, 0x6F8A45FE, "lea", "ecx, [ebp - 0x3c]")
pin(I2, 0x6F8A4601, "call", "0x6f038b20")
pin(I2, 0x6F8A4606, "push", "1")
pin(I2, 0x6F8A460B, "mov", "dword ptr [ebp - 0x18], 0xffffffff")
pin(I2, 0x6F8A4615, "call", "0x6f1012b0")
pin(I2, 0x6F8A461A, "mov", "eax, dword ptr [eax + 0x54]")
pin(I2, 0x6F8A461D, "mov", "dword ptr [ebp - 0x44], eax")
pin(I2, 0x6F8A4624, "call", "0x6f6675d0")
pin(I2, 0x6F8A462E, "mov", "edx, dword ptr [ecx]")
pin(I2, 0x6F8A4630, "call", "dword ptr [edx + 0x1c]")
pin(I2, 0x6F8A4637, "call", "0x6f02fbf0")
pin(I2, 0x6F8A4648, "inc", "dword ptr [eax + 4]")
pin(I2, 0x6F8A4654, "call", "dword ptr [eax + 0x78]")  # e0211:1298 boolexpr receiver 既档站
# 相位 3＝'lga+' 记录对 {+0x14,+0x18} 读→[实例+0x24]/[+0x28] 写＋[ai+0xac] CAgentPtr 对写（或 -1/-1 清）
pin(I2, 0x6F8A4657, "mov", "eax, dword ptr [ebx + 0xac]")
pin(I2, 0x6F8A466D, "call", "0x6f044150")
pin(I2, 0x6F8A467C, "call", "0x6f037350")
pin(I2, 0x6F8A4687, "cmp", "dword ptr [eax + 0xc], 0x2b61676c")
pin(I2, 0x6F8A469F, "mov", "dword ptr [esi + 0x24], eax")
pin(I2, 0x6F8A46A5, "mov", "dword ptr [esi + 0x28], eax")
pin(I2, 0x6F8A46AA, "mov", "dword ptr [esi + 0x28], 0xffffffff")
pin(I2, 0x6F8A46BE, "call", "0x6f037350")
pin(I2, 0x6F8A46C9, "cmp", "dword ptr [eax + 0xc], 0x2b61676c")
pin(I2, 0x6F8A46E1, "mov", "dword ptr [edi], eax")
pin(I2, 0x6F8A46EB, "mov", "dword ptr [edi + 4], 0xffffffff")
# 相位 4＝施加链：0x6f8a2c10→0x6f8a5550(unit,1)→0x6f8a9960(unit,1,0,1,1)→0x6f8a4b00 门→[ai+0x6c] bit8
# GroupTimedLife 开关（R534 语义既档同值 join）→0x6f045ec0([ai+0x7c],unit+0x164,ai)→0x6f046430×2
# →实例 release（dec[+4]→零→vt slot0 析构）→cookie 尾（e0099 既档）
pin(I2, 0x6F8A46FC, "call", "0x6f8a2c10")
pin(I2, 0x6F8A4709, "call", "0x6f8a5550")
pin(I2, 0x6F8A4719, "call", "0x6f8a9960")
pin(I2, 0x6F8A4720, "call", "0x6f8a4b00")
pin(I2, 0x6F8A4727, "mov", "eax, dword ptr [ebx + 0x6c]")
pin(I2, 0x6F8A472C, "or", "eax, 0x100")
pin(I2, 0x6F8A4733, "and", "eax, 0xfffffeff")
pin(I2, 0x6F8A4738, "mov", "dword ptr [ebx + 0x6c], eax")
pin(I2, 0x6F8A473B, "lea", "eax, [edi + 0x164]")
pin(I2, 0x6F8A4746, "call", "0x6f045ec0")
pin(I2, 0x6F8A4754, "call", "0x6f046430")
pin(I2, 0x6F8A4761, "call", "0x6f046430")
pin(I2, 0x6F8A4766, "dec", "dword ptr [esi + 4]")
pin(I2, 0x6F8A4776, "call", "dword ptr [eax]")
pin(I2, 0x6F8A478B, "call", "0x6f771125")
pin(I2, 0x6F8A4793, "ret", "4")
# 'lga+' imm32 场字节钉（R540 既档 magic join·站址落 imm 场＝非指令起点·e0215-round2 两行表容器归属对合）
pin_bytes(0x6F8A468A, bytes.fromhex("6c67612b"))
pin_bytes(0x6F8A46CC, bytes.fromhex("6c67612b"))
# cookie 校验体首字节（e0099 既档 __security_check_cookie 形）
pin_bytes(0x6F771125, bytes.fromhex("3b0d74a7b66f7502f3c3"))

# ---------- S3 FUN_6f675d20 own-body 全转录（35B/13 条）＋邻接微体 0x6f675d50 ----------
I3 = walk(0x6F675D20)
end3 = I3[-1][0] + I3[-1][1]
ck("S3.extent", end3 == 0x6F675D43 and len(I3) == 13 and end3 - 0x6F675D20 == 35,
   "got [0x6f675d20,0x%08x) %d条" % (end3, len(I3)))
ck("S3.body_sha256",
   hashlib.sha256(raw(0x6F675D20, 35)).hexdigest()
   == "e5007b1ed028b0a0ab8351f2e9aa797bd76d65bbd7f0304e7cfd53c277c74d18")
for _a, _m, _o in (
    (0x6F675D20, "push", "esi"),
    (0x6F675D21, "mov", "esi, ecx"),
    (0x6F675D23, "push", "0"),
    (0x6F675D25, "mov", "eax, dword ptr [esi]"),
    (0x6F675D27, "call", "dword ptr [eax + 0xec]"),
    (0x6F675D2D, "mov", "edx, eax"),
    (0x6F675D2F, "mov", "ecx, 0xd0006"),
    (0x6F675D34, "call", "0x6f673200"),
    (0x6F675D39, "push", "eax"),
    (0x6F675D3A, "mov", "ecx, esi"),
    (0x6F675D3C, "call", "0x6f675d60"),
    (0x6F675D41, "pop", "esi"),
    (0x6F675D42, "ret", ""),
):
    pin(I3, _a, _m, _o)
# 邻接带＝cc×13＋微体 0x6f675d50 12B（cc 环绕）＋cc×4＋FUN_6f675d60 头
ck("S3.pad_cc13", raw(0x6F675D43, 13) == b"\xcc" * 13, (raw(0x6F675D43, 13) or b"").hex())
MICRO = raw(0x6F675D50, 12)
ck("S3.micro_bytes", MICRO == bytes.fromhex("52e87a8ed9ffb801000000c3"),
   (MICRO or b"").hex())
ck("S3.micro_sha256",
   hashlib.sha256(MICRO).hexdigest()
   == "0a89fa4ad9e958a253c9e7c97f2f191486bdc563eebc826a2144ab3ea56cafda")
I3B = walk(0x6F675D50, 64)
end3b = I3B[-1][0] + I3B[-1][1]
ck("S3.micro_extent", end3b == 0x6F675D5C and len(I3B) == 4,
   "got %d条" % len(I3B))
pin(I3B, 0x6F675D50, "push", "edx")
pin(I3B, 0x6F675D51, "call", "0x6f40ebd0")
pin(I3B, 0x6F675D56, "mov", "eax, 1")
pin(I3B, 0x6F675D5B, "ret", "")
ck("S3.pad_cc4", raw(0x6F675D5C, 4) == b"\xcc" * 4, (raw(0x6F675D5C, 4) or b"").hex())
pin_bytes(0x6F675D60, bytes.fromhex("558bec6aff68"))

# ---------- S4 借出链 callee extent 表（18 件·机器走查断言） ----------
CALLEES = [
    (0x6F6698F0, 564, 204),  # e0278 R533 链既档点名
    (0x6F044150, 27, 11),    # e0330/e0256 句柄对解析体既档
    (0x6F8AA520, 515, 176),  # e0278 §Q6 第二注册既档
    (0x6F6675D0, 6, 2),      # tag getter 'uref'（族 member·e0340 名级既档）
    (0x6F0219F0, 97, 43),    # e0211 AGILE_TYPE_DATA 注册节点既档（ECX 传 tag）
    (0x6F038B20, 103, 29),   # e0211 +agl 栈上下文构造既档
    (0x6F1012B0, 59, 30),    # e0211/e0169 借出通路既档
    (0x6F02FBF0, 33, 11),    # e0239 类型校验门既档
    (0x6F037350, 110, 47),   # R540 通知链既档点名
    (0x6F8A2C10, 262, 80),   # 零在档新登记（e0215-round2/e0256 名级容器行）
    (0x6F8A5550, 641, 210),  # e0250g 名级既档
    (0x6F8A9960, 66, 31),    # e0261 编队变化支既档点名
    (0x6F8A4B00, 570, 206),  # 零在档新登记（SEH handler 0x6f941ec8）
    (0x6F045EC0, 54, 23),    # e0256-prodline 名级既档
    (0x6F046430, 38, 14),    # e0313 setter 既档
    (0x6F673200, 281, 96),   # e0250 池化事件构造既档
    (0x6F675D60, 293, 87),   # e0264/e0310 下单链既档（extent 新）
]
for _t, _sz, _n in CALLEES:
    _I = walk(_t)
    _e2 = _I[-1][0] + _I[-1][1]
    ck("S4.0x%08x_%dB_%d条" % (_t, _sz, _n), _e2 - _t == _sz and len(_I) == _n,
       "got %dB/%d条" % (_e2 - _t, len(_I)))
pin_bytes(0x6F6675D0, bytes.fromhex("b866657275c3"))
_Ig = walk(0x6F8A4B00)
_h410 = [t for t in _Ig if t[2] == "push" and t[3] == "0x6f941ec8"]
ck("S4.6f8a4b00_seh_handler_0x6f941ec8", len(_h410) == 1 and _h410[0][0] == 0x6F8A4B05,
   str([hex(t[0]) for t in _h410]))

# ---------- S5 tag getter 族普查（b8 imm32 c3 6B 形·[0x6f667330,0x6f667706) 62 member） ----------
def tag_family_scan(lo, hi):
    off = va2off(lo)
    img = DATA[off : off + (hi - lo)]
    i = 0
    out = []
    while i < len(img) - 6:
        if img[i] == 0xB8 and img[i + 5] == 0xC3:
            out.append((lo + i, struct.unpack_from("<I", img, i + 1)[0]))
            i += 6
        else:
            i += 1
    return out


FAM = tag_family_scan(0x6F666800, 0x6F667800)
ck("S5.first_0x6f667330", FAM[0][0] == 0x6F667330, hex(FAM[0][0]))
ck("S5.last_0x6f667700", FAM[-1][0] == 0x6F667700, hex(FAM[-1][0]))
ck("S5.count_62", len(FAM) == 62, len(FAM))
_strides = {FAM[k + 1][0] - FAM[k][0] for k in range(len(FAM) - 1)}
ck("S5.stride_0x10", _strides == {0x10}, str(_strides))
_famd = dict(FAM)
ck("S5.uref_member", _famd.get(0x6F6675D0) == 0x75726566,
   hex(_famd.get(0x6F6675D0, 0)))
ck("S5.tskA_member_e0258_join", _famd.get(0x6F6673D0) == 0x74736B41,
   hex(_famd.get(0x6F6673D0, 0)))
ck("S5.task_member", _famd.get(0x6F6673C0) == 0x7461736B,
   hex(_famd.get(0x6F6673C0, 0)))
ck("S5.w3u_member", _famd.get(0x6F667470) == 0x2B773375,
   hex(_famd.get(0x6F667470, 0)))

# ---------- S6 caller/dword 引用普查 ----------
h8_a, h9_a = census(0x6F8A4580)
ck("S6.6f8a4580_e8_8", len(h8_a) == 8, len(h8_a))
ck("S6.6f8a4580_e8_all_band", all(0x6F890000 <= a < 0x6F8B0000 for a in h8_a), "off-band")
ck("S6.6f8a4580_e8_stations",
   sorted(h8_a) == sorted([0x6F898389, 0x6F899CE6, 0x6F89C401, 0x6F89EDB7,
                           0x6F8A1D4B, 0x6F8AA863, 0x6F8AA950, 0x6F8AAA30]),
   str([hex(x) for x in sorted(h8_a)]))
ck("S6.6f8a4580_e9_0", len(h9_a) == 0, len(h9_a))
ck("S6.6f8a4580_dword_0", len(dword_refs(0x6F8A4580)) == 0, "nonzero")
HOSTS = {
    0x6F898389: 0x6F8981D0,
    0x6F899CE6: 0x6F899C20,
    0x6F89C401: 0x6F89C310,
    0x6F89EDB7: 0x6F89EC60,
    0x6F8A1D4B: 0x6F8A1CB0,
    0x6F8AA863: 0x6F8AA730,
    0x6F8AA950: 0x6F8AA730,
    0x6F8AAA30: 0x6F8AA730,
}
for _st, _h in HOSTS.items():
    got = host_of(_st)
    ck("S6.host_0x%08x=0x%08x" % (_st, _h), got == _h,
       "got=%s" % (hex(got) if got else None))

h8_b, h9_b = census(0x6F675D20)
ck("S6.6f675d20_e8_71", len(h8_b) == 71, len(h8_b))
band_b = [a for a in h8_b if 0x6F890000 <= a < 0x6F8B0000]
ck("S6.6f675d20_e8_band_24", len(band_b) == 24, len(band_b))
ck("S6.6f675d20_e9_4", sorted(h9_b) == sorted([0x6F50F8FD, 0x6F515945, 0x6F5E7F38, 0x6F5F34E4]),
   str([hex(x) for x in sorted(h9_b)]))
ck("S6.6f675d20_dword_0", len(dword_refs(0x6F675D20)) == 0, "nonzero")
ck("S6.6f675d20_e8_has_0x6f8a1d69", 0x6F8A1D69 in h8_b, "missing")
for _st in h8_b + h9_b:
    ck("S6.start_ok_0x%08x" % _st, start_verified(_st), "not instruction start")

# ---------- S7 宿主五件 extent＋FUN_6f8aa730 真界勘正＋FUN_6f89ec60 rets 复钉 ----------
H1 = walk(0x6F8981D0)
_e1h = H1[-1][0] + H1[-1][1]
ck("S7.host_6f8981d0_629B_205条", _e1h - 0x6F8981D0 == 629 and len(H1) == 205,
   "got %dB/%d条" % (_e1h - 0x6F8981D0, len(H1)))
H2 = walk(0x6F899C20)
_e2h = H2[-1][0] + H2[-1][1]
ck("S7.host_6f899c20_380B_133条", _e2h - 0x6F899C20 == 380 and len(H2) == 133,
   "got %dB/%d条" % (_e2h - 0x6F899C20, len(H2)))
H3 = walk(0x6F89C310)
_e3h = H3[-1][0] + H3[-1][1]
ck("S7.host_6f89c310_744B_260条", _e3h - 0x6F89C310 == 744 and len(H3) == 260,
   "got %dB/%d条" % (_e3h - 0x6F89C310, len(H3)))
H4 = walk(0x6F89EC60)
_e4h = H4[-1][0] + H4[-1][1]
ck("S7.host_6f89ec60_374B_130条", _e4h - 0x6F89EC60 == 374 and len(H4) == 130,
   "got %dB/%d条" % (_e4h - 0x6F89EC60, len(H4)))
_rets4 = [t[0] for t in H4 if t[2] == "ret"]
ck("S7.host_6f89ec60_rets3",
   _rets4 == [0x6F89EDA6, 0x6F89EDC2, 0x6F89EDD3],
   str([hex(x) for x in _rets4]))  # R529/531 教训既档复钉（实三 ret 非双）
H5 = walk_cc(0x6F8AA730)
_e5h = H5[-1][0] + H5[-1][1]
ck("S7.host_6f8aa730_true_1089B_384条", _e5h - 0x6F8AA730 == 1089 and len(H5) == 384,
   "got %dB/%d条" % (_e5h - 0x6F8AA730, len(H5)))
_rets5 = [t[0] for t in H5 if t[2] == "ret"]
ck("S7.host_6f8aa730_rets3",
   _rets5 == [0x6F8AA97D, 0x6F8AAA9D, 0x6F8AAB6E],
   str([hex(x) for x in _rets5]))  # 第一 ret 0x6f8aa97d＝标准 walk 假界源（尾随次体 558bec 非垫）
H5STD = walk(0x6F8AA730)
_e5s = H5STD[-1][0] + H5STD[-1][1]
ck("S7.host_6f8aa730_std_walk_false_end", _e5s == 0x6F8AA980,
   "got 0x%08x" % _e5s)  # 标准走查在第一 ret 截断＝假界 592B/203 条·机器勘正依据
for _st in (0x6F8AA863, 0x6F8AA950, 0x6F8AAA30):
    ck("S7.host_6f8aa730_contains_0x%08x" % _st, 0x6F8AA730 <= _st < _e5h, "outside true extent")

# ---------- 摘要 ----------
total = len(CHECKS)
npass = sum(1 for _, c, _ in CHECKS if c)


def fmt(body, addr):
    hit = [t for t in body if t[0] == addr]
    return "  0x%08x: %s %s" % (addr, hit[0][2], hit[0][3]) if hit else "  0x%08x: ABSENT" % addr


L = []
L.append("# BATTLE-CARRY8-EV 摘要（battle 台账 R541·零桥 capstone PE 直读·机械生成）")
L.append("# 定谳面：R534 沿留移交②「FUN_6f8a4580 体级」＋③「FUN_6f675d20 体级」闭合")
L.append("# 源数据：Game.dll sha256=%s" % sha)
L.append("")
L.append("== S1 R533 既钉读站复钉（FUN_6f8a1cb0 extent 197B/72 条零重证） ==")
for a in (0x6F8A1D23, 0x6F8A1D4B, 0x6F8A1D69, 0x6F8A1D72):
    L.append(fmt(I1, a))
L.append("")
L.append("== S2 FUN_6f8a4580 own-body 全转录 [0x6f8a4580,0x6f8a4796) 534B/176 条（AI 对象借用施加核） ==")
L.append("  形＝SEH 帧（handler 0x6f941e10 站级·cookie 0x6fb6a774 e0168 既档）→ebx=ecx=ai·esi=[ebp+8]=unit→")
L.append("  相位 1 注册＝FUN_6f6698f0(unit) 记录→[eax+0x34]&[eax+0x30]≠-1 门→FUN_6f044150 句柄对解析（e0330 既档）→")
L.append("  FUN_6f8aa520(解析对象,unit) 第二注册（e0278 §Q6 既档·R533 链同形）→")
L.append("  相位 2 'uref' AGILE 借出核（e0211 既档形逐站对合）＝FUN_6f6675d0 tag getter 'uref'（S5 族 member）→")
L.append("  FUN_6f0219f0(ecx=tag) 类型注册节点（e0211 ECX 传 tag 既档）→push [节点+0x70] 域对象引用→")
L.append("  FUN_6f038b20(ecx=[ebp-0x3c] 栈缓冲, edx=tag, param=域对象) +agl 栈上下文构造（e0211 既档）→")
L.append("  FUN_6f1012b0(1) 借出（e0211/e0169 既档）→[记录+0x54]=实例→vt+0x1c tag getter 虚调→FUN_6f02fbf0 类型门")
L.append("  （e0239 既档）→inc [实例+4]→vt+0x78 receiver 虚调 (unit,0)＝e0211:1298 boolexpr receiver 既档站 0x6f8a4654→")
L.append("  相位 3 'lga+' 记录对＝[ai+0xac] CAgentPtr 门→FUN_6f044150→FUN_6f037350→'lga+'(0x2b61676c·R540 既档 magic)")
L.append("  门→[实例+0x24]/[+0x28]=[记录+0x14]/[+0x18]（R537② 偏移对象域写站候选）＋缺省 -1/-1→第二遍同形→")
L.append("  [ai+0xac]/[ai+0xb0]=[记录+0x14]/[+0x18]（或 -1/-1 清对）→")
L.append("  相位 4 施加链＝FUN_6f8a2c10([ebp-0x4c] 记录, ai)→FUN_6f8a5550(unit,1)→FUN_6f8a9960(unit,1,0,1,1)")
L.append("  （e0261 编队变化支既档点名）→FUN_6f8a4b00() 门（零在档新登记 570B/206 条·SEH handler 0x6f941ec8）→")
L.append("  [ai+0x6c] bit8=0x100 GroupTimedLife 开关（R534 语义既档同值 or/and 对合·宿主类归属沿留）→")
L.append("  FUN_6f045ec0([ai+0x7c], unit+0x164, ai)（unit+0x164＝R540 通知 thunk add ecx,0x164 目标域既档形）")
L.append("  失败→FUN_6f046430([ai+0x7c],1)＋FUN_6f046430([ai+0x80],1)（e0313 setter 既档）→")
L.append("  实例 release＝dec [实例+4]→零→vt slot0 析构虚调→SEH 退帧＋FUN_6f771125 cookie 校验（e0099 既档）→ret 4")
for t in I2:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("  尾后 cc×10＋邻体头 0x6f8a47a0（55 8b ec 6a ff 68 序言边界钉）；体 sha256=0be081c0…cecfc3")
L.append("")
L.append("== S3 FUN_6f675d20 own-body 全转录 [0x6f675d20,0x6f675d43) 35B/13 条（thiscall unit·裸 ret） ==")
L.append("  形＝esi=ecx=unit→vt slot59（[eax+0xec]）虚调 (0)→FUN_6f673200(ecx=0xd0006 订单 id, edx=slot59 返回)")
L.append("  ＝池化事件构造按订单 id（e0250 既档形·0xd0006 业务名沿留·e0250 stop=0xd0005/hold=0xd0016 邻既档域）→")
L.append("  FUN_6f675d60(unit, 事件)＝下单链下游（e0264 vt+0xec→0x6f673200→FUN_6f675d60 邻形既档＋e0310 站 0x6f662c1c join）")
for t in I3:
    L.append("  0x%08x: %s %s" % (t[0], t[2], t[3]))
L.append("  尾后 cc×13＋邻接微体 0x6f675d50 12B（push edx; call 0x6f40ebd0; mov eax,1; ret·cc 环绕·零在档新登记")
L.append("  ·callee 0x6f40ebd0 零在档沿留·体 sha256=0a89fa4a…cafda）＋cc×4＋邻体头 0x6f675d60（55 8b ec 6a ff 68·")
L.append("  e0264 下单链既档 callee·extent 293B/87 条新钉）；FUN_6f675d20 体 sha256=e5007b1e…c74d18")
L.append("")
L.append("== S4 借出链 callee extent 表（17 件机器走查断言＋tag getter 钉） ==")
for _t, _sz, _n, _note in (
    (0x6F6698F0, 564, 204, "e0278 R533 链既档点名"),
    (0x6F044150, 27, 11, "e0330/e0256 句柄对解析体既档"),
    (0x6F8AA520, 515, 176, "e0278 §Q6 第二注册既档"),
    (0x6F6675D0, 6, 2, "tag getter 'uref' 6B（e0340 名级既档·tag 身份本刀新读）"),
    (0x6F0219F0, 97, 43, "e0211 AGILE_TYPE_DATA 注册节点既档"),
    (0x6F038B20, 103, 29, "e0211 +agl 栈上下文构造既档"),
    (0x6F1012B0, 59, 30, "e0211/e0169 借出通路既档"),
    (0x6F02FBF0, 33, 11, "e0239 类型校验门既档"),
    (0x6F037350, 110, 47, "R540 通知链既档点名"),
    (0x6F8A2C10, 262, 80, "零在档新登记 extent"),
    (0x6F8A5550, 641, 210, "e0250g 名级既档·extent 新"),
    (0x6F8A9960, 66, 31, "e0261 编队变化支既档点名"),
    (0x6F8A4B00, 570, 206, "零在档新登记·SEH handler 0x6f941ec8"),
    (0x6F045EC0, 54, 23, "e0256-prodline 名级既档·extent 新"),
    (0x6F046430, 38, 14, "e0313 setter 既档"),
    (0x6F673200, 281, 96, "e0250 池化事件构造既档"),
    (0x6F675D60, 293, 87, "e0264/e0310 下单链既档·extent 新"),
):
    L.append("  FUN_%08x [0x%08x,0x%08x) %dB/%d条 %s" % (_t, _t, _t + _sz, _sz, _n, _note))
L.append("")
L.append("== S5 tag getter 族普查（b8 imm32 c3 6B 形·0x10 步进·[0x6f667330,0x6f667706) 62 member） ==")
L.append("  族界＝首 member 0x6f667330（0x6f666800 起扫零更早）／末 0x6f667700／步进全 0x10；")
L.append("  member join＝0x6f6673d0 imm32=0x74736b41='tskA'（e0258:433 既档逐字对合）＋0x6f6673c0='task'＋")
L.append("  0x6f667470=0x2b773375='+w3u'；本刀 callee member＝0x6f6675d0 imm32=0x75726566（MSB→LSB 'uref'）")
L.append("  ＝e0239 槽7 tag getter 机制既档族（+trg/tcnd/+tac/+tex/rldh/+aga 七类体级＋boolexpr 族 bAnd/+bOr/bNot/+flt/bExp）")
L.append("  同机制异形（槽7 为 vt 虚调成员·本族为独立 6B 直返体）；62 member imm32 全表：")
L.append("  " + " ".join("0x%08x:0x%08x" % (a, v) for a, v in FAM))
L.append("")
L.append("== S6 caller/dword 引用普查 ==")
L.append("FUN_6f8a4580：E8 恰 8（全 AI 带 0x6f89/0x6f8a）/E9 恰 0/全节 dword 恰 0＝纯 E8 直调面（carrychk3 普查既档复钉）")
L.append("  站集 {0x6f898389,0x6f899ce6,0x6f89c401,0x6f89edb7,0x6f8a1d4b(R533 既档站),0x6f8aa863,0x6f8aa950,0x6f8aaa30}")
L.append("  宿主归属（回扫＋线性包含核）＝{0x6f8981d0,0x6f899c20,0x6f89c310,0x6f89ec60,0x6f8a1cb0(R533 既档),0x6f8aa730×3}")
L.append("FUN_6f675d20：E8 恰 71（带内 24）/E9 恰 4/全节 dword 恰 0（carrychk3 普查既档复钉）＝E9 四站全带外")
L.append("  E9 站 {0x6f50f8fd,0x6f515945,0x6f5e7f38,0x6f5f34e4}（尾跳 thunk 形·0x6f50-0x6f5f 行为带）")
L.append("  E8 带内 24 站 {0x6f89556b,0x6f895a8d,0x6f898336,0x6f8983d5,0x6f8987d8,0x6f898b9e,0x6f898f1b,0x6f899d3e,")
L.append("  0x6f89e3ff,0x6f89ed9b,0x6f89ffbd,0x6f8a010f,0x6f8a0416,0x6f8a069b,0x6f8a07c2,0x6f8a08d4,0x6f8a0a80,")
L.append("  0x6f8a1190,0x6f8a1c33,0x6f8a1d69(R533 既档站),0x6f8a6141,0x6f8a6b12,0x6f8a74ce,0x6f8a7a9d}")
L.append("  E8 带外 47 站 {0x6f50fa78,0x6f562c83,0x6f5710bd,0x6f5def10,0x6f5e1eb4,0x6f5e42e7,0x6f5e4ec9,0x6f5e4fb4,")
L.append("  0x6f5e5194,0x6f5e5267,0x6f5e5308,0x6f5e5b67,0x6f5e68f7,0x6f5e7427,0x6f5e7a51,0x6f5e7ce9,0x6f5e7d9b,")
L.append("  0x6f5e7e0c,0x6f5e801f,0x6f5ead5c,0x6f5eb2a5,0x6f5eb2f3,0x6f5ec172,0x6f5ec5e6,0x6f5ec820,0x6f5ece0e,")
L.append("  0x6f5ed3e8,0x6f5ed82e,0x6f5eeb23,0x6f5ef356,0x6f5ef6b6,0x6f5efa1b,0x6f5eff05,0x6f5f02f3,0x6f5f0ab1,")
L.append("  0x6f5f15fa,0x6f5f1701,0x6f5f1f65,0x6f5f20a5,0x6f5f23b2,0x6f5f2466,0x6f5f2945,0x6f5f2a94,0x6f5f2db0,")
L.append("  0x6f5f38a9,0x6f6123c4,0x6f613ee4}")
L.append("  75 站起点核验全过；e0215-round2 两行表读数（0x6f8a468a/0x6f8a46cc→FUN_6f8a4580）＝站址落 'lga+' cmp imm32")
L.append("  场＝非指令起点·容器归属与 S2 extent 对合（表形态未 join·不冲突声明）")
L.append("")
L.append("== S7 宿主五件 extent＋真界勘正 ==")
L.append("  FUN_6f8981d0 [0x6f8981d0,0x6f898445) 629B/205条（e0333 生命比例宿主名级既档）")
L.append("  FUN_6f899c20 [0x6f899c20,0x6f899d9c) 380B/133条（e0333 生命比例宿主名级既档）")
L.append("  FUN_6f89c310 [0x6f89c310,0x6f89c5f8) 744B/260条（e0223ev86 名级既档）")
L.append("  FUN_6f89ec60 [0x6f89ec60,0x6f89edd6) 374B/130条 rets={0x6f89eda6,0x6f89edc2,0x6f89edd3}")
L.append("    ＝R529/531 教训既档复钉（实三 ret 非双）")
L.append("  FUN_6f8aa730 真界 [0x6f8aa730,0x6f8aab71) 1089B/384条 rets={0x6f8aa97d,0x6f8aaa9d,0x6f8aab6e(ret 0x10)}")
L.append("    ＝第一 ret 假界勘正：标准走查截于 0x6f8aa980（592B/203条·ret 后随次体 558bec 非垫＝无缝续体）·")
L.append("    cc-only 走查真界机器读数·三站 {0x6f8aa863,0x6f8aa950,0x6f8aaa30} 全含（e0333 生命比例宿主名级既档）")
L.append("")
L.append("== 定谳 ==")
L.append("① R534 沿留②闭合＝FUN_6f8a4580 own-body 全转录 534B/176 条＝AI 对象借用施加核（四相位）：")
L.append("   注册（FUN_6f6698f0 记录→FUN_6f044150→FUN_6f8aa520 第二注册）→'uref' AGILE 借出核（e0211 既档形逐站对合）")
L.append("   →'lga+' 记录对双通道（[实例+0x24]/[+0x28] 写＝R537② 写站候选·[ai+0xac] CAgentPtr 对写）→施加链")
L.append("   （0x6f8a2c10/0x6f8a5550/0x6f8a9960/0x6f8a4b00→[ai+0x6c] bit8 GroupTimedLife 开关＝R534 语义既档 join·")
L.append("   0x6f045ec0(unit+0x164) 通知域→0x6f046430×2→release→cookie）＝caller E8 恰 8 全 AI 带/E9/dword 零")
L.append("② R534 沿留③闭合＝FUN_6f675d20 own-body 全转录 35B/13 条＝unit thiscall 收尾原语体级（e0330/e0250 既档 join）")
L.append("   ＝vt slot59(0)→FUN_6f673200(ecx=0xd0006, edx=vt 返回) 池化事件构造→FUN_6f675d60(unit,事件) 下单链下游")
L.append("   ＝0xd0006 订单 id 常量机器钉（业务名沿留·订单域 e0250 既档）")
L.append("③ 新登记＝'uref' tag getter 族普查 62 member（[0x6f667330,0x6f667706)·0x10 步进·e0258 'tskA' member 既档 join")
L.append("   ＋e0239 槽7 tag getter 机制既档族同机制异形）；FUN_6f8a2c10 262B/FUN_6f8a4b00 570B（SEH handler 0x6f941ec8）")
L.append("   /FUN_6f675d60 293B/FUN_6f8a5550 641B/FUN_6f045ec0 54B extent 新钉；邻接微体 0x6f675d50 12B 新登记")
L.append("④ 勘正候选＝FUN_6f8aa730 真界 1089B/384 条（第一 ret 假界·标准走查截 0x6f8aa980 592B/203条·cc-only 真界）·")
L.append("   本刀 extent 级登记·宿主归属三站包含核过；FUN_6f89ec60 rets 恰三（R529/531 教训既档复钉）")
L.append("⑤ 沿留声明＝[ai+0x6c] 宿主类归属（CAiCaptain 带·R535 域）／0xd0006 业务名／0x6f8a4b00·0x6f8a2c10·0x6f675d60")
L.append("   ·0x6f40ebd0 own-body／SEH handler 0x6f941e10·0x6f941ec8 own-body＝各域窗按需（本刀零猜测零业务名杜撰）")
L.append("")
L.append("== 自检 ==")
L.append("SELF-CHECK %d/%d PASS" % (npass, total))
if FAILS:
    for n, d in FAILS:
        L.append("FAIL %s: %s" % (n, d))

text = "\n".join(L) + "\n"
print(text)
digest = hashlib.sha256(text.encode("utf-8")).hexdigest()
print("-- 摘要 sha256 %s（%d 字节·纯 LF）" % (digest, len(text.encode("utf-8"))))

if "--write" in sys.argv[1:]:
    open(SUMMARY_PATH, "wb").write(text.encode("utf-8"))
    print("-- written %s" % SUMMARY_PATH)
if "--check" in sys.argv[1:]:
    cur = open(SUMMARY_PATH, "rb").read()
    same = cur == text.encode("utf-8")
    print("-- check vs %s: %s" % (SUMMARY_PATH, "SAME" if same else "DIFF"))
    if not same:
        raise SystemExit(2)

if FAILS:
    print("-- SELF-CHECK RED: %d 失败" % len(FAILS))
    raise SystemExit(1)
