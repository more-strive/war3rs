# -*- coding: utf-8 -*-
"""BATTLE-READYCALLEE-EV 探针：R597 节沿留移交③＝2847f0 就绪族 callees {0x6f281680/0x6f2816b0} 体级＝GS 单例销毁体＋CSaveGame 核销毁体 own-body 全 SEQ＋E8/imm32 census 全宿主裁定＋thunk 三单例销毁编排（battle 台账 R600）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-readycallee-ev-r600/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_readycallee_ev.py [--write|--check]
"""
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-readycallee-ev.txt"
SUMMARY_TAG = "READYCALLEE"
PASS = 0
FAIL = 0


def check(name, ok):
    global PASS, FAIL
    if ok:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name}")


data = open(DLL, "rb").read()
dll_sha = hashlib.sha256(data).hexdigest()
e_lfanew = int.from_bytes(data[0x3C:0x40], "little")
nsec = int.from_bytes(data[e_lfanew + 6 : e_lfanew + 8], "little")
optsz = int.from_bytes(data[e_lfanew + 20 : e_lfanew + 22], "little")
base = int.from_bytes(data[e_lfanew + 24 + 28 : e_lfanew + 24 + 32], "little")
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i : tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode()
    vsize, va, rsize, raw = (int.from_bytes(s[k : k + 4], "little") for k in (8, 12, 16, 20))
    secs.append((name, base + va, vsize, raw, rsize))
tsec = [x for x in secs if x[0] == ".text"][0]
tva, tvsize, toff, trsize = tsec[1], tsec[2], tsec[3], tsec[4]
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def v2o(va):
    for nm, sva, v, raw, rs in secs:
        if sva <= va < sva + min(v, rs):
            return raw + (va - sva)
    raise SystemExit(f"VA {va:#x} not mapped")


def rd(va, n):
    o = v2o(va)
    return data[o : o + n]


def walk(va, maxb=16384):
    off0 = v2o(va)
    ins = []
    cur = off0
    note = "maxb"
    while cur - off0 < maxb:
        a = va + (cur - off0)
        it = next(md.disasm(data[cur : cur + 16], a), None)
        if it is None:
            note = "decode-fail"
            break
        ins.append((it.address, it.size, f"{it.mnemonic} {it.op_str}".rstrip()))
        cur += it.size
        if it.mnemonic in ("ret", "jmp"):
            nxt = data[cur : cur + 12]
            if nxt[:1] == b"\xcc":
                ncc = len(nxt) - len(nxt.lstrip(b"\xcc"))
                note = f"ret+cc({ncc})" if it.mnemonic == "ret" else f"jmp+cc({ncc})"
                break
            j = cur
            seam = False
            for _ in range(24):
                if data[j : j + 3] in (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9"):
                    seam = True
                    break
                if data[j] == 0xCC:
                    break
                j += 1
            if seam:
                note = "seamless"
                break
    return ins, (va, va + (cur - off0)), note


def e8_census(target):
    hits = []
    tb = int(target, 16)
    tr = data[toff : toff + trsize]
    for i in range(len(tr) - 5):
        if tr[i] == 0xE8:
            rel = int.from_bytes(tr[i + 1 : i + 5], "little", signed=True)
            site_va = tva + i
            if site_va + 5 + rel == tb:
                hits.append(hex(site_va))
    return hits


def imm_census(target):
    tb = int(target, 16).to_bytes(4, "little")
    hits = []
    tr = data[toff : toff + trsize]
    i = 0
    while True:
        j = tr.find(tb, i)
        if j < 0:
            break
        hits.append(hex(tva + j))
        i = j + 1
    return hits


PROLOGUES = (b"\x55\x8b\xec", b"\x56\x8b\xf1", b"\x53\x8b\xd9")


def find_host(site_va, back=0x2000):
    o = v2o(site_va)
    for d in range(1, back):
        p = o - d
        if data[p : p + 3] in PROLOGUES:
            start_va = site_va - d
            try:
                ins, ext, note = walk(start_va)
            except SystemExit:
                continue
            if ext[0] <= site_va < ext[1]:
                return start_va, ins, ext, note
    return None


P = json.loads(r'''{"dll_sha":"e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a","bodies":{"gs281680":{"start":"0x6f281680","end":"0x6f2816ad","bytes":45,"count":13,"sha":"4550aabe019a509027bb1187a4b776c390cf713d4f7aafb307d654aab7f6d8bc","boundary":"ret+cc(3)","seq":[["0x6f281680","mov ecx, dword ptr [0x6fbe4fe0]"],["0x6f281686","test ecx, ecx"],["0x6f281688","je 0x6f2816ac"],["0x6f28168a","call 0x6f2877f0"],["0x6f28168f","mov ecx, dword ptr [0x6fbe4fe0]"],["0x6f281695","test ecx, ecx"],["0x6f281697","je 0x6f2816a2"],["0x6f281699","dec dword ptr [ecx + 4]"],["0x6f28169c","jne 0x6f2816a2"],["0x6f28169e","mov eax, dword ptr [ecx]"],["0x6f2816a0","call dword ptr [eax]"],["0x6f2816a2","mov dword ptr [0x6fbe4fe0], 0"],["0x6f2816ac","ret"]]},"core2816b0":{"start":"0x6f2816b0","end":"0x6f2816cc","bytes":28,"count":8,"sha":"11d8d6a015abaf2fc84d43cf7bfa3a67e80e3d38503e254dfb7d6ffcadd68af2","boundary":"ret+cc(4)","seq":[["0x6f2816b0","mov ecx, dword ptr [0x6fbe5358]"],["0x6f2816b6","test ecx, ecx"],["0x6f2816b8","je 0x6f2816cb"],["0x6f2816ba","mov eax, dword ptr [ecx]"],["0x6f2816bc","push 1"],["0x6f2816be","call dword ptr [eax + 0x10]"],["0x6f2816c1","mov dword ptr [0x6fbe5358], 0"],["0x6f2816cb","ret"]]},"host2847f0":{"start":"0x6f2847f0","end":"0x6f284891","bytes":161,"count":43,"sha":"4539f8921b5c80a59adab79bddca12c0cc5bd6e110f398163f84d2bcdb6a7803","boundary":"ret+cc(12)","seq":[["0x6f2847f0","push esi"],["0x6f2847f1","mov esi, ecx"],["0x6f2847f3","call 0x6f281680"],["0x6f2847f8","call 0x6f2816b0"],["0x6f2847fd","push dword ptr [esi + 0x10]"],["0x6f284800","mov edx, 0x6f285370"],["0x6f284805","mov ecx, 0x4009007a"],["0x6f28480a","call 0x6f30f9a0"],["0x6f28480f","push dword ptr [esi + 0x10]"],["0x6f284812","mov edx, 0x6f2847f0"],["0x6f284817","mov ecx, 0x40090081"],["0x6f28481c","call 0x6f30f9a0"],["0x6f284821","push dword ptr [esi + 0x10]"],["0x6f284824","mov edx, 0x6f2851a0"],["0x6f284829","mov ecx, 0x40090079"],["0x6f28482e","call 0x6f30f9a0"],["0x6f284833","push dword ptr [esi + 0x10]"],["0x6f284836","mov edx, 0x6f284f90"],["0x6f28483b","mov ecx, 0x4009007e"],["0x6f284840","call 0x6f30f9a0"],["0x6f284845","cmp dword ptr [esi + 0x10], 0"],["0x6f284849","pop esi"],["0x6f28484a","jne 0x6f284881"],["0x6f28484c","mov ecx, dword ptr [0x6fbe4238]"],["0x6f284852","test ecx, ecx"],["0x6f284854","je 0x6f28487c"],["0x6f284856","cmp dword ptr [ecx + 0x4c], 0"],["0x6f28485a","je 0x6f284863"],["0x6f28485c","call 0x6f1c2a10"],["0x6f284861","jmp 0x6f284868"],["0x6f284863","call 0x6f1c2330"],["0x6f284868","test eax, eax"],["0x6f28486a","je 0x6f284881"],["0x6f28486c","push 0"],["0x6f28486e","mov edx, 1"],["0x6f284873","push 0"],["0x6f284875","mov ecx, edx"],["0x6f284877","call 0x6f1c1cb0"],["0x6f28487c","call 0x6f2e2790"],["0x6f284881","mov ecx, 1"],["0x6f284886","call 0x6f155850"],["0x6f28488b","mov eax, 1"],["0x6f284890","ret"]]}},"census":{"e8_281680":["0x6f28141f","0x6f283310","0x6f2847f3","0x6f2848ee","0x6f284ff1","0x6f2c32a0","0x6f2c8ceb"],"e8_2816b0":["0x6f2847f8","0x6f284a3a","0x6f284a79","0x6f284ab4","0x6f2871de","0x6f2d4844","0x6f2d6511","0x6f2d69b0"],"e8_2816d0":["0x6f283315","0x6f285613"],"e8_2847f0":[],"imm_2847f0":["0x6f284813","0x6f2857d8"],"imm_284f90":["0x6f284837","0x6f28500c","0x6f285983"],"imm_281680":[],"imm_2816b0":[]},"hosts":{"0x6f28141f":{"host":"0x6f281330","boundary":"ret+cc(9)","needles":[["0x6f281352","call 0x6f090b00"],["0x6f2813bb","call 0x6f283540"],["0x6f2813cb","call 0x6f30d7a0"],["0x6f2813df","call 0x6f026190"],["0x6f28141f","call 0x6f281680"],["0x6f28142b","call 0x6f281460"],["0x6f28143a","call 0x6f2821e0"],["0x6f281441","call 0x6f282b40"]]},"0x6f283310":{"host":"0x6f283310","boundary":"thunk-block","needles":[]},"0x6f2847f3":{"host":"0x6f2847f0","boundary":"ret+cc(12)","needles":[["0x6f2847f3","call 0x6f281680"]]},"0x6f2c8ceb":{"host":"0x6f2c8cd0","boundary":"ret+cc(9)","needles":[["0x6f2c8cd3","push 1"],["0x6f2c8cd5","mov ecx, dword ptr [esi + 0x304]"],["0x6f2c8cdb","call 0x6f0be360"],["0x6f2c8ce4","mov byte ptr [esi + 0x16c], 0"],["0x6f2c8ceb","call 0x6f281680"],["0x6f2c8cf0","xor ecx, ecx"],["0x6f2c8cf2","call 0x6f30d840"],["0x6f2c8cf7","push 4"],["0x6f2c8cfb","call 0x6f2e45e0"],["0x6f2c8d00","mov eax, 1"]]},"0x6f2848ee":{"host":"0x6f2848d0","boundary":"ret+cc(12)","needles":[["0x6f2848ee","call 0x6f281680"]]},"0x6f284ff1":{"host":"0x6f284f90","boundary":"ret+cc(3)","needles":[["0x6f284ff1","call 0x6f281680"]]},"0x6f2c32a0":{"host":"0x6f2c3160","boundary":"ret+cc(10)","needles":[["0x6f2c329b","call 0x6f29f8c0"],["0x6f2c32a0","call 0x6f281680"],["0x6f2c32ac","call 0x6f281460"],["0x6f2c32b1","call 0x6f2821e0"],["0x6f2c32be","call 0x6f282b40"],["0x6f2c32c9","call 0x6f29a860"],["0x6f2c32d4","call 0x6f29a520"],["0x6f2c32e1","call dword ptr [eax + 0xd4]"],["0x6f2c32ed","call 0x6f1bb730"],["0x6f2c3365","call 0x6f76e060"]]},"0x6f2847f8":{"host":"0x6f2847f0","boundary":"ret+cc(12)","needles":[["0x6f2847f8","call 0x6f2816b0"]]},"0x6f284a3a":{"host":"0x6f2848d0","boundary":"ret+cc(12)","needles":[["0x6f284a3a","call 0x6f2816b0"]]},"0x6f284a79":{"host":"0x6f2848d0","boundary":"ret+cc(12)","needles":[["0x6f284a79","call 0x6f2816b0"]]},"0x6f284ab4":{"host":"0x6f2848d0","boundary":"ret+cc(12)","needles":[["0x6f284ab4","call 0x6f2816b0"]]},"0x6f2871de":{"host":"0x6f287160","boundary":"ret+cc(11)","needles":[["0x6f2871de","call 0x6f2816b0"]]},"0x6f2d4844":{"host":"0x6f2d4740","boundary":"ret+cc(12)","needles":[["0x6f2d47ab","call 0x6f283400"],["0x6f2d47d5","call 0x6f287160"],["0x6f2d482f","call 0x6f2821f0"],["0x6f2d4844","call 0x6f2816b0"]]},"0x6f2d6511":{"host":"0x6f2d6403","boundary":"ret+cc(12)","needles":[["0x6f2d64c1","call 0x6f283400"],["0x6f2d64ee","call 0x6f287160"],["0x6f2d64fe","call 0x6f2821f0"],["0x6f2d6511","call 0x6f2816b0"]]},"0x6f2d69b0":{"host":"0x6f2d68b0","boundary":"ret+cc(8)","needles":[["0x6f2d6972","call 0x6f283400"],["0x6f2d698d","call 0x6f287160"],["0x6f2d699d","call 0x6f2821f0"],["0x6f2d69b0","call 0x6f2816b0"]]}},"thunk":{"start":"0x6f283310","insns":[["0x6f283310","call 0x6f281680"],["0x6f283315","call 0x6f2816d0"],["0x6f28331a","jmp 0x6f2816b0"]],"trailing":"0xcc"},"extras":{"tgs2816d0":{"start":"0x6f2816d0","end":"0x6f2816fd","bytes":45,"count":13,"sha":"9e47b5121baaa043000f628f9d5deac3cd8c1ea2f80429b20efb9c3544ca9ece","boundary":"ret+cc(3)","seq":[["0x6f2816d0","mov ecx, dword ptr [0x6fbe4fe4]"],["0x6f2816d6","test ecx, ecx"],["0x6f2816d8","je 0x6f2816fc"],["0x6f2816da","call 0x6f287880"],["0x6f2816df","mov ecx, dword ptr [0x6fbe4fe4]"],["0x6f2816e5","test ecx, ecx"],["0x6f2816e7","je 0x6f2816f2"],["0x6f2816e9","dec dword ptr [ecx + 4]"],["0x6f2816ec","jne 0x6f2816f2"],["0x6f2816ee","mov eax, dword ptr [ecx]"],["0x6f2816f0","call dword ptr [eax]"],["0x6f2816f2","mov dword ptr [0x6fbe4fe4], 0"],["0x6f2816fc","ret"]]},"callee2877f0":{"start":"0x6f2877f0","end":"0x6f28787f","bytes":143,"count":44,"sha":"885136962d38b465b01e4a5c50dee752a838893144063c268e50fb29d834da84","boundary":"ret+cc(1)","seq":[["0x6f2877f0","push esi"],["0x6f2877f1","mov esi, ecx"],["0x6f2877f3","mov ecx, 0x4009007c"],["0x6f2877f8","mov edx, esi"],["0x6f2877fa","push dword ptr [esi + 0x2c]"],["0x6f2877fd","call 0x6f30fa20"],["0x6f287802","push dword ptr [esi + 0x2c]"],["0x6f287805","mov edx, esi"],["0x6f287807","mov ecx, 0x40090079"],["0x6f28780c","call 0x6f30fa20"],["0x6f287811","push dword ptr [esi + 0x2c]"],["0x6f287814","mov edx, esi"],["0x6f287816","mov ecx, 0x4009007a"],["0x6f28781b","call 0x6f30fa20"],["0x6f287820","push dword ptr [esi + 0x2c]"],["0x6f287823","mov edx, esi"],["0x6f287825","mov ecx, 0x4009008b"],["0x6f28782a","call 0x6f30fa20"],["0x6f28782f","push dword ptr [esi + 0x2c]"],["0x6f287832","mov edx, esi"],["0x6f287834","mov ecx, 0x4009008c"],["0x6f287839","call 0x6f30fa20"],["0x6f28783e","push dword ptr [esi + 0x2c]"],["0x6f287841","mov edx, esi"],["0x6f287843","mov ecx, 0x4009008d"],["0x6f287848","call 0x6f30fa20"],["0x6f28784d","push dword ptr [esi + 0x2c]"],["0x6f287850","mov edx, esi"],["0x6f287852","mov cl, 0x11"],["0x6f287854","call 0x6f30fa80"],["0x6f287859","push dword ptr [esi + 0x2c]"],["0x6f28785c","mov edx, esi"],["0x6f28785e","mov cl, 0x12"],["0x6f287860","call 0x6f30fa80"],["0x6f287865","push dword ptr [esi + 0x2c]"],["0x6f287868","mov edx, esi"],["0x6f28786a","mov cl, 0x13"],["0x6f28786c","call 0x6f30fa80"],["0x6f287871","push dword ptr [esi + 0x2c]"],["0x6f287874","mov edx, esi"],["0x6f287876","mov cl, 0x14"],["0x6f287878","call 0x6f30fa80"],["0x6f28787d","pop esi"],["0x6f28787e","ret"]]},"cancel2c8cd0":{"start":"0x6f2c8cd0","end":"0x6f2c8d07","bytes":55,"count":17,"sha":"192468ebfd8e997cb048fffe2c291917b30293bf1b58cd90813734a292a82712","boundary":"ret+cc(9)","seq":[["0x6f2c8cd0","push esi"],["0x6f2c8cd1","mov esi, ecx"],["0x6f2c8cd3","push 1"],["0x6f2c8cd5","mov ecx, dword ptr [esi + 0x304]"],["0x6f2c8cdb","call 0x6f0be360"],["0x6f2c8ce0","test eax, eax"],["0x6f2c8ce2","je 0x6f2c8d00"],["0x6f2c8ce4","mov byte ptr [esi + 0x16c], 0"],["0x6f2c8ceb","call 0x6f281680"],["0x6f2c8cf0","xor ecx, ecx"],["0x6f2c8cf2","call 0x6f30d840"],["0x6f2c8cf7","push 4"],["0x6f2c8cf9","mov ecx, esi"],["0x6f2c8cfb","call 0x6f2e45e0"],["0x6f2c8d00","mov eax, 1"],["0x6f2c8d05","pop esi"],["0x6f2c8d06","ret"]]}}}''')

lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("READYCALLEE G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R597 节沿留移交③（2847f0 就绪族 callees {0x6f281680/0x6f2816b0} 体级·battle 台账 R600）")

BOD = {}
for name in ("gs281680", "core2816b0", "host2847f0"):
    pb = P["bodies"][name]
    va = int(pb["start"], 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    seq = [[hex(a), t] for a, n, t in ins]
    ok = hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"] and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"]
    ok = ok and seq == pb["seq"]
    sm = dict(seq)
    check(f"G {name} {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']} seq{len(pb['seq'])}", ok)
    BOD[name] = seq
    A(name + "＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"])

A("")
A("== G1 FUN_6f281680＝GS 单例（DAT_6fbe4fe0·CNetGlueGameSetup·E-0109:36/E-0102:40/E-0145:16 既档域词）销毁体 own-body ==")
s6 = dict(BOD["gs281680"])
n1 = [["0x6f281680", "mov ecx, dword ptr [0x6fbe4fe0]"], ["0x6f281688", "je 0x6f2816ac"], ["0x6f28168a", "call 0x6f2877f0"], ["0x6f281699", "dec dword ptr [ecx + 4]"], ["0x6f28169c", "jne 0x6f2816a2"], ["0x6f2816a0", "call dword ptr [eax]"], ["0x6f2816a2", "mov dword ptr [0x6fbe4fe0], 0"], ["0x6f2816ac", "ret"]]
check("G1 全 SEQ 13 条＋语义站 {槽取 [0x6fbe4fe0]·判空 je ret·新 callee 0x6f2877f0 站 0x6f28168a·引用计数 dec [ecx+4] 归零门 jne·vt slot0(0) 虚调站 0x6f2816a0·槽清零站 0x6f2816a2·尾 ret}", all(s6.get(a) == t for a, t in n1))
A("①机读序＝槽取 [0x6fbe4fe0]→判空（空＝直接 ret·零动作）→call 0x6f2877f0（新 callee·本窗沿留①）→再取槽→dec [ecx+4] 引用计数递减→jne 门（计数未归零＝不析构直落清零）→计数归零才 mov eax,[ecx]; call [eax] vt slot0(0) 虚调→槽无条件清零→ret＝**GS 单例销毁体（引用计数门＋前置通道通知 0x6f2877f0）**＝与 2816b0 同构孪生而多计数门＋前置体")

A("")
A("== G2 FUN_6f2816b0＝CSaveGame 核懒单例（DAT_6fbe5358·NetGlue.cpp:0xcf·e0109/e0287 O1 既档域词）销毁体 own-body ==")
sb = dict(BOD["core2816b0"])
n2 = [["0x6f2816b0", "mov ecx, dword ptr [0x6fbe5358]"], ["0x6f2816b8", "je 0x6f2816cb"], ["0x6f2816ba", "mov eax, dword ptr [ecx]"], ["0x6f2816bc", "push 1"], ["0x6f2816be", "call dword ptr [eax + 0x10]"], ["0x6f2816c1", "mov dword ptr [0x6fbe5358], 0"], ["0x6f2816cb", "ret"]]
check("G2 全 SEQ 8 条＋e0109 伪码 11 行逐句对拍三站（槽取 [0x6fbe5358] 判空/vt+0x10(1)＝call [eax+0x10] push 1/清零站 0x6f2816c1）", all(sb.get(a) == t for a, t in n2))
check("G2 e0287 O1 join（写槽恰 2 站普查＝工厂 0x6f2871cc/销毁清零 0x6f2816c1·销毁清零站逐位 join）", sb.get("0x6f2816c1") == "mov dword ptr [0x6fbe5358], 0")
A("②e0109 伪码 if (DAT_6fbe5358) { (**(*p+0x10))(1); p=0; } 三站逐句机读 join＋e0287 O1 清零站 0x6f2816c1 join＝**核销毁体（无计数门·vt slot4(1) 直调·槽清零）**＝GS 孪生的少计数少前置形")

A("")
A("== G3 宿主 FUN_6f2847f0 就绪门开篇体（161B/43 sha 4539f892…＝R597 既钉 extent join）＝开篇两连＋注销面板四连＋GAME_STATE 臂＋尾段 ==")
sh = dict(BOD["host2847f0"])
n3a = [["0x6f2847f0", "push esi"], ["0x6f2847f1", "mov esi, ecx"], ["0x6f2847f3", "call 0x6f281680"], ["0x6f2847f8", "call 0x6f2816b0"], ["0x6f2847fd", "push dword ptr [esi + 0x10]"]]
check("G3 开篇两连新钉（序言 push esi/mov esi,ecx→站 0x6f2847f3 call 0x6f281680（GS 销毁）→站 0x6f2847f8 call 0x6f2816b0（核销毁）＝R597 needles 未含本窗钉·注销面板 push [esi+0x10] 0x6f2847fd 起四连）", all(sh.get(a) == t for a, t in n3a))
n3b = [["0x6f28480a", "call 0x6f30f9a0"], ["0x6f28481c", "call 0x6f30f9a0"], ["0x6f28482e", "call 0x6f30f9a0"], ["0x6f284836", "mov edx, 0x6f284f90"], ["0x6f28483b", "mov ecx, 0x4009007e"], ["0x6f284840", "call 0x6f30f9a0"], ["0x6f28484c", "mov ecx, dword ptr [0x6fbe4238]"], ["0x6f28485c", "call 0x6f1c2a10"], ["0x6f284863", "call 0x6f1c2330"], ["0x6f284877", "call 0x6f1c1cb0"], ["0x6f28487c", "call 0x6f2e2790"]]
check("G3 R597 既钉全量复现（注销四连 {7a twinA/81 self/79/7e 284f90 站 0x6f284836}×0x6f30f9a0＋GAME_STATE 门 [0x6fbe4238]→[+0x4c] 门→0x6f1c2a10/0x6f1c2330→0x6f1c1cb0→0x6f2e2790）", all(sh.get(a) == t for a, t in n3b))
n3c = [["0x6f284812", "mov edx, 0x6f2847f0"], ["0x6f284817", "mov ecx, 0x40090081"], ["0x6f284845", "cmp dword ptr [esi + 0x10], 0"], ["0x6f284881", "mov ecx, 1"], ["0x6f284886", "call 0x6f155850"], ["0x6f28488b", "mov eax, 1"], ["0x6f284890", "ret"], ["0x6f28486c", "push 0"], ["0x6f28486e", "mov edx, 1"], ["0x6f284873", "push 0"], ["0x6f284875", "mov ecx, edx"]]
check("G3 本窗补钉（站 0x6f284812 mov edx,0x6f2847f0＝imm32 operand 键 81 self 注销面板 edx 装载站·非 E8＋尾段三站 {0x6f284881 mov ecx,1→0x6f284886 call 0x6f155850（284f90 失败尾同 callee·ecx=1 形异）→0x6f28488b mov eax,1→ret}＋1c1cb0 实参机读形 push 0;mov edx,1;push 0;mov ecx,edx＝e0147:71「FUN_6f1c1cb0(0,0)」为栈参选列）", all(sh.get(a) == t for a, t in n3c))
A("③2847f0 全 SEQ 逐句序＝序言 this→esi→开篇两连单例销毁（GS→核·重置族）→push [esi+0x10] 四连注销面板 {0x4009007a→285370 twinA/0x40090081→2847f0 self（edx 装载站 0x6f284812）/0x40090079→2851a0/0x4009007e→284f90}→[esi+0x10]==0 臂 GAME_STATE 门（空→0x6f2e2790 直落；非空 [ecx+0x4c] 门 0x6f1c2a10/0x6f1c2330→返非零→0x6f1c1cb0(ecx=1,edx=1,0,0)）→尾 0x6f155850(ecx=1)→返 1＝e0147:71 叙事逐句 join＋R597 needles 全量复现")

A("")
A("== G4 E8 census 0x6f281680 恰 7 站全宿主裁定 ==")
c68 = e8_census("0x6f281680")
check("G4 census 恰 7＝PIN 全等", c68 == P["census"]["e8_281680"] and len(c68) == 7)
ok4 = True
det4 = []
for site, hp in sorted(P["hosts"].items()):
    if site in ("0x6f2847f8", "0x6f284a3a", "0x6f284a79", "0x6f284ab4", "0x6f2871de", "0x6f2d4844", "0x6f2d6511", "0x6f2d69b0"):
        continue
    hv = int(hp["host"], 16)
    if hv == 0x6F283310:
        ti_ok = True
        o = v2o(hv)
        cur = hv
        for a, t in P["thunk"]["insns"]:
            it = next(md.disasm(data[o : o + 16], cur), None)
            ti_ok = ti_ok and hex(it.address) == a and (f"{it.mnemonic} {it.op_str}".rstrip()) == t
            o += it.size
            cur += it.size
        ti_ok = ti_ok and data[o] == 0xCC and site == "0x6f283310"
        ok4 = ok4 and ti_ok
        det4.append(site + "→thunk 块三 insns+cc")
    else:
        ins, ext, note = walk(hv)
        smh = dict((hex(a), t) for a, _, t in ins)
        ok4 = ok4 and ext[0] <= int(site, 16) < ext[1] and note == hp["boundary"] and all(smh.get(a) == t for a, t in hp["needles"])
        det4.append(site + "∈" + hp["host"])
check("G4 宿主裁定 walk 复核（0x6f28141f∈281330 八连尾段/0x6f2847f3∈2847f0/0x6f2848ee∈2848d0/0x6f284ff1∈284f90/0x6f2c32a0∈2c3160 Play 尾段/0x6f2c8ceb∈2c8cd0 Cancel）", ok4)
A("④0x6f281680 E8 恰 7 站宿主全裁定＝{" + "；".join(det4) + "}＝既档 join 面（e0287:805 FUN_6f281330 开局面主链八连尾段 needles join＋menu-ev20 C6 Play 面成功支序十站逐位 join＋e0286 Skirmish Cancel 全序 join＋e0229 K-1/R597 284f90 失败尾 join＋e0271 面³ 2848d0 叙事外新见 join）")

A("")
A("== G5 E8 census 0x6f2816b0 恰 8 站全宿主裁定 ==")
c6b = e8_census("0x6f2816b0")
check("G5 census 恰 8＝PIN 全等", c6b == P["census"]["e8_2816b0"] and len(c6b) == 8)
ok5 = True
det5 = []
for site in ("0x6f2847f8", "0x6f284a3a", "0x6f284a79", "0x6f284ab4", "0x6f2871de", "0x6f2d4844", "0x6f2d6511", "0x6f2d69b0"):
    hp = P["hosts"][site]
    hv = int(hp["host"], 16)
    if site in ("0x6f2d4844", "0x6f2d6511", "0x6f2d69b0"):
        r = find_host(int(site, 16))
        if r is None:
            ok5 = False
            det5.append(site + "→no-host")
            continue
        hstart, ins, ext, note = r
        smh = dict((hex(a), t) for a, _, t in ins)
        ok5 = ok5 and hex(hstart) == hp["host"] and note == hp["boundary"] and all(smh.get(a) == t for a, t in hp["needles"])
        det5.append(site + "∈" + hex(hstart))
    else:
        ins, ext, note = walk(hv)
        smh = dict((hex(a), t) for a, _, t in ins)
        ok5 = ok5 and ext[0] <= int(site, 16) < ext[1] and note == hp["boundary"] and all(smh.get(a) == t for a, t in hp["needles"])
        det5.append(site + "∈" + hp["host"])
check("G5 宿主裁定 8 站（0x6f2847f8∈2847f0/0x6f284a3a·79·b4∈2848d0 三站/0x6f2871de∈287160 工厂败支/0x6f2d4844∈2d4740/0x6f2d6511∈2d6403/0x6f2d69b0∈2d68b0 三 backscan 宿主）", ok5)
A("⑤0x6f2816b0 E8 恰 8 站宿主全裁定＝{" + "；".join(det5) + "}＝e0212:41 2848d0 失败面×2＋成功尾×1 三站 join＋e0287 O1 工厂败支站 join＋e0125 Join 组合链宿主族三 extent 新钉（{283400→287160→2821f0→2816b0} 开档失败清理四连三宿主共用·e0287 O1 getter caller 站 0x6f2d482f/0x6f2d48b4/0x6f2d64fe/0x6f2d657d/0x6f2d699d 全落三宿主域内互证）")

A("")
A("== G6 纯直调收口＝2847f0 零 E8＋imm32 operand 恰 2 站全裁定＋281680/2816b0 imm32 双零 ==")
check("G6 E8 census 0x6f2847f0 恰 0（零直调＝纯键注册驱动·进入通道＝2856d0 键 81 注册站 0x6f2857e1 R599 既钉 join·R597① 284f90 机理同谱面成立）", e8_census("0x6f2847f0") == [] and P["census"]["e8_2847f0"] == [])
check("G6 imm32 census 0x6f2847f0 恰 2 站＝{0x6f284813∈insn 0x6f284812 host 自引（键 81 self 注销面板 edx 装载·e0147:72「自体内引用」机读归位）/0x6f2857d8∈insn 0x6f2857d7∈2856d0（键 81 注册面板 edx 装载·R599 既钉 join）}＝全库引用通道普查级收口", imm_census("0x6f2847f0") == P["census"]["imm_2847f0"] and len(imm_census("0x6f2847f0")) == 2)
check("G6 imm32 census 0x6f284f90 恰 3 站＝R597 hits 表全量复现 {0x6f284837∈2847f0/0x6f28500c∈284f90/0x6f285983∈2856d0}", imm_census("0x6f284f90") == P["census"]["imm_284f90"] and len(imm_census("0x6f284f90")) == 3)
check("G6 imm32 census 0x6f281680/0x6f2816b0 双零（纯直调·无注册值形态＝284f90/2847f0 函数指针面反差面）", imm_census("0x6f281680") == [] and imm_census("0x6f2816b0") == [] and P["census"]["imm_281680"] == [] and P["census"]["imm_2816b0"] == [])
A("⑥2847f0＝零 E8＋imm32 恰 2 站（双站皆键 81 面板 edx 装载·host 自引＋2856d0 注册）＝键 0x40090081 注册驱动收口；281680/2816b0＝E8 直调 7+8 站＋imm32 双零＝无间接通道")

A("")
A("== G7 thunk 块 0x6f283310＝三单例销毁编排（ret+cc 分隔独立 10B 板·非 walk 函数体）＋TGS 孪生 FUN_6f2816d0 ==")
tk = P["thunk"]
o = v2o(int(tk["start"], 16))
cur = int(tk["start"], 16)
ok7 = True
tk_read = []
for a, t in tk["insns"]:
    it = next(md.disasm(data[o : o + 16], cur), None)
    got = [hex(it.address), f"{it.mnemonic} {it.op_str}".rstrip()]
    ok7 = ok7 and got == [a, t]
    tk_read.append(got[0] + " " + got[1])
    o += it.size
    cur += it.size
ok7 = ok7 and data[o] == 0xCC
check("G7 thunk 三 insns＝{call 0x6f281680/call 0x6f2816d0/jmp 0x6f2816b0}＋尾 cc＝GS→TGS→核 销毁编排 thunk（census 281680 站 0x6f283310 宿主定谳）", ok7)
pt = P["extras"]["tgs2816d0"]
ins, ext, note = walk(int(pt["start"], 16))
sha_t = hashlib.sha256(rd(ext[0], ext[1] - ext[0])).hexdigest()
seq_t = [[hex(a), t] for a, n, t in ins]
s16d = dict(seq_t)
n7b = [["0x6f2816d0", "mov ecx, dword ptr [0x6fbe4fe4]"], ["0x6f2816da", "call 0x6f287880"], ["0x6f2816e9", "dec dword ptr [ecx + 4]"], ["0x6f2816f2", "mov dword ptr [0x6fbe4fe4], 0"]]
ok7b = hex(ext[0]) == pt["start"] and hex(ext[1]) == pt["end"] and note == pt["boundary"] and sha_t == pt["sha"] and seq_t == pt["seq"] and all(s16d.get(a) == t for a, t in n7b)
check("G7 TGS 孪生 FUN_6f2816d0＝[" + pt["start"] + "," + pt["end"] + ") " + str(pt["bytes"]) + "B/" + str(pt["count"]) + " ins boundary=" + pt["boundary"] + "（槽 [0x6fbe4fe4]＝e0145:16 TGS 单例既档 join＋新 callee 0x6f287880 站 0x6f2816da＋同构计数门＋槽清零站）", ok7b)
c16d = e8_census("0x6f2816d0")
check("G7 E8 census 0x6f2816d0 恰 2＝{0x6f283315∈thunk/0x6f285613∈宿主未知（前扫无序言宿主＝未定义区候选·e0147 未决⑤同谱·沿留③）}", c16d == P["census"]["e8_2816d0"] and len(c16d) == 2)
A("⑦thunk 块 0x6f283310＝ret 4 尾（0x6f28330c）+cc 后独立 10B 板 {call GS 销毁/call TGS 销毁/jmp 核销毁}+cc＝三单例销毁编排（GS→TGS→核）·块级钉（walk 函数体不可达·e0287:805「FUN_6f2833f0＝尾跳 thunk」同谱形态）＝281680 census 第 2 站宿主定谳")

A("")
A("== G8 新 callee 0x6f2877f0 extent＋头形态（own-body 沿留①·站级钉）＋Skirmish Cancel 全序 join ==")
pc = P["extras"]["callee2877f0"]
ins, ext, note = walk(int(pc["start"], 16))
sha_c = hashlib.sha256(rd(ext[0], ext[1] - ext[0])).hexdigest()
seq_c = [[hex(a), t] for a, n, t in ins]
sc = dict(seq_c)
n8 = [["0x6f2877f0", "push esi"], ["0x6f2877f1", "mov esi, ecx"], ["0x6f2877f3", "mov ecx, 0x4009007c"], ["0x6f2877f8", "mov edx, esi"], ["0x6f2877fa", "push dword ptr [esi + 0x2c]"], ["0x6f2877fd", "call 0x6f30fa20"]]
ok8 = hex(ext[0]) == pc["start"] and hex(ext[1]) == pc["end"] and note == pc["boundary"] and sha_c == pc["sha"] and seq_c == pc["seq"] and all(sc.get(a) == t for a, t in n8)
check("G8 callee 0x6f2877f0＝[" + pc["start"] + "," + pc["end"] + ") " + str(pc["bytes"]) + "B/" + str(pc["count"]) + " ins boundary=" + pc["boundary"] + "（头形态＝this=GS→键 0x4009007c＋push [GS+0x2c]→call 0x6f30fa20 通道族＝GS 销毁前置通知面）", ok8)
pq = P["extras"]["cancel2c8cd0"]
ins, ext, note = walk(int(pq["start"], 16))
sha_q = hashlib.sha256(rd(ext[0], ext[1] - ext[0])).hexdigest()
seq_q = [[hex(a), t] for a, n, t in ins]
ok8b = hex(ext[0]) == pq["start"] and hex(ext[1]) == pq["end"] and note == pq["boundary"] and sha_q == pq["sha"] and seq_q == pq["seq"]
check("G8b Skirmish Cancel FUN_6f2c8cd0 机读 walk＝[" + pq["start"] + "," + pq["end"] + ") " + str(pq["bytes"]) + "B/" + str(pq["count"]) + " ins boundary=" + pq["boundary"] + "（e0286:106 叙事全序逐站 join：门 push 1+[esi+0x304]→0x6f0be360→+0x16c 清 byte→281680→xor ecx,ecx→30d840→push 4→2e45e0→mov eax,1 ret）", ok8b)
A("⑧勘误候选（原文不回改·归属窗复核）＝e0286:106「FUN_6f2c8cd0，249B」extent 记法 vs 本窗机读 walk 55B/17 ret+cc(9)＝站级叙事全序在前 55B 内全 join（门→+0x16c 清→281680→30d840→2e45e0(4)→返 1）·ret+cc(9) 后 9B cc＋次函数 0x6f2c8d10 起真边界＝extent 差异候选（249B 或 Ghidra 大 extent 记法）·站级 join 全成立")

A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("⑨R597 节沿留移交③就此闭合＝2847f0 就绪族 callees {0x6f281680/0x6f2816b0} 体级落档：FUN_6f281680＝**GS 单例（DAT_6fbe4fe0·CNetGlueGameSetup·对象 0xb4）销毁体**（45B/13·判空早退→前置通道通知 0x6f2877f0（键 0x4009007c·载荷 [GS+0x2c]）→引用计数 [ecx+4] 递减·归零才 vt slot0(0) 析构→槽清零）；FUN_6f2816b0＝**CSaveGame 核懒单例（DAT_6fbe5358·0x44c）销毁体**（28B/8·判空早退→vt slot4(1) 直调→槽清零＝e0109 伪码逐句 join）；两体＝单例销毁孪生族（GS 带计数门＋前置体/核无门直调）。**宿主 2847f0（就绪门开篇体·退出通道·键 0x40090081 注册驱动）开篇两连＝两单例销毁重置面**（站 0x6f2847f3/0x6f2847f8 本窗新钉·序言后前两站）→注销面板四连（R597 既钉 join）→GAME_STATE 臂→尾 155850(ecx=1)→返 1＝e0147:71 叙事机读全落位")
A("⑩进入通道复核＝2847f0 零 E8＋imm32 恰 2 站（自引 0x6f284812＋注册 0x6f2857d7）＝纯键 0x40090081 注册驱动（R597① 284f90 机理同谱）；281680＝E8 恰 7 站宿主全裁定（281330 开局链/283310 thunk/2847f0/2848d0/284f90/2c3160 Play/2c8cd0 Cancel）；2816b0＝E8 恰 8 站（2847f0/2848d0×3/287160 工厂/2d4740/2d6403/2d68b0 Join 宿主族）＝两销毁体直调面全谱闭合；thunk 0x6f283310 三单例编排（GS→TGS→核）＋TGS 孪生 0x6f2816d0（45B/13·census 恰 2）顺带钉")

A("")
A("== 沿留移交（R601 起·按需域窗） ==")
A("①0x6f2877f0 own-body（GS 销毁前置通道通知·键 0x4009007c·143B/44·取证域窗按需）②0x6f287880 own-body（TGS 孪生前置 callee·域窗按需）③0x6f285613∈2816d0 第二 caller 宿主（前扫无序言宿主＝未定义区候选·e0147 未决⑤同谱）④thunk 0x6f283310 上游 caller（ret 8 调用面·0x6f2832xx 域·按需）⑤R593/R597/R598/R599 各沿留承原样（R599①②③④等·本窗未触）")

A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_readycallee_ev.py（builder gen_probe.py→probe_template PIN 机械注入·工作件 .local/battle-readycallee-ev-r600/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

want = "\n".join(lines) + "\n"
want_sha = hashlib.sha256(want.encode("utf-8")).hexdigest()
if "--write" in sys.argv:
    import os
    if os.path.exists(SUMMARY):
        _old = open(SUMMARY, "rb").read()
        if _old != want.encode("utf-8") and SUMMARY_TAG.encode("utf-8") not in _old:
            print(f"[REFUSE] {SUMMARY} 已存在且非本探针产出（摘要守卫）")
            sys.exit(2)
    with open(SUMMARY, "wb") as f:
        f.write(want.encode("utf-8"))
    print(f"[WRITE] {SUMMARY} 落盘 sha256 {want_sha}")
elif "--check" in sys.argv:
    got = open(SUMMARY, "rb").read()
    got_sha = hashlib.sha256(got).hexdigest()
    check(f"摘要哈希对拍（盘面 {got_sha[:16]}… vs 现算 {want_sha[:16]}…）", got_sha == want_sha)

print(f"\nTOTAL: {PASS} PASS / {FAIL} FAIL")
probe_self = open(__file__, "rb").read()
print(f"probe sha256 {hashlib.sha256(probe_self).hexdigest()} {len(probe_self)}B")
if FAIL:
    sys.exit(1)
