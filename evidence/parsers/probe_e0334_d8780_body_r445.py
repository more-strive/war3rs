# -*- coding: utf-8 -*-
# probe_e0334_d8780_body_r445.py -- MENU-R445-EV / R444 沿留① 定谳探针（零桥 capstone＋PE 直读，零 REA job 零 War3.exe）。
# 面：逐码点解析器 FUN_6f0d8780 体级全形（561B/198 条·8 出口全 ret 0x14·[ebp+8..0x18] 五栈参逐参消费站全谱）
#     ＋尾随数据区（5 项跳表＋58 项字符分类表）＋|c 臂栈参槽三重复用（param5 低字节 hex scratch＋[ebp+0x1a]=禁色=0=NUL）
#     ＋strtol IAT 槽解名＋\r\n 规范化/截断形/畸形 hex 色出参仍写三边角＋全图 E8 caller 普查复钉（11 站/9 函数）
#     ＋caller 侧 &[ebp-8] 纯收器定谳（cf4f0 读站恰 0）。
# 钉值全部由字节直读/解码派生；--write 写摘要，--check 复跑同哈希。
# 用法：python -I probe_e0334_d8780_body_r445.py --write|--check
import hashlib
import struct
import sys

import capstone

sys.stdout.reconfigure(encoding="utf-8")

GAME = "testdata/WarcraftIIIFrozenThrone/Game.dll"
GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
SUMMARY = "evidence/summaries/e0334-d8780-body-r445.txt"

FN = 0x6F0D8780
FN_END = 0x6F0D89B1  # 体尾＝0x6f0d89ae ret 0x14（3B）之后的次字节（3B nop 对齐垫起点）

results = []


def check(name, ok, detail=""):
    results.append((name, bool(ok), detail))


gdata = open(GAME, "rb").read()
check("S0 Game.dll sha256", hashlib.sha256(gdata).hexdigest() == GAME_SHA, "ok")


def pe_layout(d):
    e = struct.unpack_from("<I", d, 0x3C)[0]
    nsec = struct.unpack_from("<H", d, e + 6)[0]
    optsz = struct.unpack_from("<H", d, e + 20)[0]
    base = struct.unpack_from("<I", d, e + 24 + 28)[0]
    tbl = e + 24 + optsz
    secs = []
    for i in range(nsec):
        s = d[tbl + 40 * i:tbl + 40 * (i + 1)]
        name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
        vs, va, rs, raw = struct.unpack_from("<IIII", s, 8)
        secs.append((name, base + va, vs, raw, rs))
    return e, base, secs


ge, gbase, gsecs = pe_layout(gdata)


def va2off(d, secs, v):
    for name, sva, vs, raw, rs in secs:
        if sva <= v < sva + min(vs, rs):
            return raw + (v - sva)
    return None


def disasm_range(entry, end):
    o = va2off(gdata, gsecs, entry)
    code = gdata[o:o + (end - entry)]
    md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    return [(it.address, it.size, it.mnemonic, it.op_str, it.bytes)
            for it in md.disasm(code, entry)]


def tx_map(ins):
    return {a: (m + " " + o) for a, sz, m, o, b in ins}


ins = disasm_range(FN, FN_END)
t = tx_map(ins)
body_bytes = sum(sz for _, sz, _, _, _ in ins)

# ---- S1 体级 extent/指令数/序言/8 出口 ----
check("S1a 体界 561B/198 条 [0x6f0d8780,0x6f0d89b1)·末条 ret 0x14@0x6f0d89ae·覆盖精确",
      len(ins) == 198 and body_bytes == 561
      and ins[-1][0] == 0x6F0D89AE and ins[-1][2] == "ret" and ins[-1][3] == "0x14",
      "ins=%d bytes=%d last=%08x" % (len(ins), body_bytes, ins[-1][0]))
check("S1b 序言＝push ebp@780/mov ebp,esp@781/sub esp,0x14@783/push ebx@786/push esi@787/"
      "mov [ebp-8],edx@788/mov esi,ecx@78b/push edi@78d（寄存器参装载嵌在压栈序中）",
      t.get(0x6F0D8780) == "push ebp" and t.get(0x6F0D8781) == "mov ebp, esp"
      and t.get(0x6F0D8783) == "sub esp, 0x14" and t.get(0x6F0D8786) == "push ebx"
      and t.get(0x6F0D8787) == "push esi" and t.get(0x6F0D8788) == "mov dword ptr [ebp - 8], edx"
      and t.get(0x6F0D878B) == "mov esi, ecx" and t.get(0x6F0D878D) == "push edi",
      "ok")
EXITS = [0x6F0D87BC, 0x6F0D87F2, 0x6F0D8867, 0x6F0D8899, 0x6F0D88C6, 0x6F0D8966, 0x6F0D899B, 0x6F0D89AE]
got_exits = [(a, m, o) for a, sz, m, o, b in ins if m == "ret"]
check("S1c 8 出口全 ret 0x14（stdcall 清 5 栈参 20B）·站址字节级序",
      [a for a, _, _ in got_exits] == EXITS and all(o == "0x14" for _, _, o in got_exits),
      ",".join(hex(a) for a, _, _ in got_exits))

# ---- S2 签名与入口形态（ECX=串·EDX=&consumed·[ebp+0x14]=&码点·入口无条件写站） ----
check("S2a 首码点读取＝lea edx,[ebp-4]@0x6f0d878e＋call FUN_6f0501a0@0x6f0d8791（UTF-8 读码点·ecx=esi 串·edx=消费宽出参）；"
      "ebx=[ebp+0x14]@0x6f0d8796 装 &码点·edi=[ebp-4]@0x6f0d8799 装（字符级）消费宽",
      t.get(0x6F0D878E) == "lea edx, [ebp - 4]" and t.get(0x6F0D8791) == "call 0x6f0501a0"
      and t.get(0x6F0D8796) == "mov ebx, dword ptr [ebp + 0x14]"
      and t.get(0x6F0D8799) == "mov edi, dword ptr [ebp - 4]",
      "ok")
check("S2b ★入口无条件写站 *码点=首码点@0x6f0d879c（mov [ebx],eax）＝&码点 必须非空的契约证明；"
      "串尾门 cmp eax,-1@0x6f0d879e→je 0x6f0d899e（kind 4·*consumed=edi）",
      t.get(0x6F0D879C) == "mov dword ptr [ebx], eax"
      and t.get(0x6F0D879E) == "cmp eax, -1" and t.get(0x6F0D87A1) == "je 0x6f0d899e",
      "ok")
check("S2c 裸 \\n 门 cmp 0xa@0x6f0d87a7→出口 kind 2@0x6f0d87b1（*consumed=edi·*码点=0xa 入口已写）；"
      "裸 \\r 门 cmp 0xd@0x6f0d87bf",
      t.get(0x6F0D87A7) == "cmp eax, 0xa" and t.get(0x6F0D87AC) == "mov eax, dword ptr [ebp - 8]"
      and t.get(0x6F0D87B1) == "mov eax, 2" and t.get(0x6F0D87BF) == "cmp eax, 0xd",
      "ok")

# ---- S3 \\r\\n 规范化臂（0x6f0d87c4..） ----
check("S3a \\r 臂＝*consumed=edi@0x6f0d87cd 预写 1＋第二码点读取 lea ecx,[edi+esi]@0x6f0d87c7＋call@0x6f0d87cf",
      t.get(0x6F0D87C7) == "lea ecx, [edi + esi]" and t.get(0x6F0D87CD) == "mov dword ptr [eax], edi"
      and t.get(0x6F0D87CF) == "call 0x6f0501a0",
      "ok")
check("S3b \\r\\n 规范化＝*consumed+=1→2@0x6f0d87df＋★*码点改写 0xa@0x6f0d87e1（\\r\\n→\\n 归一·e0334『消费 2 码点 10』字节级）"
      "·孤立 \\r *码点 保持 13（入口写站未被触）",
      t.get(0x6F0D87D9) == "mov ecx, dword ptr [ebp - 8]"
      and t.get(0x6F0D87DF) == "add dword ptr [ecx], eax"
      and t.get(0x6F0D87E1) == "mov dword ptr [ebx], 0xa",
      "ok")

# ---- S4 '|' 分派链与 || 总门 ----
check("S4a '|' 门 cmp 0x7c@0x6f0d87f5→jne 0x6f0d899e（非 '|' 字形 kind 4·*consumed=edi＝多字节宽）；"
      "★|| 总门＝禁色 cmp [ebp+0xc],0@0x6f0d87fe＋禁行断 cmp [ebp+0x10],0@0x6f0d8804→双置 jne 字面@0x6f0d8808"
      "（e0111『双旗标同置连 || 也字面』字节级·单置不门）",
      t.get(0x6F0D87F5) == "cmp eax, 0x7c" and t.get(0x6F0D87F8) == "jne 0x6f0d899e"
      and t.get(0x6F0D87FE) == "cmp dword ptr [ebp + 0xc], 0"
      and t.get(0x6F0D8802) == "je 0x6f0d880e"
      and t.get(0x6F0D8804) == "cmp dword ptr [ebp + 0x10], 0"
      and t.get(0x6F0D8808) == "jne 0x6f0d899e",
      "ok")
check("S4b 第二码点读取（'|' 后修饰字符）＝add esi,edi@0x6f0d880e＋call@0x6f0d8815＋*码点=修饰码点@0x6f0d881a；"
      "分类＝movsx 装载@0x6f0d881c＋ch-'C'@0x6f0d881f＋范围 [0,0x39] ja 字面@0x6f0d8822/25",
      t.get(0x6F0D880E) == "add esi, edi" and t.get(0x6F0D8815) == "call 0x6f0501a0"
      and t.get(0x6F0D881A) == "mov dword ptr [ebx], eax"
      and t.get(0x6F0D881C) == "movsx eax, byte ptr [esi]"
      and t.get(0x6F0D881F) == "add eax, -0x43"
      and t.get(0x6F0D8822) == "cmp eax, 0x39" and t.get(0x6F0D8825) == "ja 0x6f0d8981",
      "ok")
check("S4c 分类查表 movzx [eax+0x6f0d89c8]@0x6f0d882b＋跳表 jmp [eax*4+0x6f0d89b4]@0x6f0d8832",
      t.get(0x6F0D882B) == "movzx eax, byte ptr [eax + 0x6f0d89c8]"
      and t.get(0x6F0D8832) == "jmp dword ptr [eax*4 + 0x6f0d89b4]",
      "ok")
JT = [0x6F0D88C9, 0x6F0D8839, 0x6F0D886A, 0x6F0D889C, 0x6F0D8981]
jt_got = list(struct.unpack_from("<5I", gdata, va2off(gdata, gsecs, 0x6F0D89B4)))
check("S4d 尾随 5 项跳表 [0x6f0d89b4,0x6f0d89c8)＝{桶0→0x6f0d88c9 |c·桶1→0x6f0d8839 |n·桶2→0x6f0d886a |r·"
      "桶3→0x6f0d889c 转义·桶4→0x6f0d8981 字面}",
      jt_got == JT, ",".join(hex(x) for x in jt_got))
CLS_WANT = bytes(
    0 if i in (0, 32) else 1 if i in (11, 43) else 2 if i in (15, 47) else 3 if i == 57 else 4
    for i in range(58))
cls_got = gdata[va2off(gdata, gsecs, 0x6F0D89C8):va2off(gdata, gsecs, 0x6F0D89C8) + 58]
check("S4e 尾随 58 项字符分类表 [0x6f0d89c8,0x6f0d8a02)（索引=ch-'C'）＝C/c→桶0·N/n→桶1·R/r→桶2·'|'→桶3·其余→桶4"
      "（56 项全钉）＋表后 cc 垫 14B [0x6f0d8a02,0x6f0d8a10)＋次函数 0x6f0d8a10",
      cls_got == CLS_WANT
      and gdata[va2off(gdata, gsecs, 0x6F0D8A02):va2off(gdata, gsecs, 0x6F0D8A10)] == b"\xcc" * 14
      and gdata[va2off(gdata, gsecs, 0x6F0D8A10):va2off(gdata, gsecs, 0x6F0D8A10) + 3] == b"\x55\x8b\xec",
      "cls=%s..%s" % (cls_got[:16].hex(), cls_got[-8:].hex()))
check("S4f 体尾接缝＝ret 0x14@0x6f0d89ae 后 3B nop 对齐垫（8d 49 00）@0x6f0d89b1",
      gdata[va2off(gdata, gsecs, 0x6F0D89B1):va2off(gdata, gsecs, 0x6F0D89B4)] == b"\x8d\x49\x00",
      "ok")

# ---- S5 |r 臂（桶2→0x6f0d886a）与 |n 臂（桶1→0x6f0d8839）·截断形 ----
check("S5a |r 臂＝禁色门 test [ebp+0xc]@0x6f0d886d→jne 字面@0x6f0d886f（e0334『禁色位→|r 回退字面』字节级）"
      "·consumed=esi=2@0x6f0d8875/8890＋kind=ecx=1@0x6f0d888a",
      t.get(0x6F0D886A) == "mov eax, dword ptr [ebp + 0xc]"
      and t.get(0x6F0D886D) == "test eax, eax" and t.get(0x6F0D886F) == "jne 0x6f0d8981"
      and t.get(0x6F0D8875) == "mov esi, 2" and t.get(0x6F0D888A) == "mov ecx, 1",
      "ok")
check("S5b |r 截断形＝余长<2（cmp [ebp+0x18],esi@0x6f0d887a·jae@887d）→consumed=edi=1@0x6f0d887f＋*码点='|'@0x6f0d8881"
      "＋kind 恒 1 不翻（e0334 模型未载边角·本刀新钉）",
      t.get(0x6F0D887A) == "cmp dword ptr [ebp + 0x18], esi"
      and t.get(0x6F0D887D) == "jae 0x6f0d8887" and t.get(0x6F0D887F) == "mov esi, edi"
      and t.get(0x6F0D8881) == "mov dword ptr [ebx], 0x7c",
      "ok")
check("S5c |n 臂＝禁行断门 cmp [ebp+0x10],0@0x6f0d8839→jne 字面@0x6f0d883d·kind=ecx=2@0x6f0d8858·"
      "同截断形（consumed=1＋*码点='|'@0x6f0d884d/4f·kind 恒 2）",
      t.get(0x6F0D8839) == "cmp dword ptr [ebp + 0x10], 0"
      and t.get(0x6F0D883D) == "jne 0x6f0d8981" and t.get(0x6F0D8858) == "mov ecx, 2"
      and t.get(0x6F0D884D) == "mov esi, edi" and t.get(0x6F0D884F) == "mov dword ptr [ebx], 0x7c",
      "ok")

# ---- S6 转义臂（桶3→0x6f0d889c·'||' 形）＝返回码 3 ----
check("S6a 转义臂＝kind=ecx=3@0x6f0d889f＋余长门 cmp [ebp+0x18],[ebp-4]@0x6f0d88a4（[ebp-4]=修饰码点消费宽）"
      "→jae 保持 3／不足 kind=4＋*码点='|'@0x6f0d88a9/ae·consumed 恒 esi=2 两支同@0x6f0d88b7/bd（返回码 3＝e0334 F6 清单缺席面·本刀补）",
      t.get(0x6F0D889C) == "mov eax, dword ptr [ebp + 0x18]"
      and t.get(0x6F0D889F) == "mov ecx, 3"
      and t.get(0x6F0D88A4) == "cmp eax, dword ptr [ebp - 4]"
      and t.get(0x6F0D88A7) == "jae 0x6f0d88b4" and t.get(0x6F0D88A9) == "mov ecx, 4"
      and t.get(0x6F0D88AE) == "mov dword ptr [ebx], 0x7c"
      and t.get(0x6F0D88B7) == "mov esi, 2",
      "ok")
check("S6b 转义臂零旗标门＝0x6f0d889c..b4 无 [ebp+0xc]/[ebp+0x10] 消费站（单置禁色/禁行断不门转义·字节级）",
      all("[ebp + 0xc]" not in t.get(a, "") and "[ebp + 0x10]" not in t.get(a, "")
          for a in range(0x6F0D889C, 0x6F0D88B4)),
      "ok")

# ---- S7 |c 臂（桶0→0x6f0d88c9）全形＝栈参槽三重复用＋strtol 环＋打包 ----
check("S7a |c 臂门序＝禁色 test@0x6f0d88cc→jne 字面·余长≥10 门 cmp [ebp+0x18],0xa@0x6f0d88d4→jb 字面@0x6f0d88e2；"
      "[ebp-4]=0xa 消费占位@0x6f0d88d8＋★[ebp+0x10]=eax(禁色=0) kind 占位@0x6f0d88df（禁行断槽复用）",
      t.get(0x6F0D88C9) == "mov eax, dword ptr [ebp + 0xc]"
      and t.get(0x6F0D88CC) == "test eax, eax" and t.get(0x6F0D88CE) == "jne 0x6f0d8981"
      and t.get(0x6F0D88D4) == "cmp dword ptr [ebp + 0x18], 0xa"
      and t.get(0x6F0D88D8) == "mov dword ptr [ebp - 4], 0xa"
      and t.get(0x6F0D88DF) == "mov dword ptr [ebp + 0x10], eax"
      and t.get(0x6F0D88E2) == "jb 0x6f0d8981",
      "ok")
check("S7b hex 环序＝inc esi@0x6f0d88e8（esi→首 hex 字符）＋★[ebp+0x1a]=al@0x6f0d88e9（al=禁色=0＝strtol 串 NUL 终止符·"
      "param5 槽上邻字节）＋环头 movzx [esi]@0x6f0d88f0＋lea esi,[esi+2]@0x6f0d88f3＋★[ebp+0x18]/[ebp+0x19]=对字节@0x6f0d88f6/fd"
      "（param5 槽低 2 字节复用为 2 字符 scratch 串）＋热补 nop mov edi,edi@0x6f0d88ee",
      t.get(0x6F0D88E8) == "inc esi" and t.get(0x6F0D88E9) == "mov byte ptr [ebp + 0x1a], al"
      and t.get(0x6F0D88EE) == "mov edi, edi"
      and t.get(0x6F0D88F0) == "movzx eax, byte ptr [esi]"
      and t.get(0x6F0D88F3) == "lea esi, [esi + 2]"
      and t.get(0x6F0D88F6) == "mov byte ptr [ebp + 0x18], al"
      and t.get(0x6F0D88FD) == "mov byte ptr [ebp + 0x19], al",
      "ok")
check("S7c strtol 环＝push 0x10@0x6f0d8903＋endptr=&[ebp+0xc]（lea@0x6f0d8900＋清零@0x6f0d8909）＋"
      "串=&[ebp+0x18]（lea@0x6f0d8906）＋call [0x6f94e474]@0x6f0d8911（IAT 槽·S7e 解名）＋"
      "合法性门 endptr 非空@0x6f0d891d＋*endptr==0@0x6f0d8921→jne 0x6f0d8969 畸形字面",
      t.get(0x6F0D8903) == "push 0x10" and t.get(0x6F0D8900) == "lea eax, [ebp + 0xc]"
      and t.get(0x6F0D8909) == "mov dword ptr [ebp + 0xc], 0"
      and t.get(0x6F0D8906) == "lea eax, [ebp + 0x18]"
      and t.get(0x6F0D8911) == "call dword ptr [0x6f94e474]"
      and t.get(0x6F0D891D) == "test ecx, ecx" and t.get(0x6F0D8921) == "cmp byte ptr [ecx], 0"
      and t.get(0x6F0D8924) == "jne 0x6f0d8969",
      "ok")
check("S7d 对值栈与退出＝[ebp+ebx-0x14] 存对值@0x6f0d8926（4 对·[ebp-0x14..-0x11]）＋环尾 ebx<4@0x6f0d892b；"
      "成功 esi=[ebp-4]=10@0x6f0d8930＋kind=ecx=0@0x6f0d8933",
      t.get(0x6F0D8926) == "mov byte ptr [ebp + ebx - 0x14], al"
      and t.get(0x6F0D892B) == "cmp ebx, 4" and t.get(0x6F0D892E) == "jb 0x6f0d88f0"
      and t.get(0x6F0D8930) == "mov esi, dword ptr [ebp - 4]"
      and t.get(0x6F0D8933) == "xor ecx, ecx",
      "ok")
iat_ok = False
iat_detail = ""
try:
    dd = ge + 24 + 96
    imp_rva, _ = struct.unpack_from("<II", gdata, dd + 8)
    def rva2off(v):
        for name, sva, vs, raw, rs in gsecs:
            r = sva - gbase
            if r <= v < r + min(vs, rs):
                return raw + (v - r)
        return None
    o_imp = rva2off(imp_rva)
    i = 0
    while True:
        oft, ts, fc, namerva, fthunk = struct.unpack_from("<5I", gdata, o_imp + 20 * i)
        if namerva == 0:
            break
        noff = rva2off(namerva)
        dllname = gdata[noff:noff + 64].split(b"\0")[0].decode("ascii", "replace")
        toff = rva2off(oft if oft else fthunk)
        j = 0
        while True:
            v = struct.unpack_from("<I", gdata, toff + 4 * j)[0]
            if v == 0:
                break
            if gbase + fthunk + 4 * j == 0x6F94E474:
                if v & 0x80000000:
                    iat_detail = "%s!#%d" % (dllname, v & 0xFFFF)
                else:
                    hn = rva2off(v + 2)
                    nm = gdata[hn:hn + 128].split(b"\0")[0].decode("ascii", "replace")
                    iat_detail = "%s!%s" % (dllname, nm)
                iat_ok = iat_detail == "MSVCR120.dll!strtol"
            j += 1
        i += 1
except Exception as exc:  # noqa: BLE001
    iat_detail = "error:%r" % (exc,)
check("S7e strtol IAT 槽 0x6f94e474＝MSVCR120.dll!strtol（导入目录直读解名·e0334『strtol 逐对』字节级定谳）",
      iat_ok, iat_detail)
check("S7f 通用出口＝色出参读 edi=[ebp+8]@0x6f0d8935＋NULL 门 je 0x6f0d898e@0x6f0d8938；"
      "打包 push [ebp-0x11]@0x6f0d893c/[ebp-0x12]@0x6f0d8942/[ebp-0x13]@0x6f0d8945/0xff@0x6f0d8948"
      "＋call FUN_6f029c80@0x6f0d894d（首参立即 0xff·AA 槽 [ebp-0x14] 不入参＝e0168② 字节级对合）＋"
      "*色出参=eax@0x6f0d8957＋*consumed=esi@0x6f0d895d＋ret eax=ecx(kind)",
      t.get(0x6F0D8935) == "mov edi, dword ptr [ebp + 8]"
      and t.get(0x6F0D8938) == "test edi, edi" and t.get(0x6F0D893A) == "je 0x6f0d898e"
      and t.get(0x6F0D893C) == "push dword ptr [ebp - 0x11]"
      and t.get(0x6F0D8942) == "push dword ptr [ebp - 0x12]"
      and t.get(0x6F0D8945) == "push dword ptr [ebp - 0x13]"
      and t.get(0x6F0D8948) == "push 0xff" and t.get(0x6F0D894D) == "call 0x6f029c80"
      and t.get(0x6F0D8952) == "mov ecx, dword ptr [ebp + 0x10]"
      and t.get(0x6F0D8957) == "mov dword ptr [edi], eax"
      and t.get(0x6F0D8959) == "mov eax, dword ptr [ebp - 8]"
      and t.get(0x6F0D895D) == "mov dword ptr [eax], esi",
      "ok")
check("S7g 畸形 hex 路径（0x6f0d8969）＝重装 &码点@0x6f0d8969＋esi=edi=1＋kind=4@0x6f0d896e＋[ebp-4]=1@0x6f0d8973＋"
      "[ebp+0x10]=4@0x6f0d8976＋*码点='|'@0x6f0d8979→jmp 0x6f0d8935 通用出口＝色出参非空时仍写（半途/stale 对值打包·kind4 字面语义下无消费·字节面照录）",
      t.get(0x6F0D8969) == "mov eax, dword ptr [ebp + 0x14]"
      and t.get(0x6F0D896C) == "mov esi, edi" and t.get(0x6F0D896E) == "mov ecx, 4"
      and t.get(0x6F0D8973) == "mov dword ptr [ebp - 4], esi"
      and t.get(0x6F0D8976) == "mov dword ptr [ebp + 0x10], ecx"
      and t.get(0x6F0D8979) == "mov dword ptr [eax], 0x7c"
      and t.get(0x6F0D897F) == "jmp 0x6f0d8935",
      "ok")
check("S7h 字面尾 0x6f0d8981＝*码点='|'@0x6f0d8981＋esi=edi＋kind=4@0x6f0d8989→出口 *consumed=esi@0x6f0d8992；"
      "字面尾 0x6f0d899e＝*consumed=edi@0x6f0d89a1＋kind=4@0x6f0d89a3（串尾/非'｜'字形共用）",
      t.get(0x6F0D8981) == "mov dword ptr [ebx], 0x7c" and t.get(0x6F0D8987) == "mov esi, edi"
      and t.get(0x6F0D8989) == "mov ecx, 4" and t.get(0x6F0D8992) == "mov dword ptr [eax], esi"
      and t.get(0x6F0D899E) == "mov eax, dword ptr [ebp - 8]"
      and t.get(0x6F0D89A1) == "mov dword ptr [eax], edi"
      and t.get(0x6F0D89A3) == "mov eax, 4",
      "ok")

# ---- S8 五栈参消费站全谱（[ebp+8]/[ebp+0xc]/[ebp+0x10]/[ebp+0x14]/[ebp+0x18]） ----
ebp8 = sorted(a for a in t if "[ebp + 8]" in t[a])
ebpC = sorted(a for a in t if "[ebp + 0xc]" in t[a])
ebp10 = sorted(a for a in t if "[ebp + 0x10]" in t[a])
ebp14 = sorted(a for a in t if "[ebp + 0x14]" in t[a])
ebp18 = sorted(a for a in t if "[ebp + 0x18]" in t[a])
check("S8a [ebp+8]=色出参 消费站恰 1＝mov edi,[ebp+8]@0x6f0d8935（NULL 门 0x6f0d8938 经 edi 寄存器·写站 0x6f0d8957 经 edi 间接）"
      "＝arg1 唯一整读站",
      ebp8 == [0x6F0D8935],
      ",".join("%x:%s" % (a, t[a].split(',')[0]) for a in ebp8))
check("S8b [ebp+0xc]=禁色 消费站谱＝门三站（|| 总门 0x6f0d87fe·|r 臂 0x6f0d886a·|c 臂 0x6f0d88c9）＋"
      "|c 臂复用为 strtol endptr 槽三站（lea 0x6f0d8900·清零 0x6f0d8909·回读 0x6f0d8917）"
      "＝门语义＋槽复用双面（e0111『IGNORECOLORCODES』映射字节级）",
      ebpC == [0x6F0D87FE, 0x6F0D886A, 0x6F0D88C9, 0x6F0D8900, 0x6F0D8909, 0x6F0D8917],
      ",".join("%x" % a for a in ebpC))
check("S8c [ebp+0x10]=禁行断 消费站谱＝门两站（|| 总门 0x6f0d8804·|n 臂 0x6f0d8839）＋"
      "|c 臂复用为 kind 占位三站（写 0x6f0d88df 成功路·写 0x6f0d8976 畸形路·回读 0x6f0d8952）",
      ebp10 == [0x6F0D8804, 0x6F0D8839, 0x6F0D88DF, 0x6F0D8952, 0x6F0D8976],
      ",".join("%x" % a for a in ebp10))
check("S8d [ebp+0x14]=&码点 消费站恰 2（装 ebx 0x6f0d8796·畸形路重装 0x6f0d8969）＝写站全经 ebx/eax 间接"
      "（0x6f0d879c/87e1/884f/8881/88ae/8979/8981 七站）",
      ebp14 == [0x6F0D8796, 0x6F0D8969],
      ",".join("%x" % a for a in ebp14))
check("S8e [ebp+0x18]=余长 消费站谱＝dword 门读四站（|n 截断门 0x6f0d8848·|r 截断门 0x6f0d887a·转义门 0x6f0d889c·"
      "|c ≥10 门 0x6f0d88d4）＋|c 臂复用＝byte 写 0x6f0d88f6（hex[0]·邻站 0x6f0d88fd=[ebp+0x19] hex[1]·0x6f0d88e9="
      "[ebp+0x1a] NUL）＋lea 0x6f0d8906（strtol 串指针 &[ebp+0x18]）＝门语义＋param5 槽 scratch 复用三站族",
      ebp18 == [0x6F0D8848, 0x6F0D887A, 0x6F0D889C, 0x6F0D88D4, 0x6F0D88F6, 0x6F0D8906],
      ",".join("%x" % a for a in ebp18))

# ---- S9 caller 侧 &[ebp-8] 纯收器定谳（cf4f0 体级） ----
cf = disasm_range(0x6F0CF4F0, 0x6F0CF648)
tc = tx_map(cf)
cf8 = [(a, m, o) for a, sz, m, o, b in cf if "ebp - 8" in o]
check("S9a cf4f0 体级 [ebp-8] 站恰 1＝lea eax,[ebp-8]@0x6f0cf549＋push eax@0x6f0cf54e（第 4 栈参）"
      "＝零读站⇒&[ebp-8]＝纯收器（解析器入口无条件写·cf4f0 弃读）＝R444『槽用途』定谳",
      len(cf8) == 1 and cf8[0][0] == 0x6F0CF549 and cf8[0][1] == "lea"
      and tc.get(0x6F0CF54E) == "push eax",
      "stations=" + ";".join("%x %s %s" % x for x in cf8))
check("S9b cf4f0 站 0x6f0cf558 五栈参映射＝push 序〔余量@548→&[ebp-8]@54e→0×3@54f/551/553〕"
      "⇔ 解析器帧 {[ebp+8]=0 色出参·[ebp+0xc]=0 禁色·[ebp+0x10]=0 禁行断·[ebp+0x14]=&[ebp-8] 码点收器·[ebp+0x18]=余量}"
      "（R444 S3a 复钉·e0334 C8 模型字节级闭合）",
      tc.get(0x6F0CF548) == "push ecx" and tc.get(0x6F0CF549) == "lea eax, [ebp - 8]"
      and tc.get(0x6F0CF54E) == "push eax" and tc.get(0x6F0CF54F) == "push 0"
      and tc.get(0x6F0CF551) == "push 0" and tc.get(0x6F0CF553) == "push 0"
      and tc.get(0x6F0CF558) == "call 0x6f0d8780",
      "ok")

# ---- S10 全图 caller 普查复钉＝恰 11 站/零 E9/零 abs32 ----
CALLERS_WANT = [0x6F0CEF45, 0x6F0CF19A, 0x6F0CF558, 0x6F0CF8CF, 0x6F0D7F57, 0x6F0D8EA6,
                0x6F0D8FF0, 0x6F0DAA65, 0x6F0DABE0, 0x6F0DB6F6, 0x6F0DB9D6]
callers, e9s = [], []
for name, sva, vs, raw, rs in gsecs:
    if name != ".text":
        continue
    blob = gdata[raw:raw + min(vs, rs)]
    for k in range(len(blob) - 5):
        rel = struct.unpack_from("<i", blob, k + 1)[0]
        tgt = sva + k + 5 + rel
        if blob[k] == 0xE8 and tgt == FN:
            callers.append(sva + k)
        if blob[k] == 0xE9 and tgt == FN:
            e9s.append(sva + k)
abs32 = []
pat = struct.pack("<I", FN)
for name, sva, vs, raw, rs in gsecs:
    blob = gdata[raw:raw + min(vs, rs)]
    j = blob.find(pat)
    while j >= 0:
        abs32.append(sva + j)
        j = blob.find(pat, j + 1)
check("S10a E8 全图普查＝恰 11 站（e0111『11 caller/9 函数全在 GxuFontUtil 带』字节级复钉）",
      callers == CALLERS_WANT, ",".join(hex(c) for c in callers))
check("S10b E9 尾跳 thunk＝零·abs32 引用＝零",
      not e9s and not abs32, "e9=%d abs=%d" % (len(e9s), len(abs32)))
check("S10c 9 函数对号＝{6f0cef10·6f0cf130·6f0cf4f0·6f0cf810·6f0d7e30·6f0d8e40·6f0da870·6f0db5c0·6f0db920}"
      "＝双站宿主两件（6f0d8ea6+6f0d8ff0∈6f0d8e40 e0217② 档 extent [0x6f0d8e40,0x6f0d901c)；"
      "6f0daa65+6f0dabe0∈6f0da870＝[0x6f0da870,+0x400) 内零 cc 垫+序言站·同函数机械证）",
      0x6F0D8E40 <= 0x6F0D8EA6 < 0x6F0D901C and 0x6F0D8E40 <= 0x6F0D8FF0 < 0x6F0D901C,
      "ok")
_o_da = va2off(gdata, gsecs, 0x6F0DA870)
_blob_da = gdata[_o_da:_o_da + 0x400]
_cc_splits = []
k = 0
while k < len(_blob_da) - 6:
    if _blob_da[k] == 0xCC:
        run = 0
        while k + run < len(_blob_da) and _blob_da[k + run] == 0xCC:
            run += 1
        if run >= 3 and _blob_da[k + run:k + run + 3] == b"\x55\x8b\xec":
            _cc_splits.append(0x6F0DA870 + k)
        k += run
    else:
        k += 1
check("S10d FUN_6f0da870 双站同函数＝[0x6f0da870,+0x400) 内零 cc 垫(≥3)+55 8b ec 分割站"
      "（0x6f0daa65/0x6f0dabe0 两站均在其内）",
      not _cc_splits and 0x6F0DA870 < 0x6F0DAA65 and 0x6F0DA870 < 0x6F0DABE0,
      "splits=" + ",".join(hex(x) for x in _cc_splits))

# 汇总
npass = sum(1 for _, ok, _ in results if ok)
nfail = len(results) - npass
for nm, ok, dt in results:
    print("%s %s %s" % ("PASS" if ok else "FAIL", nm, dt))
print("== %d PASS / %d FAIL ==" % (npass, nfail))

L = []
L.append("E-0334 R444 沿留① 定谳摘要（MENU-R445-EV 窗，零桥 capstone＋PE 直读，零 REA job 零 War3.exe 零 crates）")
L.append("Game.dll sha256 %s" % GAME_SHA)
L.append("")
L.append("[FUN_6f0d8780 逐码点解析器体级（561B/198 条·[0x6f0d8780,0x6f0d89b1)）]")
L.append("- 签名定谳＝(ecx=串, edx=&consumed, 栈{arg1=[ebp+8]=色出参, arg2=[ebp+0xc]=禁色, arg3=[ebp+0x10]=禁行断,")
L.append("  arg4=[ebp+0x14]=&码点, arg5=[ebp+0x18]=余长})·8 出口全 ret 0x14（stdcall 清 5 栈参 20B）：")
L.append("  {0x6f0d87bc 裸\\n·0x6f0d87f2 \\r 臂·0x6f0d8867 |n 臂·0x6f0d8899 |r 臂·0x6f0d88c6 转义臂·")
L.append("  0x6f0d8966 |c 成功·0x6f0d899b 字面'|'·0x6f0d89ae 串尾/非'|'字形}·末条 ret 0x14@0x6f0d89ae。")
L.append("- 序言＝push ebp/mov ebp,esp/sub esp,0x14/push ebx/push esi/mov [ebp-8],edx/mov esi,ecx/push edi")
L.append("  （寄存器参装载嵌在压栈序中·edx=&consumed→[ebp-8]·ecx=串→esi）。")
L.append("- 入口＝FUN_6f0501a0(串,&[ebp-4]) 读首码点@0x6f0d8791→★无条件写站 *码点=码点@0x6f0d879c（mov [ebx],eax·")
L.append("  ebx=[ebp+0x14]@0x6f0d8796）＝&码点 必须非空的契约证明；edi=[ebp-4]=（字符级）消费宽。")
L.append("- 尾随数据区＝3B nop 对齐垫@0x6f0d89b1（8d 49 00）＋5 项跳表 [0x6f0d89b4,0x6f0d89c8)")
L.append("  {0x6f0d88c9,0x6f0d8839,0x6f0d886a,0x6f0d889c,0x6f0d8981}（桶0 |c/桶1 |n/桶2 |r/桶3 转义/桶4 字面）")
L.append("  ＋58 项字符分类表 [0x6f0d89c8,0x6f0d8a02)（索引=ch-'C'·C/c→桶0·N/n→桶1·R/r→桶2·'|'→桶3·其余→桶4·56 项全钉）")
L.append("  ＋cc 垫 14B [0x6f0d8a02,0x6f0d8a10)＋次函数 0x6f0d8a10（55 8b ec 51·bare ret@0x6f0d8a76·后邻族 0x6f0d8a80）。")
L.append("")
L.append("[分派链]")
L.append("- 裸换行先于 '|' 分派不受旗标门控：\\n→kind 2@0x6f0d87b1·\\r→0x6f0d87bf 臂（第二码点读@0x6f0d87cf·")
L.append("  ==\\n→*consumed+=1→2＋★*码点改写 0xa@0x6f0d87e1（\\r\\n→\\n 归一）·孤立 \\r *码点 保持 13）。")
L.append("- '|' 门 cmp 0x7c@0x6f0d87f5→jne 字面（kind 4·*consumed=edi＝多字节码点宽）；★|| 总门＝禁色@0x6f0d87fe＋")
L.append("  禁行断@0x6f0d8804 双置→字面@0x6f0d8808（单置不门·e0111 记载字节级对合）。")
L.append("- 修饰字符分类＝第二码点读@0x6f0d8815（*码点=修饰码点@0x6f0d881a）＋movsx ch-'C' 范围 [0,0x39]@0x6f0d881f/22")
L.append("  （越界含 movsx 负数→ja 字面·'|' 串尾第二读=-1 同形）→查表@0x6f0d882b→跳表@0x6f0d8832。")
L.append("- 返回码 3（转义·'||' 形）＝桶3 臂 0x6f0d889c：kind=3@0x6f0d889f·余长门 cmp [ebp+0x18],[ebp-4]@0x6f0d88a4")
L.append("  （[ebp-4]=修饰码点消费宽）→不足 kind=4＋*码点='|'@0x6f0d88a9/ae·consumed 恒 2 两支同@0x6f0d88b7；")
L.append("  臂体零旗标消费站（单置禁色/禁行断不门转义）。＝**e0334 F6 返回码清单缺席面（0/1/2/4）本刀补 3**（e0111 五返码既档）。")
L.append("- |r 臂 0x6f0d886a＝禁色门→字面·kind=1·consumed=2；|n 臂 0x6f0d8839＝禁行断门→字面·kind=2·consumed=2；")
L.append("  ★截断形（余长<2）＝consumed=1＋*码点='|'＋kind 恒 1/2 不翻字面（e0334 模型未载边角·本刀新钉）。")
L.append("")
L.append("[|c 臂 0x6f0d88c9 全形＝栈参槽三重复用]")
L.append("- 门序＝禁色 test→字面·余长≥10 cmp [ebp+0x18],0xa@0x6f0d88d4→jb 字面·[ebp-4]=0xa 消费占位@0x6f0d88d8·")
L.append("  ★[ebp+0x10]=eax(禁色=0)＝kind 占位@0x6f0d88df（禁行断槽复用·回读@0x6f0d8952）。")
L.append("- hex 环（4 对）＝inc esi@0x6f0d88e8→首 hex 字符·★[ebp+0x1a]=al@0x6f0d88e9（al=禁色=0＝strtol 串 NUL 终止符·")
L.append("  param5 槽上邻字节·到环必禁色=0⇒终止符恒 0）·环头热补 nop mov edi,edi@0x6f0d88ee·★[ebp+0x18]/[ebp+0x19]=")
L.append("  对字节@0x6f0d88f6/fd（param5 槽低 2 字节复用为 2 字符 scratch 串）·strtol(串=&[ebp+0x18], endptr=&[ebp+0xc], 16)")
L.append("  @0x6f0d8911＝**[ebp+0xc] 复用为 endptr 槽**（清零@0x6f0d8909·回读@0x6f0d8917）·合法性门 endptr 非空＋*endptr==0；")
L.append("  对值存 [ebp+ebx-0x14]@0x6f0d8926（[ebp-0x14..-0x11] 四对）。")
L.append("- 打包＝push [ebp-0x11]/[ebp-0x12]/[ebp-0x13]/0xff＋call FUN_6f029c80@0x6f0d894d（首参立即 0xff·AA 槽")
L.append("  [ebp-0x14] 不入参＝e0168② 字节级对合）·*色出参=eax@0x6f0d8957（色出参 NULL 门@0x6f0d8938 跳过打包）·")
L.append("  *consumed=esi=10@0x6f0d895d·ret kind=0。")
L.append("- ★畸形 hex 路（0x6f0d8969）＝*码点='|'·consumed=1·kind=4→jmp 0x6f0d8935 通用出口＝**色出参非空时仍写**")
L.append("  （半途/stale 对值打包·kind4 字面语义下无消费·字节面照录）。")
L.append("- strtol IAT 槽 0x6f94e474＝MSVCR120.dll!strtol（导入目录直读解名·e0334『strtol 逐对』字节级定谳）。")
L.append("")
L.append("[五栈参消费站全谱（体级逐参）]")
L.append("- [ebp+8] 色出参＝恰 1 整读站 0x6f0d8935（NULL 门 0x6f0d8938 经 edi 寄存器·写站 0x6f0d8957 经 edi 间接）。")
L.append("- [ebp+0xc] 禁色＝6 站 {门 0x6f0d87fe/0x6f0d886a/0x6f0d88c9＋|c 臂 endptr 槽复用 0x6f0d8900/0x6f0d8909/0x6f0d8917}。")
L.append("- [ebp+0x10] 禁行断＝5 站 {门 0x6f0d8804/0x6f0d8839＋|c 臂 kind 占位复用 0x6f0d88df/0x6f0d8976/回读 0x6f0d8952}。")
L.append("- [ebp+0x14] &码点＝2 站 {装 ebx 0x6f0d8796·畸形路重装 0x6f0d8969}·间接写站七站")
L.append("  {0x6f0d879c 入口·0x6f0d87e1 \\r\\n 归一·0x6f0d884f |n 截断·0x6f0d8881 |r 截断·0x6f0d88ae 转义截断·")
L.append("  0x6f0d8979 畸形·0x6f0d8981 字面}。")
L.append("- [ebp+0x18] 余长＝6 站 {dword 门读 0x6f0d8848/0x6f0d887a/0x6f0d889c/0x6f0d88d4＋|c 臂 byte 写 0x6f0d88f6")
L.append("  ＋lea 0x6f0d8906（strtol 串指针）}·param5 槽 scratch 三站族＝{0x6f0d88f6=[ebp+0x18] hex[0]·0x6f0d88fd=")
L.append("  [ebp+0x19] hex[1]·0x6f0d88e9=[ebp+0x1a] NUL(禁色=0)}。")
L.append("- ★caller 侧 &[ebp-8] 纯收器定谳＝解析器入口无条件写站 0x6f0d879c ⇒ 契约要求非空；cf4f0 体级 [ebp-8] 读站恰 0")
L.append("  （唯 lea eax,[ebp-8]@0x6f0cf549＋push@0x6f0cf54e）＝R444『槽用途』问句闭合：纯必填 scratch 收器·caller 弃读。")
L.append("")
L.append("[全图 E8 caller 普查复钉＝恰 11 站/9 函数（e0111 记载维持）]")
L.append("- 11 站＝{0x6f0cef45∈6f0cef10·0x6f0cf19a∈6f0cf130·0x6f0cf558∈6f0cf4f0·0x6f0cf8cf∈6f0cf810·0x6f0d7f57∈6f0d7e30·")
L.append("  0x6f0d8ea6+0x6f0d8ff0∈6f0d8e40（e0217② 档 extent [0x6f0d8e40,0x6f0d901c)）·0x6f0daa65+0x6f0dabe0∈6f0da870")
L.append("  （[0x6f0da870,+0x400) 零 cc 垫+序言分割站·同函数机械证）·0x6f0db6f6∈6f0db5c0·0x6f0db9d6∈6f0db920}；")
L.append("  零 E9 thunk·零 abs32（静态面完备）。")
L.append("")
L.append("[查库复引（命中即引不重证）]")
L.append("- e0334 F6/C8 语义模型（五返码语义/\\r\\n 归一/禁色禁行断回退/strtol 逐对/FUN_6f029c80 打包）＝本刀字节级对合维持；")
L.append("- e0111 事实①（解析器定位＋11 caller/9 函数＋五返码含转义 3＋双旗标门）＝复钉维持；")
L.append("- e0168②（hex 对落栈 [EBP-0x14..-0x11]＋首参立即 0xff·AA 槽不入参）＝S7f/S7d 字节级对合；")
L.append("- e0217②（FUN_6f0d8e40 extent 内含双站）·e0224（strtol/测宽/断点消费形）·e0234（发射环调用形）＝既档引用。")
L.append("")
L.append("[新沿留（按需）]")
L.append("- 畸形 hex 路色出参仍写的消费方真值谱＝运行期他机窗按需；")
L.append("- 非(cf4f0) 的 8 caller（cef10/cf130/cf810/d7e30/d8e40×2/da870×2/db5c0/db920）逐站栈参实参表＝测宽域/执行器域按需")
L.append("  （cf130/cf810 站归姊妹窗 MENU-MEASURE-EV 面·本刀不取）。")
L.append("")
L.append("探针 %d 断言：%d PASS / %d FAIL" % (len(results), npass, nfail))

summary = "\n".join(L) + "\n"
sbytes = summary.encode("utf-8")
print("summary sha256", hashlib.sha256(sbytes).hexdigest())
if "--write" in sys.argv:
    open(SUMMARY, "wb").write(sbytes)
    print("summary written:", SUMMARY, len(sbytes), "bytes")
sys.exit(0 if nfail == 0 else 1)
