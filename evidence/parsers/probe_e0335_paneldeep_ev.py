# -*- coding: utf-8 -*-
"""BATTLE-PANELDEEP-EV 探针：R597 节沿留移交①＝0x6f284b10 级联 handler own-body＝启动面板下一级域窗（键 0x4009007f）＋键 7f 通道全谱（battle 台账 R598）。
PIN 由 builder 自 Game.dll 机械读数注入（.local/battle-paneldeep-ev-r598/ 不入仓）；运行时全量重算对拍。
零桥 capstone＋PE 直读；零执行零注入；只读盘面文件。
用法：python -I probe_e0335_paneldeep_ev.py [--write|--check]
"""
import hashlib
import json
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")
ROOT = "D:/code/GameCode/war3rs"
DLL = ROOT + "/testdata/WarcraftIIIFrozenThrone/Game.dll"
SUMMARY = ROOT + "/evidence/summaries/e0335-paneldeep-ev.txt"
SUMMARY_TAG = "PANELDEEP"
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


P = json.loads(r'''{"dll_sha": "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a", "b284b10": {"start": "0x6f284b10", "end": "0x6f284c2b", "bytes": 283, "count": 85, "sha": "ce0e2e1420a9d16d17e288c00153b604c54e713c9f54d0c56436183fbce30cab", "boundary": "ret+cc(5)", "prev": "0xcc", "seq": [["0x6f284b10", "push ebp"], ["0x6f284b11", "mov ebp, esp"], ["0x6f284b13", "push -1"], ["0x6f284b15", "push 0x6f8cebc8"], ["0x6f284b1a", "mov eax, dword ptr fs:[0]"], ["0x6f284b20", "push eax"], ["0x6f284b21", "sub esp, 0x1c"], ["0x6f284b24", "push ebx"], ["0x6f284b25", "push esi"], ["0x6f284b26", "push edi"], ["0x6f284b27", "mov eax, dword ptr [0x6fb6a774]"], ["0x6f284b2c", "xor eax, ebp"], ["0x6f284b2e", "push eax"], ["0x6f284b2f", "lea eax, [ebp - 0xc]"], ["0x6f284b32", "mov dword ptr fs:[0], eax"], ["0x6f284b38", "mov edi, ecx"], ["0x6f284b3a", "push dword ptr [edi + 0x10]"], ["0x6f284b3d", "mov edx, 0x6f284b10"], ["0x6f284b42", "mov ecx, 0x4009007f"], ["0x6f284b47", "call 0x6f30f9a0"], ["0x6f284b4c", "cmp dword ptr [edi + 0x10], 0"], ["0x6f284b50", "jne 0x6f284c14"], ["0x6f284b56", "mov ecx, 1"], ["0x6f284b5b", "call 0x6f2ee6b0"], ["0x6f284b60", "xor edx, edx"], ["0x6f284b62", "lea ecx, [edx + 1]"], ["0x6f284b65", "call 0x6f34f3a0"], ["0x6f284b6a", "mov ecx, 1"], ["0x6f284b6f", "mov esi, eax"], ["0x6f284b71", "call 0x6f3551a0"], ["0x6f284b76", "mov edx, dword ptr [esi]"], ["0x6f284b78", "mov ecx, esi"], ["0x6f284b7a", "push 1"], ["0x6f284b7c", "call dword ptr [edx + 0x18]"], ["0x6f284b7f", "mov esi, dword ptr [0x6fbe4238]"], ["0x6f284b85", "mov dword ptr [ebp - 0x10], esi"], ["0x6f284b88", "test esi, esi"], ["0x6f284b8a", "je 0x6f284c14"], ["0x6f284b90", "call 0x6f0e2df0"], ["0x6f284b95", "test eax, eax"], ["0x6f284b97", "jne 0x6f284bcb"], ["0x6f284b99", "call 0x6f30e910"], ["0x6f284b9e", "test eax, eax"], ["0x6f284ba0", "jne 0x6f284bcb"], ["0x6f284ba2", "push 1"], ["0x6f284ba4", "lea ecx, [ebp - 0x28]"], ["0x6f284ba7", "call 0x6f27ed20"], ["0x6f284bac", "xor edx, edx"], ["0x6f284bae", "mov dword ptr [ebp - 4], 0"], ["0x6f284bb5", "lea ecx, [ebp - 0x28]"], ["0x6f284bb8", "call 0x6f27df60"], ["0x6f284bbd", "mov dword ptr [ebp - 4], 0xffffffff"], ["0x6f284bc4", "mov dword ptr [ebp - 0x28], 0x6f95214c"], ["0x6f284bcb", "xor ebx, ebx"], ["0x6f284bcd", "lea ecx, [ecx]"], ["0x6f284bd0", "push ebx"], ["0x6f284bd1", "mov ecx, esi"], ["0x6f284bd3", "call 0x6f1c3330"], ["0x6f284bd8", "mov esi, eax"], ["0x6f284bda", "cmp dword ptr [esi + 0x268], 0"], ["0x6f284be1", "jne 0x6f284c0b"], ["0x6f284be3", "cmp dword ptr [esi + 0x270], 1"], ["0x6f284bea", "jne 0x6f284c0b"], ["0x6f284bec", "mov edx, dword ptr [edi + 0x10]"], ["0x6f284bef", "mov cl, bl"], ["0x6f284bf1", "call 0x6f30de80"], ["0x6f284bf6", "test al, al"], ["0x6f284bf8", "jne 0x6f284c0b"], ["0x6f284bfa", "mov ecx, esi"], ["0x6f284bfc", "call 0x6f242830"], ["0x6f284c01", "mov dword ptr [esi + 0x270], 2"], ["0x6f284c0b", "mov esi, dword ptr [ebp - 0x10]"], ["0x6f284c0e", "inc ebx"], ["0x6f284c0f", "cmp ebx, 0xc"], ["0x6f284c12", "jb 0x6f284bd0"], ["0x6f284c14", "mov eax, 1"], ["0x6f284c19", "mov ecx, dword ptr [ebp - 0xc]"], ["0x6f284c1c", "mov dword ptr fs:[0], ecx"], ["0x6f284c23", "pop ecx"], ["0x6f284c24", "pop edi"], ["0x6f284c25", "pop esi"], ["0x6f284c26", "pop ebx"], ["0x6f284c27", "mov esp, ebp"], ["0x6f284c29", "pop ebp"], ["0x6f284c2a", "ret"]]}, "b284f90": {"start": "0x6f284f90", "end": "0x6f28507d", "bytes": 237, "count": 77, "sha": "bf8b3841a516648a8ddadd8de266389e2de38e95b94b321ca5ca1053929f49e8", "boundary": "ret+cc(3)", "prev": "0xcc"}, "b2847f0": {"start": "0x6f2847f0", "end": "0x6f284891", "bytes": 161, "count": 43, "sha": "4539f8921b5c80a59adab79bddca12c0cc5bd6e110f398163f84d2bcdb6a7803", "boundary": "ret+cc(12)", "prev": "0xcc"}, "b2856d0": {"start": "0x6f2856d0", "end": "0x6f2859f6", "bytes": 806, "count": 218, "sha": "35bcc537e831ebd31ce87940b05974cfb3fe6de58cb6dc3b6969e637c359d2a5", "boundary": "ret+cc(10)", "prev": "0xcc"}, "b2848d0": {"start": "0x6f2848d0", "end": "0x6f284b01", "bytes": 561, "count": 157, "sha": "e07d5d050e55471c90a2ec4b1b9c9ad683e5b22b20546c0da95c3405ba111f45", "boundary": "ret+cc(12)", "prev": "0xcc"}, "b284c60": {"start": "0x6f284c60", "end": "0x6f284d7f", "bytes": 287, "count": 86, "sha": "8bedd31e60eccf1bc22c7819e4b6c69cdcb78cad801ac465997c5751abbbcd49", "boundary": "ret+cc(1)", "prev": "0xcc"}, "b284c30": {"start": "0x6f284c30", "end": "0x6f284c59", "bytes": 41, "count": 15, "sha": "7d0dca52df69198c0cf3ebed08598916c73ea11e05c992a4da1d386e440415f5", "boundary": "ret+cc(7)", "prev": "0xcc", "seq": [["0x6f284c30", "push ebp"], ["0x6f284c31", "mov ebp, esp"], ["0x6f284c33", "mov eax, dword ptr [ebp + 8]"], ["0x6f284c36", "push esi"], ["0x6f284c37", "mov esi, ecx"], ["0x6f284c39", "mov ecx, 0x4009007f"], ["0x6f284c3e", "mov edx, esi"], ["0x6f284c40", "push dword ptr [eax + 0x10]"], ["0x6f284c43", "call 0x6f30fa20"], ["0x6f284c48", "mov ecx, esi"], ["0x6f284c4a", "call 0x6f280310"], ["0x6f284c4f", "mov eax, 1"], ["0x6f284c54", "pop esi"], ["0x6f284c55", "pop ebp"], ["0x6f284c56", "ret 4"]]}, "b285080": {"start": "0x6f285080", "end": "0x6f2850b7", "bytes": 55, "count": 20, "sha": "5525db44e36df457a926faa2a66ad8df81a63c0ee2dc2951f6d5551aa6d64274", "boundary": "ret+cc(9)", "prev": "0xcc", "seq": [["0x6f285080", "push ebp"], ["0x6f285081", "mov ebp, esp"], ["0x6f285083", "push esi"], ["0x6f285084", "mov esi, dword ptr [ebp + 8]"], ["0x6f285087", "push edi"], ["0x6f285088", "mov edi, ecx"], ["0x6f28508a", "mov ecx, 0x4009007e"], ["0x6f28508f", "mov edx, edi"], ["0x6f285091", "push dword ptr [esi + 0x10]"], ["0x6f285094", "call 0x6f30fa20"], ["0x6f285099", "push dword ptr [esi + 0x10]"], ["0x6f28509c", "mov edx, 4"], ["0x6f2850a1", "mov ecx, 0x4009007f"], ["0x6f2850a6", "push edi"], ["0x6f2850a7", "call 0x6f30eda0"], ["0x6f2850ac", "pop edi"], ["0x6f2850ad", "mov eax, 1"], ["0x6f2850b2", "pop esi"], ["0x6f2850b3", "pop ebp"], ["0x6f2850b4", "ret 4"]]}, "b2f7850": {"start": "0x6f2f7850", "end": "0x6f2f7925", "bytes": 213, "count": 71, "sha": "b7c6f7f04cc5012f67023ab6d8b622ccb84ac9f92590e04f53b3595cb5dd2083", "boundary": "ret+cc(11)", "prev": "0xcc"}, "b30eda0": {"start": "0x6f30eda0", "end": "0x6f30edd5", "bytes": 53, "count": 21, "sha": "93ba6ba9711be622919054e7c42b580956389c266ad6e7f4a3ae393317bbf832", "boundary": "ret+cc(11)", "prev": "0xcc", "seq": [["0x6f30eda0", "push ebp"], ["0x6f30eda1", "mov ebp, esp"], ["0x6f30eda3", "push esi"], ["0x6f30eda4", "push edi"], ["0x6f30eda5", "mov edi, ecx"], ["0x6f30eda7", "mov esi, edx"], ["0x6f30eda9", "mov ecx, 0xd"], ["0x6f30edae", "call 0x6f04efb0"], ["0x6f30edb3", "imul ecx, dword ptr [ebp + 0xc], 0x304"], ["0x6f30edba", "push dword ptr [ebp + 8]"], ["0x6f30edbd", "mov eax, dword ptr [eax + 0x10]"], ["0x6f30edc0", "push esi"], ["0x6f30edc1", "add ecx, 8"], ["0x6f30edc4", "push edi"], ["0x6f30edc5", "mov eax, dword ptr [eax + 8]"], ["0x6f30edc8", "add ecx, eax"], ["0x6f30edca", "call 0x6f311ae0"], ["0x6f30edcf", "pop edi"], ["0x6f30edd0", "pop esi"], ["0x6f30edd1", "pop ebp"], ["0x6f30edd2", "ret 8"]]}, "b311ae0": {"start": "0x6f311ae0", "end": "0x6f311aec", "bytes": 12, "count": 6, "sha": "09d6ea8ab6c0882508776395fdf1af0324b7aab2113561f9903105ecb5f61df2", "boundary": "jmp+cc(4)", "prev": "0xcc", "seq": [["0x6f311ae0", "push ebp"], ["0x6f311ae1", "mov ebp, esp"], ["0x6f311ae3", "add ecx, 0x10"], ["0x6f311ae6", "mov eax, dword ptr [ecx]"], ["0x6f311ae8", "pop ebp"], ["0x6f311ae9", "jmp dword ptr [eax + 8]"]]}, "needles284b10": [["0x6f284b38", "mov edi, ecx"], ["0x6f284b3a", "push dword ptr [edi + 0x10]"], ["0x6f284b3d", "mov edx, 0x6f284b10"], ["0x6f284b42", "mov ecx, 0x4009007f"], ["0x6f284b47", "call 0x6f30f9a0"], ["0x6f284b4c", "cmp dword ptr [edi + 0x10], 0"], ["0x6f284b56", "mov ecx, 1"], ["0x6f284b5b", "call 0x6f2ee6b0"], ["0x6f284b62", "lea ecx, [edx + 1]"], ["0x6f284b65", "call 0x6f34f3a0"], ["0x6f284b6a", "mov ecx, 1"], ["0x6f284b71", "call 0x6f3551a0"], ["0x6f284b76", "mov edx, dword ptr [esi]"], ["0x6f284b7a", "push 1"], ["0x6f284b7c", "call dword ptr [edx + 0x18]"], ["0x6f284b7f", "mov esi, dword ptr [0x6fbe4238]"], ["0x6f284b90", "call 0x6f0e2df0"], ["0x6f284b99", "call 0x6f30e910"], ["0x6f284ba7", "call 0x6f27ed20"], ["0x6f284bb8", "call 0x6f27df60"], ["0x6f284bc4", "mov dword ptr [ebp - 0x28], 0x6f95214c"], ["0x6f284bd3", "call 0x6f1c3330"], ["0x6f284bda", "cmp dword ptr [esi + 0x268], 0"], ["0x6f284be3", "cmp dword ptr [esi + 0x270], 1"], ["0x6f284bf1", "call 0x6f30de80"], ["0x6f284bfc", "call 0x6f242830"], ["0x6f284c01", "mov dword ptr [esi + 0x270], 2"], ["0x6f284c0f", "cmp ebx, 0xc"]], "census7f": [{"hit": "0x6f284a8a", "host": "0x6f2848d0", "host_end": "0x6f284b01", "insn_site": "0x6f284a89", "insn": "mov ecx, 0x4009007f", "edx": ["0x6f284a84", "mov edx, 0x6f284c60"], "fwd": [["0x6f284a8e", "push dword ptr [eax + 0x10]"], ["0x6f284a91", "push 0"], ["0x6f284a93", "call 0x6f30ed20"]]}, {"hit": "0x6f284b43", "host": "0x6f284b10", "host_end": "0x6f284c2b", "insn_site": "0x6f284b42", "insn": "mov ecx, 0x4009007f", "edx": ["0x6f284b3d", "mov edx, 0x6f284b10"], "fwd": [["0x6f284b47", "call 0x6f30f9a0"]]}, {"hit": "0x6f284c3a", "host": "0x6f284c30", "host_end": "0x6f284c59", "insn_site": "0x6f284c39", "insn": "mov ecx, 0x4009007f", "edx": null, "fwd": [["0x6f284c3e", "mov edx, esi"], ["0x6f284c40", "push dword ptr [eax + 0x10]"], ["0x6f284c43", "call 0x6f30fa20"]]}, {"hit": "0x6f284c96", "host": "0x6f284c60", "host_end": "0x6f284d7f", "insn_site": "0x6f284c95", "insn": "mov ecx, 0x4009007f", "edx": ["0x6f284c90", "mov edx, 0x6f284c60"], "fwd": [["0x6f284c9a", "call 0x6f30f9a0"]]}, {"hit": "0x6f285069", "host": "0x6f284f90", "host_end": "0x6f28507d", "insn_site": "0x6f285068", "insn": "mov ecx, 0x4009007f", "edx": ["0x6f285063", "mov edx, 0x6f284b10"], "fwd": [["0x6f28506d", "push 0"], ["0x6f28506f", "call 0x6f30ed20"]]}, {"hit": "0x6f2850a2", "host": "0x6f285080", "host_end": "0x6f2850b7", "insn_site": "0x6f2850a1", "insn": "mov ecx, 0x4009007f", "edx": ["0x6f28509c", "mov edx, 4"], "fwd": [["0x6f2850a6", "push edi"], ["0x6f2850a7", "call 0x6f30eda0"]]}, {"hit": "0x6f2f7883", "host": "0x6f2f7850", "host_end": "0x6f2f7925", "insn_site": "0x6f2f7880", "insn": "mov dword ptr [ebp - 0x1c], 0x4009007f", "edx": null, "fwd": [["0x6f2f7887", "mov dword ptr [ebp - 0x18], 0"], ["0x6f2f788e", "mov dword ptr [ebp - 0x24], 0x6f9869bc"], ["0x6f2f7895", "mov esi, dword ptr [ebp + 8]"], ["0x6f2f7898", "mov ecx, esi"], ["0x6f2f789a", "mov dword ptr [ebp - 0x14], edx"], ["0x6f2f789d", "lea edx, [ebp - 0x10]"], ["0x6f2f78a0", "mov dword ptr [ebp - 4], 0"], ["0x6f2f78a7", "call 0x6f83e3f0"]]}], "callers284b10": [], "hits284b10": [{"va": "0x6f284b3e", "sec": ".text"}, {"va": "0x6f285064", "sec": ".text"}], "hits284b10_adj": {"0x6f284b3e": {"host": "0x6f284b10", "insn": "0x6f284b3d", "text": "mov edx, 0x6f284b10", "at_start": false}, "0x6f285064": {"host": "0x6f284f90", "insn": "0x6f285063", "text": "mov edx, 0x6f284b10", "at_start": false}}, "cascade_needles": [["0x6f285060", "push dword ptr [edi + 0x10]"], ["0x6f285063", "mov edx, 0x6f284b10"], ["0x6f285068", "mov ecx, 0x4009007f"], ["0x6f28506d", "push 0"], ["0x6f28506f", "call 0x6f30ed20"]]}''')

lines = []


def A(t):
    lines.append(t)


check("S0 Game.dll sha256 门", dll_sha == P["dll_sha"])
A("PANELDEEP G0 identity＝Game.dll sha256 " + dll_sha[:16] + "…0c3a（动前实跑一致）＝R597 节沿留移交①（0x6f284b10 级联 handler own-body＝启动面板下一级域窗·键 0x4009007f）")

BODY_SPEC = [
    ("b284b10", True, "本面主体（全 SEQ）"),
    ("b284f90", False, "R597 锚 join"),
    ("b2847f0", False, "R597 锚 join"),
    ("b2856d0", False, "R597 锚 join"),
    ("b2848d0", False, "R527 extent join（561B/157）"),
    ("b284c60", False, "镜像 sibling extent"),
    ("b284c30", True, "e0287 事实㊹ case4 臂"),
    ("b285080", True, "e0287 事实㊹ case3 臂"),
    ("b2f7850", False, "事件构造+30ada0 fire 宿主"),
    ("b30eda0", True, "发射原语"),
    ("b311ae0", True, "发射尾跳"),
]
BOD = {}
for name, with_seq, tag in BODY_SPEC:
    pb = P[name]
    va = int(pb["start"], 16)
    ins, ext, note = walk(va)
    s, e = ext
    sha = hashlib.sha256(rd(s, e - s)).hexdigest()
    ok = hex(s) == pb["start"] and hex(e) == pb["end"] and e - s == pb["bytes"] and len(ins) == pb["count"] and sha == pb["sha"] and note == pb["boundary"] and hex(rd(s - 1, 1)[0]) == pb["prev"]
    if "seq" in pb:
        seq = [[hex(a), t] for a, n, t in ins]
        ok = ok and seq == pb["seq"]
    check(f"G0 {name} {pb['start']}..{pb['end']} {pb['bytes']}B/{pb['count']} ins sha {pb['sha'][:16]}… boundary={pb['boundary']}（{tag}）", ok)
    BOD[name] = {hex(a): t for a, n, t in ins}
    A(name + "＝[" + pb["start"] + "," + pb["end"] + ") " + str(pb["bytes"]) + "B/" + str(pb["count"]) + " ins sha " + pb["sha"] + " boundary=" + pb["boundary"])

A("")
A("== G1 0x6f284b10 own-body 站级（e0213:86／e0210:58／e0231:185 三档既档 join＋operand 级复核） ==")
ok1 = all(BOD["b284b10"].get(a) == t for a, t in P["needles284b10"])
check(f"G1 284b10 全站清单恰 {len(P['needles284b10'])} 针全中（自注销站 b3d/b42/b47＋复位/getter/3551a0 极性/vt+0x18(1)＋双门＋27ed20/27df60＋12 槽环 {chr(43)}0x268/0x270/30de80/242830/+0x270=2）", ok1)
sm = dict(P["b284b10"]["seq"])
A("站级＝0x6f284b38 mov edi,ecx（派发 ctx）→0x6f284b3a push [edi+0x10]→0x6f284b3d mov edx,0x6f284b10→0x6f284b42 mov ecx,0x4009007f→0x6f284b47 call 0x6f30f9a0＝**入口尾自注销（一次性形）**→0x6f284b4c cmp [edi+0x10],0（≠0 jne 0x6f284c14 直返 1）→0x6f284b56 mov ecx,1→0x6f284b5b call 0x6f2ee6b0（会话复位·e0149:38 join）→0x6f284b62 lea ecx,[edx+1]→0x6f284b65 call 0x6f34f3a0（CGameUI getter）→**0x6f284b6a mov ecx,1→0x6f284b71 call 0x6f3551a0＝注册支（e0231:185「ECX 载值伪码丢参未逐证」就此闭＝asm ECX=1 极性机读定谳）**→0x6f284b76 mov edx,[esi]→0x6f284b7a push 1→0x6f284b7c call [edx+0x18]（**CGameUI vt+0x18(1)·e0213 既档 join**）→0x6f284b7f mov esi,[0x6fbe4238]（GAME_STATE 全局门）→0x6f284b90 call 0x6f0e2df0（e0238 帧泵 join）→0x6f284b99 call 0x6f30e910（发送族 join）双零门→0x6f284ba7 call 0x6f27ed20（arg 1·e0210 Pause ctor join）→0x6f284bb8 call 0x6f27df60（e0210「ESC 恢复」/e0213「发暂停」两档措辞并存·本窗不裁）→0x6f284bc4 mov [ebp-0x28],0x6f95214c（**TRefCnt vt 析构期重盖·e0246:554 既档域 join**）→环 ebx=0..0xb（**0x6f284c0f cmp ebx,0xc jb＝12 槽界本窗钉**）{0x6f284bd3 call 0x6f1c3330（槽记录·e0213:95 join）→0x6f284bda cmp [esi+0x268],0→0x6f284be3 cmp [esi+0x270],1（**e0213 既档逐位 join**）→0x6f284bf1 call 0x6f30de80（cl=槽·edx=[edi+0x10]·e0338:835 槽查询原语 join）→**0x6f284bfc call 0x6f242830＝LEAVE fire（e0266:88 callers={2831b0/284b10/284c60} 既档 join·站级本窗补钉）**→0x6f284c01 mov [esi+0x270],2（**e0266:91 既档 join**）}→eax=1 出")

A("")
A("== G2 键 0x4009007f 全谱（imm32 dword 全节区恰 7 站＝e0229 键族普查 7f×6 mov-ecx 形机械 join＋1 C7 形） ==")
HOSTS = {int(k, 16): int(v, 16) for k, v in json.loads(r'''{"0x6f284a8a": "0x6f2848d0", "0x6f284b43": "0x6f284b10", "0x6f284c3a": "0x6f284c30", "0x6f284c96": "0x6f284c60", "0x6f285069": "0x6f284f90", "0x6f2850a2": "0x6f285080", "0x6f2f7883": "0x6f2f7850"}''').items()}
cens = []
for hit in sorted(HOSTS):
    hv = HOSTS[hit]
    hins, hext, hnote = walk(hv)
    smh = {a: t for a, n, t in hins}
    idx = [i for i, (a, n, t) in enumerate(hins) if a <= hit < a + n][0]
    edx = None
    for a, n, t in hins[max(0, idx - 6): idx]:
        if t.startswith("mov edx, 0x") or t == "mov edx, 4":
            edx = [hex(a), t]
    fwd = []
    for a, n, t in hins[idx + 1:]:
        fwd.append([hex(a), t])
        if t.startswith("call "):
            break
    cens.append({"hit": hex(hit), "host": hex(hv), "host_end": hex(hext[1]),
                 "insn_site": hex(hins[idx][0]), "insn": hins[idx][2],
                 "edx": edx, "fwd": fwd})
check(f"G2 键 7f 站机械复derive 恰 {len(P['census7f'])} 行全等（hit/insn/edx/fwd 全字段）", cens == P["census7f"])
for c in P["census7f"]:
    edx_s = ("＋edx 站 " + c["edx"][0] + "「" + c["edx"][1] + "」") if c["edx"] else "＋edx=运行期（无 imm edx 站）"
    fwd_s = "→".join(t for a, t in c["fwd"])
    A("站 " + c["hit"] + "∈" + c["host"] + "（extent 至 " + c["host_end"] + "）「" + c["insn"] + "」站 " + c["insn_site"] + edx_s + "→" + fwd_s)

A("")
A("== G3 进入通道（284f90 同形裁定） ==")
traw = [x for x in secs if x[0] == ".text"][0]
rawb = data[traw[3]: traw[3] + traw[4]]
callers = []
for opc in (0xE8, 0xE9):
    for i in range(len(rawb) - 5):
        if rawb[i] != opc:
            continue
        rel = int.from_bytes(rawb[i + 1: i + 5], "little", signed=True)
        if traw[1] + i + 5 + rel == 0x6F284B10:
            callers.append(hex(traw[1] + i))
check(f"G3 E8/E9 raw 全 .text 恰 {len(callers)}＝零静态直调（284f90 同形＝通道注册驱动）", callers == P["callers284b10"] and len(callers) == 0)
import struct as _s
hits = []
for nm, sva, v, r0, rs in secs:
    pat = _s.pack("<I", 0x6F284B10)
    r = data[r0: r0 + rs]
    st = 0
    while True:
        i = r.find(pat, st)
        if i < 0:
            break
        hits.append((hex(sva + i), nm))
        st = i + 1
check(f"G4 imm32 dword 全节区恰 {len(hits)} 站全 .text（.rdata/.data/.rsrc/.reloc 零＝非 vtable/数据表）", [list(h) for h in hits] == [list(x) for x in [["0x6f284b3e", ".text"], ["0x6f285064", ".text"]]] and len(hits) == 2)
ok4 = True
for hh in hits:
    va = int(hh[0], 16)
    cover = None
    for bstart in (0x6F284B10, 0x6F284F90):
        ins2, ext2, note2 = walk(bstart)
        for a, n, t in ins2:
            if a <= va < a + n:
                cover = (hex(bstart), hex(a), t, a == va)
                break
        if cover:
            break
    exp = P["hits284b10_adj"][hh[0]]
    ok4 = ok4 and cover is not None and cover[0] == exp["host"] and cover[1] == exp["insn"] and cover[2] == exp["text"] and cover[3] == exp["at_start"]
check("G4 两站 enclosing 裁定全 operand 字段真引用 {0x6f284b3e∈284b10 自引「mov edx, 0x6f284b10」／0x6f285064∈284f90 级联注册站「mov edx, 0x6f284b10」}＝R597 勘正机理同形（operand 位于指令中部为常态）", ok4)

A("")
A("== G5 284f90 级联站 join（R597 既档） ==")
ok5 = all(BOD["b284f90"].get(a) == t for a, t in P["cascade_needles"])
check("G5 级联站五针 {push [edi+0x10] 0x6f285060／mov edx,0x6f284b10 0x6f285063／mov ecx,0x4009007f 0x6f285068／push 0 0x6f28506d／call 0x6f30ed20 0x6f28506f}＝R597 join", ok5)

A("")
A("== G6 发射/注册双路由原语 ==")
E = P["b30eda0"]["seq"]
ed_map = dict(E)
ok6 = (ed_map.get("0x6f30edb3") == "imul ecx, dword ptr [ebp + 0xc], 0x304"
       and ed_map.get("0x6f30edc1") == "add ecx, 8"
       and ed_map.get("0x6f30edc5") == "mov eax, dword ptr [eax + 8]"
       and ed_map.get("0x6f30edca") == "call 0x6f311ae0")
check("G6 30eda0 寻址三步 {imul [ebp+0xc],0x304／add ecx,8／eax=[[session+0x10]+8]}＝30ed20 逐位同构（R593③ join）→call 0x6f311ae0", ok6)
A6 = P["b311ae0"]["seq"]
ok7 = [t for a, t in A6] == ["push ebp", "mov ebp, esp", "add ecx, 0x10", "mov eax, dword ptr [ecx]", "pop ebp", "jmp dword ptr [eax + 8]"]
check("G7 311ae0 全 SEQ＝add ecx,0x10→[record+0x18]→jmp [vt+8]＝发射宿主指针运行期域（12B/6 jmp+cc(4)）", ok7)

A("")
A("== 语义归判（业务名不发明·承既档域词） ==")
A("①**0x6f284b10 own-body 定谳＝启动面板下一级一次性 handler（键 0x4009007f·283B/85 ret+cc(5)·零静态直调＝通道注册驱动·284f90 同形）＝R597 节沿留移交①就此闭**：序言 SEH 帧（scope 0x6f8cebc8＋GS cookie [0x6fb6a774]）→edi=ecx（派发 ctx）→**入口尾自注销站 {push [edi+0x10] 0x6f284b3a＋mov edx,0x6f284b10 0x6f284b3d＋mov ecx,0x4009007f 0x6f284b42＋call 0x6f30f9a0 0x6f284b47}＝一次性形（284f90＝失败尾自注销不同位·镜像 284c60 同形站 0x6f284c9a）**→[edi+0x10]==0 门（≠0 直返 1）→主路＝0x6f2ee6b0(1) 会话复位（e0149:38 join）→0x6f34f3a0 getter→**0x6f284b6a mov ecx,1→0x6f284b71 call 0x6f3551a0＝注册支极性机读定谳（e0231:185 未逐证空洞闭·帧键装卸重挂）**→CGameUI vt+0x18(1)（0x6f284b7c·e0213 join）→[0x6fbe4238] 全局门→0x6f0e2df0/0x6f30e910 双零门（e0238/发送族 join）→暂停发送栈对象 {0x6f27ed20(1) 0x6f284ba7（e0210 Pause ctor join）→0x6f27df60 0x6f284bb8（e0210「ESC 恢复」/e0213「发暂停」两档措辞并存不裁）→[ebp-0x28]=0x6f95214c 0x6f284bc4（**TRefCnt vt 析构期重盖·e0246:554 域 join**）}→**逐玩家环 12 槽界（0x6f284c0f cmp ebx,0xc·本窗钉）{0x6f1c3330（e0213:95 join）→[+0x268]==0∧[+0x270]==1 门（e0213 逐位 join）→0x6f30de80（e0338:835 join）→0x6f242830＝LEAVE fire（e0266:88 join·站 0x6f284bfc 本窗补钉）→[esi+0x270]=2（0x6f284c01·e0266:91 join）}**→eax=1 出＝**e0213「会话带玩家离场暂停路」own-body 全 SEQ 闭（其「FUN_6f30f9a0(*this+0x10)×4」措辞列勘误候选：284b10 机读恰 1 站〔自注销〕·×4 归 2847f0 面板四连·归属窗复核）**")
A("②**键 0x4009007f 通道全谱闭（imm32 dword 全节区恰 7 站全归容零 residual）**：注册面（30ed20 通道·walk-host 键表）恰 2 站 {0x6f28506f∈284f90→0x6f284b10（R597 既档 join）／**0x6f284a93∈2848d0→0x6f284c60＝本地镜像级联新钉（2848d0＝R597④「本地对应体 param_2==0 臂」·其 7f 级联对侧就此锚定）**}；自注销面（30f9a0）恰 2 站 {0x6f284b47∈284b10／0x6f284c9a∈284c60＝两 handler 入口尾一次性自摘}；通知注销面（30fa20 薄壳·e0192:56 join）恰 2 站 {0x6f284c43∈**FUN_6f284c30 [0x6f284c30,0x6f284c59) 41B/15＝e0287 事实㊹ case4 臂（「注销 0x4009007f→0x6f280310 偏好槽 0xd 旗写」既档 join·extent/SEQ 本窗新钉）**／0x6f285094∈**FUN_6f285080 [0x6f285080,0x6f2850b7) 55B/20＝e0287 case3 臂（键 7e 注销＋7f 发射双站·extent/SEQ 本窗新钉）**}；发射面（30eda0→311ae0）恰 1 站 {0x6f2850a7∈285080（edx=4·e0287「发射 0x4009007f·edx=4」join）}；事件构造面（C7 形 [ebp-0x1c]=7f＋尾 0x6f30ada0 fire 终端·e0210/R593① 通道）恰 1 站 {0x6f2f7883∈FUN_6f2f7850 [0x6f2f7850,0x6f2f7925) " + str(P["b2f7850"]["bytes"]) + "B/" + str(P["b2f7850"]["count"]) + " " + P["b2f7850"]["boundary"] + "（体逐句沿留）}＝**e0229 键族普查「7f×6」mov-ecx 形机械 join（第 7 站＝C7 [mem] 形）**")
A("③**触发谱（静态定谳·承 e0287 事实㊹ CTestGameSetup slot3 链式生命周期协议既档）**＝CTestGameSetup slot3 链 {case2 FUN_6f284550 发射 0x4009007e（edx=3）→284f90/2848d0（2856d0 尾面板键 7e 双臂·R597 既档）→**284f90 [edi+0x10]≠0 臂级联注册 0x6f284b10（R597）／2848d0 尾站 0x6f284a93 注册 0x6f284c60（本窗新钉·同键镜像）**→case3 FUN_6f285080 发射 0x4009007f（edx=4）→284b10/284c60（**入口尾自注销一次性执行＝自摘+会话复位+帧键装卸重挂+暂停发送+逐玩家 LEAVE**）→case4 FUN_6f284c30 注销 7f＋偏好旗写}＝**284b10＝网侧启动面板级联的下一级 handler（键 7f·非死码·一次性·284c60 本地镜像）＝R597④「2848d0 本地对应体」与移交①「启动面板下一级域窗」同轮闭**；注册/发射对接拓扑＝同元素记录族两域 {30ed20→3119c0→[record+4 子对象（0x6f055c90 构造·vt 0x6f95651c）slot2＝0x6f056af0 注册体]＝R595③/R593① 既档 join／30eda0→311ae0→[record+0x18] 发射宿主指针（**运行期装填承原样·静态不可辨**）}＝发射宿主对象与两表关系＝沿留")
A("")
A("== 沿留移交（R599 起·按需域窗） ==")
A("①FUN_6f2f7850（事件构造+30ada0 fire 通道·net 域 " + str(P["b2f7850"]["bytes"]) + "B）逐句＝发射域窗②284c60 own-body 逐句（284b10 镜像＋0x6f1ca740 差异站·域窗按需）③2848d0 561B 逐句（R527 沿留承原样·本窗仅 7f 级联站 0x6f284a93 补钉）④发射宿主对象 [record+0x18] 运行期装填与 vt slot2 目标（他机/运行期承原样）⑤e0210「ESC 恢复」/e0213「发暂停」27df60 措辞裁定＝归属窗⑥R593/R597 沿留承原样（fire 发射域窗/选集域窗/U-S7/他机）＝**R597 节沿留移交①就此闭合（落档不落码）**")
A("")
A("== provenance ==")
A("探针 evidence/parsers/probe_e0335_paneldeep_ev.py（builder build_probe.py→probe_template PIN 机械注入·工作件 .local/battle-paneldeep-ev-r598/ 不入仓）＝" + str(PASS) + "/" + str(PASS + FAIL) + " SELF-CHECK")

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
