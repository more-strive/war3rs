#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0279j 主探针（AUDIO-EV10 纯取证窗 2026-12-12，音频台账轮 28）：音频线沿留两件小取证
（e0279.md 增补㉑③/消费注记十二④ 沿留①② 收口）。
  S0 身份（Game.dll/War3.exe/Storm.dll 哈希门；Storm.dll 基准＝E-0058 STORM_SHA 同值）；
  S1 ①链节 Game.dll 侧（零桥字节）：查询名门 0x6f76a442 哈希门∧0x6f76a44f/452 Ordinal_509 名门
     （EV9 QUERY_PINS 折叠相关站重钉）＋GetOrCreate 0x6f76979c 哈希站（插入侧同 import join）＋
     thunk 原字节（0x6f120682=ff25b4e6946f jmp[0x6f94e6b4]；0x6f120694=ff25c0e6946f jmp[0x6f94e6c0]
     ＝E-0275/E-0221 记录重钉）＋Game.dll 导入表机械走链（OriginalFirstThunk 序数→FirstThunk IAT
     槽 VA：#509→0x6f94e6b4/#590→0x6f94e6c0/#401→0x6f94e678/#403→0x6f94e5c8/#507→0x6f94e6b8，
     Storm 导入 113 项）；
  S2 Storm.dll 侧（零桥字节）：导出表（ord_base=101/nfuncs=814；#508→0x1503a640/#509→0x1503a680/
     #590→0x1503aad0＝E-0058 TARGETS/E-0221 事实④ 重钉）＋导入表（MSVCR120!_strnicmp 槽
     0x150412c0＝E-0058 记录重钉）＋#509 体钉（双非空断言 tag 0x57→0x1501d770＋call
     [0x150412c0]＝MSVCR120!_strnicmp＋ret 0xc＝折叠定谳）＋#590 normalize 体钉（0x3ff 截停/
     a-z-0x20/'/' cmove '\\'＝E-0221 同站）＋哈希核 0x1503ba80 头钉（esi=0x9e3779b9＋0xaaaaaaab
     ÷12；位精确转录沿留归 E-0221 域）；
  S3 ①模型向量（EV9 Sim 忠实转录参数化：哈希模式 raw/norm-fold×名门 exact/fold）：V6 复现＝正确
     性门（raw+exact 注册语义）＋W1 甲·大小写直对两读法并录（引擎 norm+fold＝hit／注册 raw+exact
     ＝miss）＋W2 乙·反向＋W3 丙·斜杠归一双门交互（哈希门折叠而名门不折叠斜杠＝双世界 miss）＋
     W4 丁·V10 折叠读法复核（引擎读法哈希门拒／注册读法名门拒＝双读法 miss 维持）＋W5 戊·仅修
     名门不足（raw 哈希+fold 名门＝哈希门仍拒＝消费依赖登记）；
  S4 ②SplatData.slk 141 行 Name 列唯一性逐行核验（零桥语料扫描：E-0130 effective 源重钉
     War3x.mpq/58314B/81129f05…＋Sound 列在档分布复核 {NULL:114,AWBS:13,AWST:13,INIT:1}＋Name
     exact/upper-fold/normalize-fold 三读法重计数＋字符普查＋带音 27 行全列表钉＋fnv 全表无重值）。
钉值纪律：期望值机械摘自在档摘要/记录/复现计算并落钉（班前 .local/audio-ev10/ 探索脚本先取得
字节事实再落钉）；零 REA job、零 unicorn、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
用法：python -I probe_e0279j_audio_ev10.py [--write]
摘要：evidence/summaries/e0279j-audio-ev10.txt（--write；自检全过才写；无时间戳/无环境值，双跑同 sha256）。
"""
import hashlib
import json
import os
import re
import struct
import sys
from collections import Counter

sys.stdout.reconfigure(encoding="utf-8", newline="\n")
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, HERE)
from probe_ui_audio_render_tail_static import Image, DIGEST, DLL  # noqa: E402
import e0279c_static_common as S  # noqa: E402
import capstone  # noqa: E402
from parse_e0033_imports import Pe  # noqa: E402
from probe_e0130_mpq_effective import Arch  # noqa: E402
from probe_e0279b_sndx_deathchain import slk_rows, unq  # noqa: E402

WRITE = "--write" in sys.argv
SUMM = os.path.join(ROOT, "evidence", "summaries", "e0279j-audio-ev10.txt")
GAME_DIR = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone")
STORM = os.path.join(GAME_DIR, "Storm.dll")
WAR3_EXE = os.path.join(GAME_DIR, "War3.exe")
STORM_SHA = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb"  # E-0058
WAR3_EXE_SHA = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2"
SLK_SHA = "81129f0561581068742af79868cf19b5c2e8e45eb581b5ba926dbb3c7f02823d"     # E-0130 effective
SLK_SIZE = 58314
QUERY = 0x6F76A410           # 查询体（EV9 QUERY_PINS 同组）
GET_OR_CREATE = 0x6F769790   # GetOrCreate（EV9 同组）
ORD_509_THUNK = 0x6F120682   # Storm!509 thunk（E-0275）
ORD_590_THUNK = 0x6F120694   # Storm!590 thunk（E-0221 事实④）
# 查询体折叠相关站（EV9 QUERY_PINS 子集重钉）
QUERY_FOLD_PINS = [
    (0x6F76A428, "call", "0x6f120694"), (0x6F76A442, "cmp", "[esi+8],edi"),
    (0x6F76A44F, "push", "[esi+0x1c]"), (0x6F76A452, "call", "0x6f120682"),
]
# GetOrCreate 哈希站＋哈希存储站（EV9 GET_OR_CREATE_PINS 子集）
GOC_HASH_PINS = [
    (0x6F76979C, "call", "0x6f120694"), (0x6F7697B3, "mov", "[edi+8],esi"),
]
# Storm.dll #509 体站（本窗新钉；0x1501d770＝E-0058 断言处理器序号 465 同值）
STORM_509_PINS = [
    (0x1503A684, "mov", "esi, dword ptr [ebp + 8]"), (0x1503A68C, "mov", "edi, dword ptr [ebp + 0xc]"),
    (0x1503A697, "test", "ecx, edx"), (0x1503A699, "jne", "0x1503a6ac"),
    (0x1503A69B, "push", "0x57"), (0x1503A69D, "call", "0x1501d770"),
    (0x1503A6AC, "push", "dword ptr [ebp + 0x10]"), (0x1503A6AF, "push", "edi"),
    (0x1503A6B0, "push", "esi"), (0x1503A6B1, "call", "dword ptr [0x150412c0]"),
    (0x1503A6B7, "add", "esp, 0xc"), (0x1503A6BD, "ret", "0xc"),
]
# Storm.dll #590 normalize 体站（E-0221 事实④ 同站重钉）
STORM_590_PINS = [
    (0x1503AAD3, "sub", "esp, 0x404"), (0x1503AAE3, "mov", "edx, dword ptr [ebp + 8]"),
    (0x1503AAF8, "lea", "ebx, [esi + 0x5c]"), (0x1503AB03, "cmp", "esi, 0x3ff"),
    (0x1503AB09, "jae", "0x1503ab29"), (0x1503AB0B, "lea", "ecx, [eax - 0x61]"),
    (0x1503AB0E, "cmp", "ecx, 0x19"), (0x1503AB11, "ja", "0x1503ab18"),
    (0x1503AB13, "sub", "eax, 0x20"), (0x1503AB18, "cmp", "eax, 0x2f"),
    (0x1503AB1B, "cmove", "eax, ebx"), (0x1503AB1E, "mov", "byte ptr [edi], al"),
    (0x1503AB2E, "mov", "byte ptr [edi], 0"), (0x1503AB31, "lea", "ecx, [ebp - 0x404]"),
    (0x1503AB37, "call", "0x1503ba80"), (0x1503AB4B, "ret", "4"),
]
# 哈希核头站（E-0221 事实④：esi=0x9e3779b9 初值＋0xaaaaaaab÷12 块计数；位精确转录沿留归 E-0221 域）
CORE_PINS = [
    (0x1503BA97, "mov", "esi, 0x9e3779b9"), (0x1503BAA2, "cmp", "eax, 0xc"),
    (0x1503BAA5, "jb", "0x1503bb9d"), (0x1503BAAB, "mov", "eax, 0xaaaaaaab"),
    (0x1503BAB0, "mul", "ecx"), (0x1503BAB2, "shr", "edx, 3"),
]
# 带音 27 行（行序, Name, Sound）＝S4 语料扫描钉（.local 探索②实测）
AUDIO27 = [
    (0, "INIT", "INIT"), (115, "WSL0", "AWBS"), (116, "WSL1", "AWBS"), (117, "WSS0", "AWST"),
    (118, "WSS1", "AWST"), (119, "WHL0", "AWBS"), (120, "WHL1", "AWBS"), (121, "WHS0", "AWST"),
    (122, "WHS1", "AWST"), (123, "WOL0", "AWBS"), (124, "WOL1", "AWBS"), (125, "WOS0", "AWST"),
    (126, "WOS1", "AWST"), (127, "WEL0", "AWBS"), (128, "WEL1", "AWBS"), (129, "WES0", "AWST"),
    (130, "WES1", "AWST"), (131, "WUL0", "AWBS"), (132, "WUL1", "AWBS"), (133, "WUS0", "AWST"),
    (134, "WUS1", "AWST"), (135, "WDL0", "AWBS"), (136, "WDL1", "AWBS"), (137, "WDS0", "AWST"),
    (138, "WDS1", "AWST"), (139, "WSX0", "AWBS"), (140, "WSX1", "AWST"),
]

out = []
CHECKS = []


def w(s=""):
    out.append(s)


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond)))
    if not cond:
        print("FAIL: %s %s" % (name, str(detail)[:500]))


def fnv(s):
    """注册键哈希（e0279d bench fnv 机械转录＝#590 替身；增补⑰⑥＝(h^byte)×0x01000193）。"""
    h = 0x811C9DC5
    for ch in s.encode("latin-1"):
        h = ((h ^ ch) * 0x01000193) & 0xFFFFFFFF
    return h


def norm(s):
    """Storm!590 normalize 形（E-0221 事实④：a-z→大写 sub 0x20、'/'→'\\' cmove；0x3ff 截停对
    本窗短名向量不影响）。"""
    return s.upper().replace("/", "\\")


def storm_dis(pe, va, n):
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    o = pe.off(va - pe.image_base)
    rows = []
    for ins in md.disasm(pe.data[o:o + n * 16], va):
        rows.append((ins.address, ins.mnemonic, ins.op_str, ins.bytes.hex()))
        if len(rows) >= n:
            break
    return rows


def storm_pins(pe, entry, rows, span=0x90):
    d = storm_dis(pe, entry, 80)
    return all(S.find(d, a, m, o) for a, m, o in rows)


def walk_imports(pe):
    """导入表机械走链：[(dll, {slot_va: ordinal_or_name})]；序数导入保留 #N 形。"""
    irva, _sz = pe.dir(1)
    io = pe.off(irva)
    out_t = []
    while True:
        oft, _tds, _fwd, name_rva, iat = struct.unpack_from("<IIIII", pe.data, io)
        if oft == 0 and name_rva == 0:
            break
        dll = pe.data[pe.off(name_rva):].split(b"\0")[0].decode("latin1")
        thunk_rva = oft if oft else iat
        to = pe.off(thunk_rva)
        slots = {}
        i = 0
        while True:
            v = struct.unpack_from("<I", pe.data, to + 4 * i)[0]
            if v == 0:
                break
            if v & 0x80000000:
                slots[pe.image_base + iat + 4 * i] = "#%d" % (v & 0x7FFFFFFF)
            else:
                no = pe.off(v & 0x7FFFFFFF)
                slots[pe.image_base + iat + 4 * i] = pe.data[no + 2:].split(b"\0")[0].decode("latin1")
            i += 1
        out_t.append((dll, slots))
        io += 20
    return out_t


# ---------------------------------------------------------------- S0 身份
def s0_identity(check, w):
    img = Image(DLL)
    check("s0:game-sha", hashlib.sha256(img.data).hexdigest() == DIGEST, DIGEST[:16])
    check("s0:war3exe-sha",
          hashlib.sha256(open(WAR3_EXE, "rb").read()).hexdigest() == WAR3_EXE_SHA, WAR3_EXE_SHA[:16])
    check("s0:storm-sha",
          hashlib.sha256(open(STORM, "rb").read()).hexdigest() == STORM_SHA, STORM_SHA[:16])
    w("身份：Game.dll sha256=%s／War3.exe 487622df…5e0f2（sha256sum 开窗实跑一致）；Storm.dll "
      "sha256=%s（E-0058 STORM_SHA 同值＝同一二进制连续性）。" % (DIGEST, STORM_SHA))
    return img


# ---------------------------------------------------------------- S1 Game.dll ①链节
def s1_game_chain(img, check, w):
    check("s1:query-fold-stations", S.pins(img, QUERY, QUERY_FOLD_PINS, span=0x74), "pins")
    check("s1:goc-hash-stations", S.pins(img, GET_OR_CREATE, GOC_HASH_PINS, span=0x100), "pins")
    check("s1:thunk509-bytes",
          img.data[img.off(ORD_509_THUNK):img.off(ORD_509_THUNK) + 6].hex() == "ff25b4e6946f", "bytes")
    check("s1:thunk590-bytes",
          img.data[img.off(ORD_590_THUNK):img.off(ORD_590_THUNK) + 6].hex() == "ff25c0e6946f", "bytes")
    imp = walk_imports(Pe(DLL))
    storm = dict(imp)["Storm.dll"]
    inv = {v: k for k, v in storm.items()}
    check("s1:storm-imports", len(storm) == 113, len(storm))
    check("s1:slot509", inv.get("#509") == 0x6F94E6B4, hex(inv.get("#509", -1)))
    check("s1:slot590", inv.get("#590") == 0x6F94E6C0, hex(inv.get("#590", -1)))
    check("s1:slots-join", inv.get("#401") == 0x6F94E678 and inv.get("#403") == 0x6F94E5C8 and
          inv.get("#507") == 0x6F94E6B8,
          "%s %s %s" % (hex(inv.get("#401", -1)), hex(inv.get("#403", -1)), hex(inv.get("#507", -1))))
    w("①链节 Game.dll 侧（零桥字节）：查询体 FUN_6f76a410 名门站重钉（0x6f76a442 节点+8==哈希门∧"
      "0x6f76a44f push [esi+0x1c]/0x6f76a452 CALL 0x6f120682 名门＝EV9 QUERY_PINS 折叠相关站同值）；"
      "GetOrCreate 0x6f76979c CALL 0x6f120694（哈希先行）＋0x6f7697b3 [节点+8]:=哈希（插入侧同 "
      "import join）；thunk 原字节 0x6f120682=ff 25 b4 e6 94 6f（jmp [0x6f94e6b4]＝E-0275 记录）/"
      "0x6f120694=ff 25 c0 e6 94 6f（jmp [0x6f94e6c0]＝E-0221 事实④ 记录）；Game.dll 导入表机械走链"
      "（本窗新走）：Storm.dll 导入 113 项，OriginalFirstThunk 序数→FirstThunk IAT 槽 VA＝"
      "#509→0x6f94e6b4／#590→0x6f94e6c0（#401→0x6f94e678/#403→0x6f94e5c8/#507→0x6f94e6b8 顺带 "
      "join）——SplatKeys 双门两 import 槽位机械闭合。")


# ---------------------------------------------------------------- S2 Storm.dll 侧
def s2_storm(check, w):
    pe = Pe(STORM)
    erva, _esz = pe.dir(0)
    eo = pe.off(erva)
    ord_base, nfuncs = struct.unpack_from("<II", pe.data, eo + 16)
    af_rva = struct.unpack_from("<I", pe.data, eo + 28)[0]
    afo = pe.off(af_rva)
    eats = {o: pe.image_base + struct.unpack_from("<I", pe.data, afo + 4 * (o - ord_base))[0]
            for o in (508, 509, 590)}
    check("s2:export-hdr", ord_base == 101 and nfuncs == 814, "%d %d" % (ord_base, nfuncs))
    check("s2:eats", eats == {508: 0x1503A640, 509: 0x1503A680, 590: 0x1503AAD0},
          str({k: hex(v) for k, v in eats.items()}))
    imp = dict(walk_imports(pe))
    msvcrt = imp.get("MSVCR120.dll", {})
    check("s2:strnicmp-slot", msvcrt.get(0x150412C0) == "_strnicmp",
          str(msvcrt.get(0x150412C0)))
    check("s2:509-body", storm_pins(pe, eats[509], STORM_509_PINS), "pins")
    check("s2:590-body", storm_pins(pe, eats[590], STORM_590_PINS), "pins")
    check("s2:core-head", storm_pins(pe, 0x1503BA80, CORE_PINS), "pins")
    w("②链节 Storm.dll 侧（零桥字节）：导出表 ord_base=101/nfuncs=814，#508→0x1503a640/#509→"
      "0x1503a680（E-0058 TARGETS 同值）/#590→0x1503aad0（E-0221 事实④/E-0033 同值）；导入表 "
      "MSVCR120.dll!_strnicmp 槽＝0x150412c0（E-0058 记录同值）。**Storm!509 体＝双非空断言"
      "（test ecx,edx/jne 越→push 0x57 CALL 0x1501d770 断言处理器＝E-0058 序号 465 同值）→"
      "push [ebp+0x10]/edi/esi→CALL dword ptr [0x150412c0]＝MSVCR120!_strnicmp→ret 0xc**"
      "——Ordinal_509 折叠定谳＝CRT _strnicmp 大小写不敏感比较（E-0058 终裁新鲜复验）。"
      "Storm!590 normalize 体＝0x3ff 截停（cmp esi,0x3ff jae）＋a-z→大写（lea ecx,[eax-0x61]/"
      "cmp 0x19/sub eax,0x20）＋'/'→'\\'（cmp 0x2f cmove eax,ebx〔ebx=esi+0x5c〕）＋NUL 收尾→"
      "CALL 0x1503ba80（ECX=缓冲）＝E-0221 事实④ 同站重钉；哈希核头＝esi=0x9e3779b9 初值＋"
      "cmp eax,0xc jb 慢路＋0xaaaaaaab÷12 块计数（Jenkins 族；**位精确转录沿留归 E-0221 域**）。")


# ---------------------------------------------------------------- S3 模型向量
class Node:
    __slots__ = ("name", "hash", "next", "serial", "record")

    def __init__(self, name, hfun, serial):
        self.name = name
        self.hash = hfun(name)
        self.next = None
        self.serial = serial
        self.record = None


class Bucket:
    def __init__(self):
        self.head = None

    def insert_head(self, n):
        n.next = self.head
        self.head = n

    def walk(self):
        n = self.head
        while n is not None:
            yield n
            n = n.next


class Sim:
    """TSHashTable<CSplatKeys> 行为面（EV9 Sim 忠实转录参数化）：hmode raw/norm（norm＝normalize
    前置折叠＋fnv 替身常数＝折叠性质忠实、数值非引擎真值）；ngate exact/fold（fold＝Ordinal_509
    strnicmp 语义 upper 等值）。缺省 raw+exact＝注册语义（E-0279 模型）；引擎读法＝norm+fold
    （E-0221 哈希门 normalize 折叠＋E-0058 名门 strnicmp 折叠）。"""

    def __init__(self, hmode="raw", ngate="exact"):
        self.hfun = (lambda s: fnv(norm(s))) if hmode == "norm" else fnv
        self.eq = (lambda a, b: a.upper() == b.upper()) if ngate == "fold" else (lambda a, b: a == b)
        self.mask = -1
        self.buckets = None
        self.cache = 0
        self.grow_log = []
        self.nodes = []
        self._serial = 0

    def _new_node(self, name):
        self._serial += 1
        nd = Node(name, self.hfun, self._serial)
        self.nodes.append(nd)
        return nd

    def lazy(self):
        self.buckets = [Bucket() for _ in range(4)]
        self.mask = 3

    def probe(self, idx):
        if self.mask >= 0x1FFF:
            return False
        self.cache = 0 if self.cache < 4 else self.cache - 3
        grew = False
        for _ in self.buckets[idx].walk():
            self.cache += 1
            if self.cache > 13:
                grew = True
                break
        if grew:
            self.cache = 0
            self.grow(self.mask * 2 + 2)
        return grew

    def grow(self, new_count):
        local = []
        for b in self.buckets:
            n = b.head
            while n is not None:
                local.append(n)
                n = n.next
        self.buckets = [Bucket() for _ in range(new_count)]
        self.mask = new_count - 1
        self.grow_log.append(new_count)
        for n in local:
            idx = n.hash & self.mask
            if self.buckets[idx].head is None:
                self.buckets[idx].head = n
            else:
                p = self.buckets[idx].head
                while p.next is not None:
                    p = p.next
                p.next = n

    def get_or_create(self, name):
        if self.mask == -1:
            self.lazy()
        idx = self.hfun(name) & self.mask
        if self.probe(idx):
            idx = self.hfun(name) & self.mask
        nd = self._new_node(name)
        self.buckets[idx].insert_head(nd)
        return nd

    def query(self, name, ngate=None):
        if self.mask == -1:
            return None
        eq = self.eq if ngate is None else (
            (lambda a, b: a.upper() == b.upper()) if ngate == "fold" else (lambda a, b: a == b))
        h = self.hfun(name)
        for n in self.buckets[h & self.mask].walk():
            if n.hash == h and eq(n.name, name):
                return n
        return None

    def chain_names(self, idx):
        if self.buckets is None or not (0 <= idx < len(self.buckets)):
            return None
        return [n.name for n in self.buckets[idx].walk()]


class XS:
    def __init__(self, seed):
        self.x = seed & 0xFFFFFFFF or 1

    def next(self):
        x = self.x
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        self.x = x
        return x


def collision_pair():
    rng = XS(0x0279)
    seen = {}
    i = 0
    while True:
        nm = "".join("abcdefghijklmnopqrstuvwxyz0123456789"[rng.next() & 31] for _ in range(8))
        h = fnv(nm)
        if h in seen:
            return seen[h], nm, h, i
        seen[h] = nm
        i += 1


def v2_replay():
    s = Sim()
    s.get_or_create("WSL0")
    s = Sim()
    s.get_or_create("ZZZZ")
    s.get_or_create("N0000")
    return s


def s3_model(check, w):
    # 正确性门甲：fnv 连续性钉（增补⑰⑥ 在档钉＋本窗新钉）
    check("s3:fnv-archive", fnv("WSL0") == 0x130A399B and fnv("ZZZZ") == 0xE6EAC4A5,
          "%08x %08x" % (fnv("WSL0"), fnv("ZZZZ")))
    check("s3:fnv-case", fnv("N0000") == 0x1735D401 and fnv("n0000") == 0x5B5AD9E1 and
          fnv("N0000") != fnv("n0000") and fnv(norm("n0000")) == fnv("N0000") and
          fnv("N0000") & 3 == 1 and fnv("n0000") & 3 == 1,
          "%08x %08x" % (fnv("N0000"), fnv("n0000")))
    check("s3:fnv-slash", fnv("AB/CD") == 0xA3CCC3D0 and fnv("AB\\CD") == 0x80BC1895 and
          fnv("AB/CD") & 3 == 0 and fnv("AB\\CD") & 3 == 1,
          "%08x %08x" % (fnv("AB/CD"), fnv("AB\\CD")))
    pa, pb, ph, pi = collision_pair()
    check("s3:v10-pair", pa == "u3ti12v2" and pb == "kgnaubwe" and ph == 1764961533 and pi == 32132,
          "%s %s %d@%d" % (pa, pb, ph, pi))
    w("模型正确性门甲（fnv 连续性）：增补⑰⑥ 在档钉复现（WSL0=0x130a399b/ZZZZ=0xe6eac4a5）；本窗新钉"
      "N0000=0x1735d401／n0000=0x5b5ad9e1（raw 异哈希、&3 同桶 1）／AB/CD=0xa3ccc3d0（&3=0）／"
      "AB\\CD=0x80bc1895（&3=1）；norm 折叠读法 fnv(normalize(\"n0000\"))==fnv(\"N0000\") 同值；"
      "V10 碰撞对确定性复 derive 同值（'u3ti12v2','kgnaubwe',1764961533@32132）。")
    # 正确性门乙：V6 复现（注册语义 raw+exact＝EV9 摘要 L17 验收向量）
    s = v2_replay()
    n3 = s.get_or_create("N0000")
    check("s3:v6-nodes", len(s.nodes) == 3 and s.cache == 2 and s.mask == 3 and s.grow_log == [],
          "%d %d %d" % (len(s.nodes), s.cache, s.mask))
    check("s3:v6-chain", [n.serial for n in s.buckets[1].walk()] == [3, 2, 1] and
          s.chain_names(1) == ["N0000", "N0000", "ZZZZ"], str(s.chain_names(1)))
    check("s3:v6-query", s.query("N0000") is n3 and s.query("ZZZZ").serial == 1,
          str(s.query("N0000").serial))
    w("模型正确性门乙（V6 复现＝注册语义 raw+exact）：v2 态续调 GetOrCreate(\"N0000\")＝节点 3/\
cache 2/mask 3 零扩容/桶 1 链 [N0000#3,N0000#2,ZZZZ#1]/query 取链头最新 #3、ZZZZ=#1——与 EV9 \
摘要 L17 验收向量逐值对合＝Sim 保真。")
    # W1 甲·大小写直对两读法并录
    eng = Sim(hmode="norm", ngate="fold")
    n1 = eng.get_or_create("N0000")
    check("s3:w1-engine-hit", eng.query("n0000") is n1 and n1.hash == fnv("N0000"),
          "norm+fold 引擎读法＝hit")
    reg = v2_replay()
    check("s3:w1-reg-miss", reg.query("n0000") is None, "raw+exact 注册读法＝miss")
    w("W1 甲·大小写直对（本窗核心区分向量，两读法并录）：插入 \"N0000\" 后查询 \"n0000\"——\
**引擎读法（哈希门 normalize 折叠＝E-0221＋名门 strnicmp 折叠＝E-0058）＝命中 #1**；注册读法\
（raw fnv＋精确名门＝E-0279 注册模型/现行产品）＝miss（哈希 0x5b5ad9e1≠0x1735d401 哈希门拒；\
两哈希 &3 同桶 1＝查询走查同桶但节点哈希不等）。W1 即「引擎折叠 vs 产品精确」区分验收向量。")
    # W2 乙·反向对称
    eng2 = Sim(hmode="norm", ngate="fold")
    m1 = eng2.get_or_create("n0000")
    check("s3:w2-engine-hit", eng2.query("N0000") is m1, "反向 hit")
    reg2 = Sim()
    reg2.get_or_create("n0000")
    check("s3:w2-reg-miss", reg2.query("N0000") is None, "反向 miss")
    w("W2 乙·反向对称（插入 \"n0000\" 查询 \"N0000\"）：引擎读法＝命中（normalize 使哈希同值、\
strnicmp 对称折叠）；注册读法＝miss（fnv(\"N0000\")=0x1735d401≠节点哈希 0x5b5ad9e1）。")
    # W3 丙·斜杠归一双门交互
    eng3 = Sim(hmode="norm", ngate="fold")
    k1 = eng3.get_or_create("AB/CD")
    check("s3:w3-hash-pass", k1.hash == fnv("AB\\CD") == fnv(norm("AB/CD")),
          "%08x" % k1.hash)
    check("s3:w3-engine-miss", eng3.query("AB\\CD") is None and eng3.query("AB/CD") is k1,
          "名门拒斜杠变体")
    reg3 = Sim()
    reg3.get_or_create("AB/CD")
    check("s3:w3-reg-miss", reg3.query("AB\\CD") is None, "注册读法亦 miss")
    w("W3 丙·斜杠归一双门交互（不可达向量）：插入 \"AB/CD\" 查询 \"AB\\CD\"——引擎读法哈希门过\
（normalize 折叠使 0x80bc1895 同值同桶）而**名门拒（strnicmp 折叠大小写但不折叠斜杠，'/'≠'\\'）\
＝miss**；注册读法＝miss（raw 哈希 0xa3ccc3d0≠0x80bc1895 且 &3 异桶 0/1）。双世界同 miss＝\
斜杠变体查询不可达；哈希门折叠而名门不折叠斜杠＝两门折叠域不同（大小写全链折叠、斜杠仅哈希侧）。")
    # W4 丁·V10 折叠读法复核
    eng4 = Sim(hmode="norm", ngate="fold")
    u1 = eng4.get_or_create("u3ti12v2")
    check("s3:w4-engine-miss", eng4.query("kgnaubwe") is None and
          u1.hash == fnv("U3TI12V2") == 0xB831A2BD and fnv("KGNAUBWE") == 0x3CED7BFD,
          "%08x %08x" % (u1.hash, fnv("KGNAUBWE")))
    check("s3:w4-engine-hitself", eng4.query("u3ti12v2") is u1, "同名命中")
    reg4 = Sim()
    r1 = reg4.get_or_create("u3ti12v2")
    check("s3:w4-reg", reg4.query("kgnaubwe") is None and reg4.query("u3ti12v2") is r1,
          "注册读法 V10 维持")
    w("W4 丁·V10 折叠读法复核：碰撞对 ('u3ti12v2','kgnaubwe') 双读法皆 miss——引擎读法＝**哈希门拒**\
（normalize 后 fnv(\"U3TI12V2\")=0xb831a2bd≠fnv(\"KGNAUBWE\")=0x3ced7bfd；&3 同桶 1 走查哈希不等）\
；注册读法＝哈希门过∧名门拒（EV9 V10 原样）。两读法 miss 维持＝V10 结论对折叠读法稳健；同名自查询\
双读法皆命中。")
    # W5 戊·仅修名门不足
    reg5 = Sim()  # raw 哈希＋缺省 exact
    reg5.get_or_create("N0000")
    check("s3:w5-gate-only-still-miss", reg5.query("n0000", ngate="fold") is None,
          "raw 哈希+fold 名门＝哈希门仍拒")
    w("W5 戊·仅修名门不足（消费依赖登记）：raw 哈希＋fold 名门（「仅把产品名门改折叠」假想读法）\
查询 \"n0000\" 仍＝miss——哈希门先行（0x5b5ad9e1≠0x1735d401）先拒。⇒ 产品折叠查询对齐需**哈希门\
normalize 前置＋名门 strnicmp** 两面同改，哈希门真身依赖 Storm!590 哈希核位精确转录（E-0221 沿留\
归其域窗）；E-0279 域内 fnv1＝bench #590 替身（执行台桩面在档），真实哈希值未钉＝新登记沿留。")


# ---------------------------------------------------------------- S4 语料
def s4_corpus(check, w):
    archs = [Arch(a, k, os.path.join(GAME_DIR, a))
             for a, k in (("War3.mpq", 0), ("War3x.mpq", 1), ("War3Patch.mpq", 8))]
    provider = None
    data = None
    for a in archs[::-1]:
        d, _e = a.read_file(b"Splats\\SplatData.slk")
        if d is not None:
            provider = a.label
            data = d
            break
    check("s4:provider", provider == "War3x.mpq", str(provider))
    check("s4:identity", len(data) == SLK_SIZE and
          hashlib.sha256(data).hexdigest() == SLK_SHA, "%d %s" % (len(data), SLK_SHA[:16]))
    rows = slk_rows(data)
    hdr_row = 1 if 1 in rows else 0
    hdr = {int(k): unq(v) for k, v in rows[hdr_row].items()}
    recs = []
    for y in rows:
        if y == hdr_row:
            continue
        r = rows[y]
        recs.append({n: unq(r.get(cx, "")) for cx, n in hdr.items()})
    check("s4:rows", len(recs) == 141, len(recs))
    check("s4:cols", hdr.get(1) == "Name" and hdr.get(30) == "Sound", str(hdr.get(1)))
    snd = Counter(r.get("Sound", "") for r in recs)
    check("s4:sound-col", snd == Counter({"NULL": 114, "AWBS": 13, "AWST": 13, "INIT": 1}), str(snd))
    names = [r.get("Name", "") for r in recs]
    check("s4:no-empty", sum(1 for n in names if not n) == 0, "空名零")
    check("s4:dup-exact", [k for k, v in Counter(names).items() if v > 1] == [], "exact 唯一")
    check("s4:dup-upper", [k for k, v in Counter(n.upper() for n in names).items() if v > 1] == [],
          "upper-fold 唯一")
    check("s4:dup-norm",
          [k for k, v in Counter(norm(n) for n in names).items() if v > 1] == [], "norm-fold 唯一")
    check("s4:charset", sorted(set(c for n in names for c in n)) ==
          sorted(set("01234ABCDEFHIKLMNOPRSTUWX")), "字符普查")
    check("s4:fnv-unique", len(set(fnv(n) for n in names)) == 141, "fnv 全表无重值")
    audio = [(i, r.get("Name", ""), r.get("Sound", "")) for i, r in enumerate(recs)
             if r.get("Sound", "") != "NULL"]
    check("s4:audio27", audio == AUDIO27, str(audio[:3]))
    w("②SplatData.slk 141 行 Name 列逐行核验（零桥语料扫描）：生效源＝War3x.mpq（E-0130 effective \
行同值：58314B/sha256 81129f05…2823d，覆盖序 Patch→X→war3 反向优先命中 War3x.mpq）；141 行＋列头 \
{1:Name, 30:Sound}；Sound 列 {NULL:114, AWBS:13, AWST:13, INIT:1}＝e0279.md L183/224 在档分布同值\
（连续性复核）。**Name 列唯一性定谳＝exact／upper-fold／normalize-fold 三读法重计数全零重复；零空\
名；字符普查＝纯大写+数字（01234ABCDEFHIKLMNOPRSTUWX，零小写零斜杠）→折叠读法与精确读法在真实语\
料上无差别面**；141 名 fnv 全表零重值（无意外键别名）。带音 27 行全列表钉＝INIT(INIT)＋W* 水面足迹\
族 26 行（WSL/WSS/WHL/WHS/WOL/WOS/WEL/WES/WUL/WUS/WDL/WDS/WSX 各 0/1 对→AWBS/AWST）。")


# ---------------------------------------------------------------- 摘要
def build_summary():
    w("")
    w("自检 %d/%d %s" % (len(CHECKS), len(CHECKS), "PASS" if all(ok for _n, ok in CHECKS) else "FAIL"))
    w("结论：")
    w("  ① Ordinal_509 折叠与否 SplatKeys 域单独验证＝**闭（折叠定谳）**：查询体 FUN_6f76a410 名门\
站（0x6f76a44f/452）→thunk 0x6f120682（jmp [0x6f94e6b4]）→Game.dll 导入表机械走链 Storm.dll!#509\
→体＝双非空断言（tag 0x57→0x1501d770）＋CALL [0x150412c0]＝MSVCR120!_strnicmp→ret 0xc＝**名门\
大小写不敏感折叠定谳**（E-0058 终裁新鲜复验＋本窗链节全走）；哈希侧 join＝GetOrCreate 0x6f76979c/\
查询 0x6f76a428 →thunk 0x6f120694（jmp [0x6f94e6c0]）→Storm.dll!#590→normalize 体（a-z→大写＋\
'/'→'\\'＝E-0221 同站重钉）→哈希核 0x1503ba80（esi=0x9e3779b9；位精确转录沿留归 E-0221 域）＝\
**哈希门亦折叠**。折叠行为模型向量族 W1–W5 入档：W1/W2 大小写直对两读法并录（引擎 norm+fold＝hit／\
注册 raw+exact＝miss＝区分验收向量）；W3 斜杠变体双世界 miss（哈希门折叠斜杠而名门不折叠＝两门折叠\
域不同）；W4 V10 折叠读法复核（双读法 miss 维持）；W5 仅修名门不足（哈希门 normalize 前置必需）。\
**新登记发现（勘正候选，归域窗裁定）**：E-0279 域 fnv1＝bench #590 替身（执行台桩面在档标注「fnv \
替身」），真实引擎哈希＝Storm!590 normalize＋核（E-0221 在档）→fnv1 非引擎真值转录；EV9 摘要「\
引擎键哈希」措辞与 V10「哈希门过∧名门拒」链在引擎读法下应为「哈希门拒」（miss 结论不变）——sha 锁\
摘要不改，候选登记归下一 E-0279 域窗。消费面（下一写码窗可选）：产品 query 折叠对齐＝哈希门 normalize\
前置＋名门 fold 两面同改，哈希真值依赖 Storm!590 核位精确转录（E-0221 沿留，归其域窗另刀）。")
    w("  ② SplatData.slk 141 行 Name 列唯一性＝**闭**：生效源 War3x.mpq（E-0130 effective 同值）\
141 行逐行核验＝exact/upper-fold/normalize-fold 三读法全零重复、零空名、纯大写+数字字符普查（零\
小写零斜杠→折叠读法在真实语料无差别面）、141 名 fnv 零重值；Sound 列 {NULL:114,AWBS:13,AWST:13,\
INIT:1}＝在档分布同值。真实语料同名（含折叠读法）可达性＝零：V6–V8 同名向量与 W1/W2 折叠向量的\
语料触发面＝不存在，两族向量维持为产品-引擎语义区分验收向量（不影响模型向量）。")
    w("  ③ 沿留移交：Storm!590 哈希核位精确转录（E-0221 沿留原样，归其域窗）；写方缺省支（SUCK/NULL\
节点）与同名交互未取证（原样）；同名重复/折叠引擎执行级（unicorn/真机）归 TR-HARNESS（原样）；\
fnv1「引擎键哈希」措辞勘正候选＋EV10 折叠对齐消费候选（哈希门+名门两面）归域窗裁定；GetOrAdd MRU\
链重挂低优沿留原样。")
    w("适用范围：静态字节（Game.dll/Storm.dll 零桥 capstone＋PE 导入/导出表机械走链）＋纯 Python \
忠实转录模型（V6 复现＝正确性门；W 族折叠语义＝E-0058/E-0221 链承载，数值面 fnv 替身常数非引擎\
真值）＋真实语料零桥扫描（War3x.mpq effective 源哈希重钉）。零 REA job、零 War3.exe 启动/attach、\
零运行期探针、零 unicorn/执行台、零视觉判读、零 crates/。")
    return "\n".join(out) + "\n"


# ---------------------------------------------------------------- main
def main():
    img = s0_identity(check, w)
    s1_game_chain(img, check, w)
    s2_storm(check, w)
    s3_model(check, w)
    s4_corpus(check, w)
    n_all = len(CHECKS)
    ok_all = all(ok for _n, ok in CHECKS)
    text = build_summary()
    if WRITE:
        if not ok_all:
            print("SELF-CHECK FAILED — summary not written")
            sys.exit(1)
        with open(SUMM, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("wrote %s sha256=%s" % (SUMM, hashlib.sha256(text.encode()).hexdigest()))
    print("checks %d/%d %s" % (sum(1 for _n, ok in CHECKS if ok), n_all,
                               "PASS" if ok_all else "FAIL"))
    sys.exit(0 if ok_all else 1)


if __name__ == "__main__":
    main()
