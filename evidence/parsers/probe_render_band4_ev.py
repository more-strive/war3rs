# -*- coding: utf-8 -*-
# R268 探针（RENDER-BAND4-EV·probe_render_band4_ev.py）：R266 沿留移交③主面取证
# ＝次体候选带四件 own-body 体级逐句（取证窗·零桥 capstone＋PE 直读·零新 REA job）
# ＝主面①＝0x6f165800 own-body 全 SEQ（[0x6f165800,0x6f1658ae) 174B/77 条 ret8_cc）＝thiscall 双参
#   （ecx=esi=this·[ebp+8]=arg1·[ebp+0xc]=arg2）＝**临界区保护 send 面逐句**：EnterCS([esi+0x44])
#   →门 [esi+4]==-1→LeaveCS+快速退（mov esp,ebp 复位形 epilogue）→[esi+0x70] 非负计数门
#   （cmovle/setne·[ebp-4] 旗）→WS2_32!#19 send 4 栈参 (sock=[esi+4], buf=[ebp+8], len=[ebp+0xc],
#   flags=0)→-1→WS2_32!#111 WSAGetLastError→0x2733(=WSAEWOULDBLOCK 10035)→错误路径 vt [eax+0x24]
#   ／部分发送前进（buf+=sent·len-=sent）→call 0x6f162d00（本窗新登记 361B/127 条 ret8_cc extent·
#   登记不展开）→尾门 [ebp-4]/eax→vt [edx+0x3c](arg)→LeaveCS→ret 8＝IAT 五槽＋vt 两槽（机械解·
#   虚槽语义不猜）。
# ＝主面②＝stub 三件 own-body＝{0x6f165b70/0x6f165bb0 各 3B/1 条 ret 4 同 sha}＋0x6f165c40
#   5B/2 条 {xor eax,eax; ret 4}＝R263 TWINPAIR pack_band extent 逐件 live join＋边界 cc 链复验。
# ＝census＝800: E8 恰 2 站 {0x6f15ab55/0x6f15afec·宿主候选启发式登记}＋E9 0＋dw 3
#   {.rdata 三槽 0x6f9638fc/0x6f963944/0x6f96398c 步进恒 0x48·各槽前后 5 槽行
#   {0x6f161e30,800,b80,c50,bc0} 三表全等}；stub 三件: E8/E9 全零·dw 各 2 槽
#   {0x6f9637b4/b8/bc 新表组}＋{0x6f9637f4/f8/fc＝R266 槽窗既钉 join}。
# ＝join＝R266 PIN_MAIN live 复验（0x6f1657a0 sha/size/insns＋post cc15==本面 pre 墙＋head8 join）
#   ＋R263 band 链 b50..c50 逐件 live 复验＋R266 槽窗 16 槽读回＋ws2_32 本机导出表序号名
#   （辅助定性·机读非运行期·R265 先例·#1/#3/#6/#17 与 R265 既钉逐点 join）。
# ＝机读纪律＝全部 PIN 值自 Game.dll 机械读数注入（builder .local/render-band4-ev-r268/
#   recon2→gen_probe），join 常量自 R266/R263 在档探针 ast 提取；零手抄；
#   --write 双跑＋--check 复跑同哈希。
import argparse
import hashlib
import io
import os
import struct
import sys

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = HERE
for _ in range(5):
    if os.path.isdir(os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone")):
        break
    REPO = os.path.dirname(REPO)
sys.path.insert(0, os.path.join(REPO, "evidence", "parsers"))
from probe_e0324_doodad_audio_static import GAME_DLL_SHA256, load_pe, va2off  # noqa: E402

sys.stdout.reconfigure(encoding="utf-8")
GAME = os.path.join(REPO, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
data, base, secs = load_pe(GAME)
assert hashlib.sha256(data).hexdigest() == GAME_DLL_SHA256
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
NL = chr(10)
SUMMARY = os.path.join(REPO, "evidence", "summaries", "render-band4-ev.txt")
TEXT = next(s for s in secs if s[0] == ".text")
tva, troff, trsz = TEXT[1], TEXT[3], TEXT[4]
TB = data[troff:troff + trsz]

CHECKS = []
FAILS = []


def check(cond, msg):
    CHECKS.append(bool(cond))
    if not cond:
        FAILS.append(msg)
    return bool(cond)


OUT = []


def A(s):
    OUT.append(s)
    print(s)


def rb(va, n):
    o = va2off(secs, va)
    return data[o:o + n] if o is not None else b""


def r32(va):
    b = rb(va, 4)
    return struct.unpack("<I", b)[0] if len(b) == 4 else 0


def decode(start, n):
    out = []
    for ins in md.disasm(rb(start, n), start):
        out.append(ins)
    return out


def fmt_seq(insns):
    return NL.join("%08x|%s|%s|%s" % (i.address, i.bytes.hex(), i.mnemonic, i.op_str)
                   for i in insns)


def sec_of(va):
    for s in secs:
        if s[1] <= va < s[1] + s[4]:
            return s[0]
    return "unmapped"


def body_pin(start, end):
    n = end - start
    body = rb(start, n)
    return hashlib.sha256(body).hexdigest(), n, len(decode(start, n))


def cc_run(va, cap=64):
    n = 0
    while n < cap and rb(va + n, 1) == b"\xcc":
        n += 1
    return n


def ws2_32_ordinal_names():
    """本机系统 ws2_32.dll 静态导出表序号名解析（辅助定性·机读·R265 先例）。

    32 位 SysWOW64 副本与 Game.dll 位宽一致；字段布局经字节探针核
    （0x20=AddressOfNames·0x24=AddressOfNameOrdinals）。"""
    root = os.environ.get("SystemRoot", r"C:\Windows")
    p = os.path.join(root, "SysWOW64", "ws2_32.dll")
    if not os.path.exists(p):
        p = os.path.join(root, "System32", "ws2_32.dll")
    if not os.path.exists(p):
        return {}
    d = open(p, "rb").read()
    pe = struct.unpack_from("<I", d, 0x3C)[0]
    opt = pe + 0x18
    magic = struct.unpack_from("<H", d, opt)[0]
    exp_rva = struct.unpack_from("<I", d, opt + (0x70 if magic == 0x20B else 0x60))[0]
    nsec = struct.unpack_from("<H", d, pe + 6)[0]
    secoff = opt + struct.unpack_from("<H", d, pe + 20)[0]

    def r2o(rva):
        for i in range(nsec):
            s = secoff + 40 * i
            va0 = struct.unpack_from("<I", d, s + 12)[0]
            sz = max(struct.unpack_from("<I", d, s + 8)[0],
                     struct.unpack_from("<I", d, s + 16)[0])
            raw = struct.unpack_from("<I", d, s + 20)[0]
            if va0 <= rva < va0 + sz:
                return raw + (rva - va0)
        return None
    eo = r2o(exp_rva)
    if eo is None:
        return {}
    nnam = struct.unpack_from("<I", d, eo + 0x18)[0]
    base_ord = struct.unpack_from("<I", d, eo + 0x10)[0]
    no = r2o(struct.unpack_from("<I", d, eo + 0x20)[0])
    nro = r2o(struct.unpack_from("<I", d, eo + 0x24)[0])
    if no is None or nro is None:
        return {}
    out = {}
    for i in range(nnam):
        noff = struct.unpack_from("<I", d, no + 4 * i)[0]
        s0 = r2o(noff)
        if s0 is None:
            continue
        nm = d[s0:s0 + 64]
        nm = nm[:nm.find(b"\0")].decode("ascii", "replace")
        o = base_ord + struct.unpack_from("<H", d, nro + 2 * i)[0]
        out["#%d" % o] = nm
    return out


# ---- PIN（builder 机械读数注入·零手抄） ----
PIN_MAIN = {"start": "0x6f165800", "end": "0x6f1658ae", "size": 174, "form": "ret8_cc",
    "sha256": "9cfc2ef9c2255193fd1a251708940a3ed1d1c5d463bf0588a0369aa5e71d0470", "insns_n": 77,
    "head8": "558bec51568bf157", "prev_tail3": "c20800", "pre_cc_n": 15,
    "post_cc_n": 2, "next_cand": "0x6f1658b0", "next_head8": "558bec8b4514538b",
    "epi_fast_va": "0x6f165821", "epi_fast_bytes": "5f5e8be55dc20800",
    "send_site": "0x6f165849", "send_slot": "0x6f94e944",
    "werr_site": "0x6f165863", "werr_slot": "0x6f94e968", "werr_code": "0x2733",
    "enter_site": "0x6f16580c", "leave_fast_site": "0x6f16581b", "leave_main_site": "0x6f165878",
    "c2d00_site": "0x6f16588e", "c2d00": "0x6f162d00",
    "vt24_site": "0x6f165874", "vt3c_site": "0x6f1658a2",
    "seq": """6f165800|55|push|ebp
6f165801|8bec|mov|ebp, esp
6f165803|51|push|ecx
6f165804|56|push|esi
6f165805|8bf1|mov|esi, ecx
6f165807|57|push|edi
6f165808|8d7e44|lea|edi, [esi + 0x44]
6f16580b|57|push|edi
6f16580c|ff1580e2946f|call|dword ptr [0x6f94e280]
6f165812|8b4e04|mov|ecx, dword ptr [esi + 4]
6f165815|83f9ff|cmp|ecx, -1
6f165818|750f|jne|0x6f165829
6f16581a|57|push|edi
6f16581b|ff1584e2946f|call|dword ptr [0x6f94e284]
6f165821|5f|pop|edi
6f165822|5e|pop|esi
6f165823|8be5|mov|esp, ebp
6f165825|5d|pop|ebp
6f165826|c20800|ret|8
6f165829|8b4670|mov|eax, dword ptr [esi + 0x70]
6f16582c|33d2|xor|edx, edx
6f16582e|85c0|test|eax, eax
6f165830|53|push|ebx
6f165831|8b5d0c|mov|ebx, dword ptr [ebp + 0xc]
6f165834|0f4ec2|cmovle|eax, edx
6f165837|85c0|test|eax, eax
6f165839|0f95c2|setne|dl
6f16583c|8955fc|mov|dword ptr [ebp - 4], edx
6f16583f|85d2|test|edx, edx
6f165841|7544|jne|0x6f165887
6f165843|52|push|edx
6f165844|53|push|ebx
6f165845|ff7508|push|dword ptr [ebp + 8]
6f165848|51|push|ecx
6f165849|ff1544e9946f|call|dword ptr [0x6f94e944]
6f16584f|8bc8|mov|ecx, eax
6f165851|83f9ff|cmp|ecx, -1
6f165854|740d|je|0x6f165863
6f165856|3bcb|cmp|ecx, ebx
6f165858|7d1d|jge|0x6f165877
6f16585a|8b4508|mov|eax, dword ptr [ebp + 8]
6f16585d|03c1|add|eax, ecx
6f16585f|2bd9|sub|ebx, ecx
6f165861|eb27|jmp|0x6f16588a
6f165863|ff1568e9946f|call|dword ptr [0x6f94e968]
6f165869|3d33270000|cmp|eax, 0x2733
6f16586e|7417|je|0x6f165887
6f165870|8b06|mov|eax, dword ptr [esi]
6f165872|8bce|mov|ecx, esi
6f165874|ff5024|call|dword ptr [eax + 0x24]
6f165877|57|push|edi
6f165878|ff1584e2946f|call|dword ptr [0x6f94e284]
6f16587e|5b|pop|ebx
6f16587f|5f|pop|edi
6f165880|5e|pop|esi
6f165881|8be5|mov|esp, ebp
6f165883|5d|pop|ebp
6f165884|c20800|ret|8
6f165887|8b4508|mov|eax, dword ptr [ebp + 8]
6f16588a|53|push|ebx
6f16588b|50|push|eax
6f16588c|8bce|mov|ecx, esi
6f16588e|e86dd4ffff|call|0x6f162d00
6f165893|837dfc00|cmp|dword ptr [ebp - 4], 0
6f165897|75de|jne|0x6f165877
6f165899|85c0|test|eax, eax
6f16589b|74da|je|0x6f165877
6f16589d|8b16|mov|edx, dword ptr [esi]
6f16589f|8bce|mov|ecx, esi
6f1658a1|50|push|eax
6f1658a2|ff523c|call|dword ptr [edx + 0x3c]
6f1658a5|5b|pop|ebx
6f1658a6|5f|pop|edi
6f1658a7|5e|pop|esi
6f1658a8|8be5|mov|esp, ebp
6f1658aa|5d|pop|ebp
6f1658ab|c20800|ret|8"""}

PIN_B70 = {"start": "0x6f165b70", "end": "0x6f165b73", "size": 3, "form": "ret4_cc",
    "sha256": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99", "insns_n": 1, "prev_tail3": "c20400", "pre_cc_n": 10,
    "post_cc_n": 13, "next_cand": "0x6f165b80", "next_head8": "558bec33c0394508",
    "seq": """6f165b70|c20400|ret|4"""}

PIN_BB0 = {"start": "0x6f165bb0", "end": "0x6f165bb3", "size": 3, "form": "ret4_cc",
    "sha256": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99", "insns_n": 1, "prev_tail3": "c20400", "pre_cc_n": 11,
    "post_cc_n": 13, "next_cand": "0x6f165bc0", "next_head8": "558bec8b45086a04",
    "seq": """6f165bb0|c20400|ret|4"""}

PIN_C40 = {"start": "0x6f165c40", "end": "0x6f165c45", "size": 5, "form": "ret4_cc",
    "sha256": "5fed5afb29946811bf02359627a94bc01d08d31b779528feaadde3866af9c855", "insns_n": 2, "prev_tail3": "c20400", "pre_cc_n": 13,
    "post_cc_n": 11, "next_cand": "0x6f165c50", "next_head8": "558bec56578b7d08",
    "seq": """6f165c40|33c0|xor|eax, eax
6f165c42|c20400|ret|4"""}

PIN_JOINT_266 = {"main_start": "0x6f1657a0", "main_end": "0x6f1657f1", "main_size": 81,
    "main_insns": 31, "main_form": "ret8_cc",
    "main_sha256": "06aab8db470e8af03affd728fe76c273aa5730ab97df2750c99fa47d87feec31",
    "post_cc_n": 15, "next_body_cand": "0x6f165800",
    "next_body_head8": "558bec51568bf157"}

PIN_BAND_263 = [
    {"kind": "body", "start": "0x6f165b50", "end": "0x6f165b66", "size": 22, "insns": 10, "form": "ret4_cc", "pro": "558bec", "sha": "1676e7747c2dde4923d0ebdf1f1439279bd54736d3b45589a0bdaa604dc9bc82"},
    {"kind": "cc", "start": "0x6f165b66", "len": 10},
    {"kind": "body", "start": "0x6f165b70", "end": "0x6f165b73", "size": 3, "insns": 1, "form": "ret4_cc", "pro": "c20400", "sha": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99"},
    {"kind": "cc", "start": "0x6f165b73", "len": 13},
    {"kind": "body", "start": "0x6f165b80", "end": "0x6f165ba5", "size": 37, "insns": 15, "form": "ret4_cc", "pro": "558bec", "sha": "c91375a39bc57641a8208bd1d9ea9fad058f4b36fae0cb9273bf0f5fb3c70200"},
    {"kind": "cc", "start": "0x6f165ba5", "len": 11},
    {"kind": "body", "start": "0x6f165bb0", "end": "0x6f165bb3", "size": 3, "insns": 1, "form": "ret4_cc", "pro": "c20400", "sha": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99"},
    {"kind": "cc", "start": "0x6f165bb3", "len": 13},
    {"kind": "body", "start": "0x6f165bc0", "end": "0x6f165be6", "size": 38, "insns": 13, "form": "ret4_cc", "pro": "558bec", "sha": "3b4ad06c4c17fc07ca69d1e5087264b2f039ae69e44f91ad6e374e057ea468d2"},
    {"kind": "cc", "start": "0x6f165be6", "len": 10},
    {"kind": "body", "start": "0x6f165bf0", "end": "0x6f165c2c", "size": 60, "insns": 30, "form": "ret4_cc", "pro": "558bec", "sha": "705f3d37fe8c337be93f16203ad01fd8fc3e709ce3735074ec7264174b3c5792"},
    {"kind": "cc", "start": "0x6f165c2c", "len": 4},
    {"kind": "body", "start": "0x6f165c30", "end": "0x6f165c33", "size": 3, "insns": 1, "form": "ret4_cc", "pro": "c20400", "sha": "e598d0c3ba86d917b177d7adde0556aa99bc355543c57aee0a3e50b684dd7e99"},
    {"kind": "cc", "start": "0x6f165c33", "len": 13},
    {"kind": "body", "start": "0x6f165c40", "end": "0x6f165c45", "size": 5, "insns": 2, "form": "ret4_cc", "pro": "33c0c2", "sha": "5fed5afb29946811bf02359627a94bc01d08d31b779528feaadde3866af9c855"},
    {"kind": "cc", "start": "0x6f165c45", "len": 11},
    {"kind": "body", "start": "0x6f165c50", "end": "0x6f165ca9", "size": 89, "insns": 36, "form": "ret4_cc", "pro": "558bec", "sha": "28e11207e8c156fe689fefd2070ac81733d49ca002c1276036c0950847701479"},
]

PIN_CENSUS = {
    "0x6f165800": {"e8": ["0x6f15ab55", "0x6f15afec"], "e9": [],
                   "dw": ['0x6f9638fc:.rdata', '0x6f963944:.rdata', '0x6f96398c:.rdata']},
    "0x6f165b70": {"e8": [], "e9": [], "dw": ['0x6f9637b4:.rdata', '0x6f9637f4:.rdata']},
    "0x6f165bb0": {"e8": [], "e9": [], "dw": ['0x6f9637bc:.rdata', '0x6f9637fc:.rdata']},
    "0x6f165c40": {"e8": [], "e9": [], "dw": ['0x6f9637b8:.rdata', '0x6f9637f8:.rdata']}}

PIN_SLOT_ROWS = {
    "0x6f9638f8": ["0x6f161e30", "0x6f165800", "0x6f165b80", "0x6f165c50", "0x6f165bc0"],
    "0x6f963940": ["0x6f161e30", "0x6f165800", "0x6f165b80", "0x6f165c50", "0x6f165bc0"],
    "0x6f963988": ["0x6f161e30", "0x6f165800", "0x6f165b80", "0x6f165c50", "0x6f165bc0"]}
PIN_SLOT_STRIDE = 0x48

PIN_STUB_DUO = {"0x6f9637b4": "0x6f165b70", "0x6f9637b8": "0x6f165c40",
                "0x6f9637bc": "0x6f165bb0"}

PIN_SLOT_WIN_266 = {
    "0x6f9637d0": "0x6f15ee90:.text",
    "0x6f9637d4": "0x6f15d540:.text",
    "0x6f9637d8": "0x6f1611e0:.text",
    "0x6f9637dc": "0x6f160080:.text",
    "0x6f9637e0": "0x6f15f850:.text",
    "0x6f9637e4": "0x6f15f670:.text",
    "0x6f9637e8": "0x6f15edd0:.text",
    "0x6f9637ec": "0x6f161df0:.text",
    "0x6f9637f0": "0x6f1657a0:.text",
    "0x6f9637f4": "0x6f165b70:.text",
    "0x6f9637f8": "0x6f165c40:.text",
    "0x6f9637fc": "0x6f165bb0:.text",
    "0x6f963800": "0x6fa7352c:.rdata",
    "0x6f963804": "0x6f1655b0:.text",
    "0x6f963808": "0x6f161d70:.text",
    "0x6f96380c": "0x6f15db20:.text",
}

PIN_STATIONS = {
    "0x6f15ab55->0x6f165800": {"before": """0|108b4d2485c9|adc|byte ptr [ebx - 0x367adbb3], cl
6|7409|je|0x6f15ab5a
8|51|push|ecx
9|50|push|eax
a|8bce|mov|ecx, esi""", "after": """5|8bce|mov|ecx, esi
7|e8df950000|call|0x6f164140
c|85c0|test|eax, eax
e|7412|je|0x6f15ab77
10|8b4e60|mov|ecx, dword ptr [esi + 0x60]
13|6a01|push|1
15|56|push|esi""", "host_cand": "0x6f15aac3", "host_end": "0x6f15ab92", "host_kind": "ret0x20_cc"},
    "0x6f15afec->0x6f165800": {"before": """0|108b452085c0|adc|byte ptr [ebx - 0x3f7adfbb], cl
6|7409|je|0x6f15aff1
8|50|push|eax
9|51|push|ecx
a|8bce|mov|ecx, esi""", "after": """5|8bce|mov|ecx, esi
7|e848910000|call|0x6f164140
c|6a01|push|1
e|85c0|test|eax, eax
10|751b|jne|0x6f15b019
12|8bce|mov|ecx, esi
14|e89b540000|call|0x6f1604a0""", "host_cand": "0x6f15af93", "host_end": "0x6f15b036", "host_kind": "ret0x1c_cc"},
}

PIN_IAT_NEW = {"0x6f94e944": "WS2_32.dll!#19", "0x6f94e968": "WS2_32.dll!#111"}
PIN_IAT_KNOWN = {"0x6f94e280": "KERNEL32.dll!EnterCriticalSection",
                 "0x6f94e284": "KERNEL32.dll!LeaveCriticalSection"}
PIN_W32 = {"#17": "recvfrom", "#19": "send", "#111": "WSAGetLastError",
           "#1": "accept", "#3": "closesocket", "#6": "getsockname"}

PIN_2D00 = {"start": "0x6f162d00", "end": "0x6f162e69", "size": 361, "insns": 127,
    "form": "ret8_cc", "sha256": "0c862e1226c276f6dcdece7425f5ba75c2d6d46dbdaddfc1c3873228db7eebb8", "head8": "558bec51578bf9ff",
    "prev_tail3": "c21400", "pre_cc_n": 5, "post_cc_n": 7,
    "next_head8": "558bec8b81300600"}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--check", action="store_true")
    args = ap.parse_args()
    if not args.write and not args.check:
        ap.error("need --write or --check")

    # --- JOIN R266：0x6f1657a0 own-body live 复验＋边界链 ---
    S266, E266 = int(PIN_JOINT_266["main_start"], 16), int(PIN_JOINT_266["main_end"], 16)
    sha266, n266, ins266 = body_pin(S266, E266)
    check(n266 == PIN_JOINT_266["main_size"], "r266 main size")
    check(sha266 == PIN_JOINT_266["main_sha256"], "r266 main sha256")
    check(ins266 == PIN_JOINT_266["main_insns"], "r266 main insns")
    check(PIN_JOINT_266["main_form"] == "ret8_cc", "r266 main form")
    check(rb(E266 - 3, 3).hex() == "c20800", "r266 main tail ret8")
    check(cc_run(E266) == PIN_JOINT_266["post_cc_n"], "r266 post cc wall 15")
    check(E266 + PIN_JOINT_266["post_cc_n"] == int(PIN_JOINT_266["next_body_cand"], 16),
          "r266 next cand == 0x6f165800")
    check(rb(int(PIN_JOINT_266["next_body_cand"], 16), 8).hex() == PIN_JOINT_266["next_body_head8"],
          "r266 next head8 join")

    # --- 主面 0x6f165800 own-body ---
    S, E = int(PIN_MAIN["start"], 16), int(PIN_MAIN["end"], 16)
    insns = decode(S, E - S)
    body = rb(S, E - S)
    sha_m = hashlib.sha256(body).hexdigest()
    check(E - S == PIN_MAIN["size"], "main size 174")
    check(len(insns) == PIN_MAIN["insns_n"], "main insns_n 77")
    check(sha_m == PIN_MAIN["sha256"], "main sha256")
    check(PIN_MAIN["form"] == "ret8_cc", "main form ret8_cc")
    check(rb(S, 8).hex() == PIN_MAIN["head8"], "main head8 == R266 next_body_head8 join")
    check(rb(S - PIN_MAIN["pre_cc_n"] - 3, 3).hex() == PIN_MAIN["prev_tail3"],
          "main prev tail3 c20800（R266 ret 8·cc 墙前一体尾）")
    check(rb(S - 15, 15) == b"\xcc" * 15, "main pre cc wall 15（==R266 post）")
    check(cc_run(E) == PIN_MAIN["post_cc_n"], "main post cc n 2")
    check(E + PIN_MAIN["post_cc_n"] == int(PIN_MAIN["next_cand"], 16), "main next cand")
    check(rb(int(PIN_MAIN["next_cand"], 16), 8).hex() == PIN_MAIN["next_head8"], "main next head8")
    check(fmt_seq(insns) == PIN_MAIN["seq"].strip(), "main SEQ 77 rows exact")
    # 结构锚：EnterCS/门/快速退/两处 LeaveCS/send/werr/vt/c2d00 站字节
    check(rb(int(PIN_MAIN["enter_site"], 16), 6).hex() == "ff1580e2946f", "enter site ff15 EnterCS")
    check(rb(int(PIN_MAIN["epi_fast_va"], 16), 8).hex() == PIN_MAIN["epi_fast_bytes"],
          "fast epilogue bytes 5f5e8be55dc20800")
    check(insns[9].bytes.hex() == "8b4e04" and insns[10].bytes.hex() == "83f9ff",
          "gate load [esi+4] + cmp -1")
    check(insns[11].mnemonic == "jne" and insns[11].op_str == "0x6f165829",
          "gate jne 0x6f165829（slot==-1 fall-through 快速退）")
    send_site = int(PIN_MAIN["send_site"], 16)
    check(rb(send_site, 6).hex() == "ff1544e9946f", "send site ff15 0x6f94e944")
    push_row = next(i for i in insns if i.address == send_site - 1)
    check(push_row.bytes.hex() == "51" and push_row.mnemonic == "push",
          "send arg0 push ecx（sock=[esi+4] 未再装载）")
    werr_site = int(PIN_MAIN["werr_site"], 16)
    check(rb(werr_site, 6).hex() == "ff1568e9946f", "werr site ff15 0x6f94e968")
    wr = next(i for i in insns if i.address == werr_site + 6)
    check(wr.mnemonic == "cmp" and wr.op_str == "eax, 0x2733",
          "WSAEWOULDBLOCK 0x2733 gate")
    c2d_site = int(PIN_MAIN["c2d00_site"], 16)
    csb = rb(c2d_site, 5)
    check(csb.hex() == "e86dd4ffff", "c2d00 call bytes e86dd4ffff")
    rel = struct.unpack_from("<i", csb, 1)[0]
    check(c2d_site + 5 + rel == int(PIN_MAIN["c2d00"], 16), "c2d00 target 0x6f162d00")
    check(rb(int(PIN_MAIN["vt24_site"], 16), 3).hex() == "ff5024", "vt [eax+0x24] site")
    check(rb(int(PIN_MAIN["vt3c_site"], 16), 3).hex() == "ff523c", "vt [edx+0x3c] site")
    check(rb(int(PIN_MAIN["leave_fast_site"], 16), 6).hex() == "ff1584e2946f",
          "leave fast site ff15 LeaveCS")
    check(rb(int(PIN_MAIN["leave_main_site"], 16), 6).hex() == "ff1584e2946f",
          "leave main site ff15 LeaveCS")

    # --- stub 三件 own-body ---
    for PIN in (PIN_B70, PIN_BB0, PIN_C40):
        s0, e0 = int(PIN["start"], 16), int(PIN["end"], 16)
        sha0, n0, i0 = body_pin(s0, e0)
        tag = PIN["start"]
        check(n0 == PIN["size"], tag + " size")
        check(sha0 == PIN["sha256"], tag + " sha256")
        check(i0 == PIN["insns_n"], tag + " insns")
        check(PIN["form"] == "ret4_cc", tag + " form ret4_cc")
        check(rb(s0 - PIN["pre_cc_n"] - 3, 3).hex() == PIN["prev_tail3"],
              tag + " prev tail3 c20400（cc 墙前一体尾）")
        check(rb(s0 - PIN["pre_cc_n"], PIN["pre_cc_n"]) == b"\xcc" * PIN["pre_cc_n"],
              tag + " pre cc wall")
        check(cc_run(e0) == PIN["post_cc_n"], tag + " post cc wall")
        check(e0 + PIN["post_cc_n"] == int(PIN["next_cand"], 16), tag + " next cand")
        check(rb(int(PIN["next_cand"], 16), 8).hex() == PIN["next_head8"], tag + " next head8")
        check(fmt_seq(decode(s0, e0 - s0)) == PIN["seq"].strip(), tag + " SEQ rows exact")

    # --- JOIN R263 band 链 b50..c50 逐件 live 复验 ---
    for e in PIN_BAND_263:
        va0 = int(e["start"], 16)
        if e["kind"] == "cc":
            check(cc_run(va0) >= e["len"] and rb(va0, e["len"]) == b"\xcc" * e["len"],
                  "band cc @%s len %d" % (e["start"], e["len"]))
        else:
            sha0, n0, i0 = body_pin(va0, int(e["end"], 16))
            check(n0 == e["size"] and sha0 == e["sha"] and i0 == e["insns"]
                  and e["form"].startswith("ret"),
                  "band body @%s extent/sha live" % e["start"])
    check(PIN_BAND_263[0]["start"] == "0x6f165b50", "band segment starts at b50")
    check(PIN_BAND_263[-1]["start"] == "0x6f165c50", "band segment ends at c50 body")

    # --- census 三通道 ---
    for tgt_s, exp in PIN_CENSUS.items():
        tgt = int(tgt_s, 16)
        pat = struct.pack("<I", tgt)
        hits = []
        j = data.find(pat)
        while j >= 0:
            hits.append(j)
            j = data.find(pat, j + 1)
        e8 = []
        i = TB.find(b"\xe8")
        while i >= 0:
            if i + 5 <= len(TB):
                r = struct.unpack_from("<i", TB, i + 1)[0]
                if tva + i + 5 + r == tgt:
                    e8.append(tva + i)
            i = TB.find(b"\xe8", i + 1)
        e9 = []
        i = TB.find(b"\xe9")
        while i >= 0:
            if i + 5 <= len(TB):
                r = struct.unpack_from("<i", TB, i + 1)[0]
                if tva + i + 5 + r == tgt:
                    e9.append(tva + i)
            i = TB.find(b"\xe9", i + 1)
        check(["0x%08x" % x for x in e8] == exp["e8"], tgt_s + " census e8")
        check(["0x%08x" % x for x in e9] == exp["e9"], tgt_s + " census e9")
        dw_vas = []
        for off in hits:
            va = None
            for s in secs:
                if s[3] <= off < s[3] + s[4]:
                    va = s[1] + (off - s[3])
            if va is not None:
                dw_vas.append("0x%08x:%s" % (va, sec_of(va)))
            else:
                dw_vas.append("file:0x%08x" % off)
        check(dw_vas == exp["dw"], tgt_s + " census dw")

    # --- 槽读回：R266 槽窗 16 槽＋stub 新表组＋0x6f165800 三表 5 槽行 ---
    for va_s, rec in PIN_SLOT_WIN_266.items():
        v, dom = rec.split(":")
        check(r32(int(va_s, 16)) == int(v, 16), "r266 slot %s readback" % va_s)
        check(sec_of(int(v, 16)) == dom, "r266 slot %s domain" % va_s)
    for va_s, val_s in PIN_STUB_DUO.items():
        check(r32(int(va_s, 16)) == int(val_s, 16), "stub duo slot %s == %s" % (va_s, val_s))
        check(sec_of(int(val_s, 16)) == ".text", "stub duo slot %s domain .text" % va_s)
    for base_s, row in PIN_SLOT_ROWS.items():
        b = int(base_s, 16)
        for k, val_s in enumerate(row):
            check(r32(b + 4 * k) == int(val_s, 16),
                  "slot row %s [%d] == %s" % (base_s, k, val_s))
    b0 = int("0x6f9638f8", 16)
    b1 = int("0x6f963940", 16)
    b2 = int("0x6f963988", 16)
    check(b1 - b0 == PIN_SLOT_STRIDE and b2 - b1 == PIN_SLOT_STRIDE,
          "0x6f165800 three slot-row bases stride 0x48")

    # --- E8 站窗 before/after 逐位 join＋宿主候选体walk复核 ---
    for key, rec in PIN_STATIONS.items():
        site_s, tgt_s = key.split("->")
        site = int(site_s, 16)
        rows = []
        for back in range(12, 0, -1):
            va0 = site - back
            try:
                rr = []
                va = va0
                while va < site:
                    b = rb(va, 16)
                    ins = next(md.disasm(b, va))
                    rr.append((ins.address - va0, ins.bytes.hex(), ins.mnemonic, ins.op_str))
                    va += ins.size
                if va == site:
                    rows = rr
                    break
            except StopIteration:
                continue
        check(NL.join("%x|%s|%s|%s" % r for r in rows) == rec["before"],
              "station %s before join" % site_s)
        after_ins = []
        _va = site + 5
        while len(after_ins) < 7:
            _b = rb(_va, 16)
            _ins = next(md.disasm(_b, _va))
            after_ins.append(_ins)
            _va += _ins.size
        check(NL.join("%x|%s|%s|%s" % (r.address - site, r.bytes.hex(), r.mnemonic,
                                       r.op_str) for r in after_ins) == rec["after"],
              "station %s after join" % site_s)
        hc = rec["host_cand"]
        if hc:
            hv = int(hc, 16)
            hend, hkind = None, None
            va = hv
            while va - hv < 20000:
                b = rb(va, 16)
                if not b or b[0] == 0xCC:
                    hend, hkind = va, "cc_wall"
                    break
                ins = next(md.disasm(b, va))
                nxt = va + ins.size
                if ins.mnemonic == "ret" and rb(nxt, 1) == b"\xcc":
                    hend, hkind = nxt, "ret%s_cc" % ins.op_str
                    break
                va = nxt
            check(hkind == rec["host_kind"] and hend == int(rec["host_end"], 16),
                  "station %s host candidate %s body-walk form %s" % (site_s, hc, hkind))

    # --- IAT 槽名＋ws2_32 本机导出表序号名 join ---
    slots = {}
    drva = struct.unpack_from("<I", data,
        struct.unpack_from("<I", data, 0x3C)[0] + 0x18 + 0x60 + 8)[0]
    while True:
        d = rb(base + drva, 20)
        if len(d) < 20 or d[:12] == b"\0" * 12:
            break
        oft, _ts, _fc, name_rva, ft = struct.unpack("<IIIII", d)
        dllb = rb(base + name_rva, 48)
        dll = dllb[:dllb.find(b"\0")].decode("ascii", "replace")
        if oft == 0:
            oft = ft
        k = 0
        while True:
            v = r32(base + oft + 4 * k)
            if not v:
                break
            if v & 0x80000000:
                nm = "#%d" % (v & 0xffff)
            else:
                sb = rb(base + v + 2, 64)
                nm = sb[:sb.find(b"\0")].decode("ascii", "replace")
            slots["0x%08x" % (base + ft + 4 * k)] = "%s!%s" % (dll, nm)
            k += 1
        drva += 20
    for va, nm in PIN_IAT_NEW.items():
        check(slots.get(va) == nm, "IAT %s == %s" % (va, nm))
    for va, nm in PIN_IAT_KNOWN.items():
        check(slots.get(va) == nm, "IAT %s == %s（R266 join）" % (va, nm))
    wnames = ws2_32_ordinal_names()
    for o, nm in PIN_W32.items():
        check(wnames.get(o) == nm, "ws2_32 %s == %s" % (o, wnames.get(o)))

    # --- 委托靶 0x6f162d00 extent（登记不展开） ---
    d0s, d0e = int(PIN_2D00["start"], 16), int(PIN_2D00["end"], 16)
    sha_d, n_d, i_d = body_pin(d0s, d0e)
    check(n_d == PIN_2D00["size"] and sha_d == PIN_2D00["sha256"] and i_d == PIN_2D00["insns"],
          "c2d00 extent 361B/127")
    check(PIN_2D00["form"] == "ret8_cc", "c2d00 form")
    check(rb(d0s, 8).hex() == PIN_2D00["head8"], "c2d00 head8")
    check(rb(d0s - PIN_2D00["pre_cc_n"] - 3, 3).hex() == PIN_2D00["prev_tail3"],
          "c2d00 prev tail3 c21400（cc 墙前一体尾）")
    check(rb(d0s - PIN_2D00["pre_cc_n"], PIN_2D00["pre_cc_n"]) == b"\xcc" * PIN_2D00["pre_cc_n"],
          "c2d00 pre cc 5")
    check(cc_run(d0e) == PIN_2D00["post_cc_n"], "c2d00 post cc 7")
    check(rb(d0e + PIN_2D00["post_cc_n"], 8).hex() == PIN_2D00["next_head8"], "c2d00 next head8")

    allpass = all(CHECKS)
    A("RENDER-BAND4-EV R268 probe: next-body band four own-body SEQ + census + slot rows + R266/R263 joins")
    A("")
    A("**主面①＝0x6f165800 own-body 全 SEQ（[0x6f165800,0x6f1658ae) 174B/77 条 ret8_cc sha 9cfc2ef9…）")
    A("＝thiscall 双参（ecx=esi=this·[ebp+8]=arg1·[ebp+0xc]=arg2）＝**临界区保护 send 面**＝帧"
      " 55/8bec/51/56/8bf1/57→lea edi,[esi+0x44]→push edi→call [0x6f94e280]=")
    A("KERNEL32!EnterCriticalSection→门 mov ecx,[esi+4]/cmp -1/jne 0x6f165829（[esi+4]==-1 fall-through→"
      "LeaveCS+快速退 pop edi/esi·mov esp,ebp 复位形 epilogue·ret 8）→主臂 [esi+0x70] 非负计数门")
    A("（mov eax,[esi+0x70]/cmovle eax,edx/setne dl/[ebp-4]=dl 旗）→**WS2_32!#19 send 4 栈参"
      "（push edx(flags=0)/ebx(len=[ebp+0xc])/[ebp+8](buf)/ecx(sock=[esi+4] 未再装载)）→call"
      " [0x6f94e944]**→cmp -1/je 0x6f165863 错误臂＝")
    A("call [0x6f94e968]＝**WS2_32!#111 WSAGetLastError**（本机系统 ws2_32.dll 导出表解析）→cmp 0x2733"
      "（＝WSAEWOULDBLOCK 10035）/je 0x6f165887 完成路径→非 WOULDBLOCK→[esi] 对象/thiscall→")
    A("call [eax+0x24]（vt 槽·错误路径）＝部分发送路径：cmp ecx,ebx/jge 0x6f165877 全发送→LeaveCS+ret；"
      "未发完 [ebp+8]+=ecx·ebx-=ecx→call 0x6f162d00（e86dd4ffff·**本窗新登记 extent"
      " [0x6f162d00,0x6f162e69) 361B/127 条 ret8_cc sha 0c862e12…＝登记不展开**）→尾门")
    A("cmp [ebp-4],0/jne 0x6f165877＋test eax/je 0x6f165877→mov edx,[esi]/push eax→call [edx+0x3c]"
      "（vt 槽·完成通知臂）→LeaveCS（0x6f165878 同槽 0x6f94e284）→ret 8＝机械解·虚槽语义不猜。")
    A("**边界＝pre cc 墙 15B（prev tail3 c20800＝R266 主面 ret 8）＋post cc 2B→次体候选 0x6f1658b0"
      "（head8 558bec8b4514538b＝55/8bec 序言·登记不展开）**＝extent 四重钉（size/insns/form/sha）。")
    A("**census＝E8 恰 2 站 {0x6f15ab55/0x6f15afec·站窗 before/after 逐位 join·宿主候选启发式"
      " {0x6f15aac3 ret0x20_cc/0x6f15af93 ret0x1c_cc}非定谳}＋E9 0＋dw 3＝{0x6f9638fc/0x6f963944/"
      "0x6f96398c} 全 .rdata**＝三槽步进恒 0x48·每槽前后 5 槽行 {0x6f161e30,0x6f165800,0x6f165b80,"
      "0x6f165c50,0x6f165bc0} 三表全等（表形域窗沿留·另刀）。")
    A("**主面②＝stub 三件 own-body＝0x6f165b70/0x6f165bb0 各 [s,s+3) 3B/1 条 {c20400 ret 4} 同 sha"
      " e598d0c3…＋0x6f165c40 [0x6f165c40,0x6f165c45) 5B/2 条 {33c0 xor eax,eax；c20400 ret 4} sha"
      " 5fed5afb…**＝R263 TWINPAIR pack_band extent/size/insns/form/sha 逐件 live join")
    A("＋边界 cc 链复验（b50 尾 c20400+cc10→b70→cc13→b80；b80 尾 c20400+cc11→bb0→cc13→bc0；"
      "c30 尾 c20400+cc13→c40→cc11→c50）＝**家族带边界机械钉逐位恒等**。")
    A("**stub census＝E8/E9 全零＋dw 各 2 槽＝{0x6f9637b4=0x6f165b70/0x6f9637b8=0x6f165c40/"
      "0x6f9637bc=0x6f165bb0 新表组（三连槽·序 b70/c40/bb0）}＋{0x6f9637f4/f8/fc＝R266 槽窗既钉"
      "逐位 join}＝双表间接通道（与 0x6f1657a0 同域 .rdata）＝运行期虚调/注册通道未证（他机沿留）。")
    A("**IAT 槽谱＝0x6f94e944=WS2_32!#19 send／0x6f94e968=WS2_32!#111 WSAGetLastError（import_slots"
      " 机读＋本机系统 ws2_32.dll 导出表序号名解析·辅助定性·R265 先例）＋0x6f94e280/0x6f94e284="
      "KERNEL32 Enter/LeaveCriticalSection（R266 join）**；ws2_32 序号名 join #1 accept/#3"
      " closesocket/#6 getsockname/#17 recvfrom＝R265 既钉逐点恒等。")
    A("**join＝R266 PIN_MAIN live 复验四重恒等（81B/31 条 sha 06aab8db…＋尾 ret8 c20800＋post cc15"
      "==本面 pre 墙＋next head8==本面 head8）＋R263 band 链 b50..c50 逐件 live 复验＋R266 槽窗 16 槽读回"
      "恒等**。")
    A("**沿留移交（R269 起·按需域窗）＝①.rdata 函数指针表形域窗（本窗新钉三表 5 槽行×3＋stub 双表组"
      "并入 R265/R266 ①清单·表头/RTTI/类名承原样·另刀）＝②0x6f162d00 own-body 逐句（361B/127 条"
      " extent 本窗已钉）＝③次体候选 0x6f1658b0（head8 本窗已钉·登记不展开）＝④E8 两站宿主域窗"
      " {0x6f15ab55/0x6f15afec·宿主候选启发式}＝⑤R266 清单①②④＋R265 清单③④⑤承原样＝"
      "**R266 沿留移交③就此闭合（次体候选带四件 own-body 全 SEQ＋census＋槽谱＋边界链落档不落码）**"
      "·本刀落库即收班不自任接续〔落库即补位制〕。")
    text = NL.join(OUT) + NL

    if args.write:
        io.open(SUMMARY, "wb").write(text.encode("utf-8"))
        h = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("wrote summary sha256 %s (%d B)" % (h, len(text.encode("utf-8"))))
    else:
        h1 = hashlib.sha256(text.encode("utf-8")).hexdigest()
        h2 = hashlib.sha256(io.open(SUMMARY, "rb").read()).hexdigest()
        print("summary sha %s vs file %s" % (h1, h2))
        if h1 != h2:
            FAILS.append("summary file sha mismatch")

    print("checks: %d, fails: %d" % (len(CHECKS), len(FAILS)))
    if FAILS:
        for f in FAILS:
            print("FAIL:", f)
        sys.exit(1)
    print("SELF-CHECK ALL PASS (%d/%d)" % (len(CHECKS), len(CHECKS)))


if __name__ == "__main__":
    main()
