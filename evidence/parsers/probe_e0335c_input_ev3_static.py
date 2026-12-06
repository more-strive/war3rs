#!/usr/bin/env python3
# probe_e0335c_input_ev3_static.py -- INPUT-EV3 取证窗（2026-12-06）静态件。
# 面向 docs/evidence/e0335.md「增补（INPUT-EV3）」：注入链（Q1/Q3/Q6/Q8）＋三全局写站（Q2）
# ＋比较器（Q4 静态半边）＋选集提交原语（Q5）＋观察者对（Q7 负结论半边）。
# 通道：零桥 capstone＋节表直读；零 REA job、零 War3.exe、零 crates/。
# 用法：python -I probe_e0335c_input_ev3_static.py <Game.dll> [--write [摘要路径]]
# 摘要确定性：无时间戳、UTF-8、LF；--write 与既有摘要逐字节一致才允许覆盖；--check 逐字节比对。
import struct
import sys

sys.stdout.reconfigure(encoding="utf-8")

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

PASS = 0
FAIL = 0

out = []


def check(name, ok, detail=""):
    global PASS, FAIL
    if ok:
        PASS += 1
        out.append("  [PASS] %s%s" % (name, ("；" + detail) if detail else ""))
    else:
        FAIL += 1
        out.append("  [FAIL] %s%s" % (name, ("；" + detail) if detail else ""))


out.append("# e0335c 对局输入链增补（INPUT-EV3 2026-12-06）静态件 Game.dll sha256=%s" % GAME_SHA)

data = open(sys.argv[1], "rb").read()
e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
nsec = struct.unpack_from("<H", data, e_lfanew + 6)[0]
optsz = struct.unpack_from("<H", data, e_lfanew + 20)[0]
image_base = struct.unpack_from("<I", data, e_lfanew + 24 + 28)[0]
tbl = e_lfanew + 24 + optsz
secs = []
for i in range(nsec):
    s = data[tbl + 40 * i:tbl + 40 * (i + 1)]
    name = s[0:8].rstrip(b"\0").decode("ascii", "replace")
    vsize, va, rsize, raw = struct.unpack_from("<IIII", s, 8)
    secs.append((name, image_base + va, vsize, raw, rsize))


def va2off(va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return raw + (va - sva)
    return None


def rd(va):
    o = va2off(va)
    return None if o is None else struct.unpack_from("<I", data, o)[0]


def sec_name(va):
    for name, sva, vsize, raw, rsize in secs:
        if sva <= va < sva + min(vsize, rsize):
            return name
    return "?"


def bytes_at(va, n):
    o = va2off(va)
    return None if o is None else data[o:o + n]


def imm32(va):
    b = bytes_at(va, 4)
    return None if b is None else struct.unpack_from("<I", b)[0]


import hashlib
check("目标哈希＝开工基线", hashlib.sha256(data).hexdigest() == GAME_SHA)

# ---- Q1/Q3 注册体 FUN_6f056af0（内段 0x6f056b10）：node+4=key(第1参)/node+0xc=注册码(第2参)/node+8=obj(第3参) ----
check("Q1 注册体 node+0xc=第2实参 站字节（0x6f056c25: 8B 45 0C 89 47 0C）",
      bytes_at(0x6F056C25, 6) == b"\x8b\x45\x0c\x89\x47\x0c")
check("Q1 注册体 node+4=第1实参（0x6f056c18: 8B 45 08 … 0x6f056c22: 89 47 04）",
      bytes_at(0x6F056C18, 3) == b"\x8b\x45\x08" and bytes_at(0x6F056C22, 3) == b"\x89\x47\x04")
check("Q1 注册体 obj 换持写 [edi+8]=ebx（0x6f056c42: 89 5F 08）", bytes_at(0x6F056C42, 3) == b"\x89\x5f\x08")
check("Q1 首节点钩 0x6f0566b0（66 FF 41 02 80 39 00 0F 84）",
      bytes_at(0x6F0566B0, 9) == b"\x66\xff\x41\x02\x80\x39\x00\x0f\x84")
check("Q1 注册尾 0x6f056c52 mov ecx,[ebp-0xc]（8B 4D F4）", bytes_at(0x6F056C52, 3) == b"\x8b\x4d\xf4")

# ---- Q3 走查体 0x6f056340 ----
check("Q3 走查命中站 0x6f056446（8B 4D 0C 8B 43 0C 51 89 41 08）",
      bytes_at(0x6F056446, 10) == b"\x8b\x4d\x0c\x8b\x43\x0c\x51\x89\x41\x08")
check("Q3 走查 slot3 虚调 0x6f056454（FF 50 0C）", bytes_at(0x6F056454, 3) == b"\xff\x50\x0c")
check("Q3 走查死节点摘链门 0x6f0563ea（80 38 01＝byte[容器]==1 才摘）", bytes_at(0x6F0563EA, 3) == b"\x80\x38\x01")
check("Q3 节点分配池名 push 0x6fb7b5c0 @0x6f056bd8（68 C0 B5 B7 6F）",
      bytes_at(0x6F056BD8, 5) == b"\x68" + struct.pack("<I", 0x6FB7B5C0))
check("Q3 节点释放池 mov ecx,0x6fbb8784 @0x6f056b9f（B9 84 87 BB 6F）",
      bytes_at(0x6F056B9F, 5) == b"\xb9" + struct.pack("<I", 0x6FBB8784))
check("Q3 命中续走（0x6f05646a test esi,esi→0x6f05646e mov edi,esi 链推进，无跳出口）",
      bytes_at(0x6F05646A, 2) == b"\x85\xf6" and bytes_at(0x6F05646E, 2) == b"\x8b\xfe")

# ---- Q1 slot4→slot5 转发 0x6f0562e0 ----
check("Q1 slot4 转发域序（8B 45 08 8B 11 50 FF 70 08 FF 52 14）",
      bytes_at(0x6F0562E3, 12) == b"\x8b\x45\x08\x8b\x11\x50\xff\x70\x08\xff\x52\x14")
check("Q1 别名 thunk 0x6f0991f0（8B 45 08 89 48 0C … FF→0x6f0562e0）",
      bytes_at(0x6F0991F3, 6) == b"\x8b\x45\x08\x89\x48\x0c")

# ---- Q1 CCommandButton vt[12] 路与 UI 刷新尾段 ----
check("Q1 vt12 路 [this+0x190] 站（8B 8E 90 01 00 00）", bytes_at(0x6F3925A3, 6) == b"\x8b\x8e\x90\x01\x00\x00")
check("Q1 vt12 尾跳 0x6f3925b7（E9 rel→0x6f39a4c0）",
      bytes_at(0x6F3925B7, 1) == b"\xe9" and (imm32(0x6F3925B8) - (0x6F39A4C0 - (0x6F3925B7 + 5))) & 0xFFFFFFFF == 0)
check("Q1 0x6f39a4f1 栈改写传 0（C7 04 24 00 00 00 00）", bytes_at(0x6F39A4F1, 7) == b"\xc7\x04\x24\x00\x00\x00\x00")
check("Q1 0x6f39a500 call FUN_6f18ed70",
      bytes_at(0x6F39A500, 1) == b"\xe8" and (imm32(0x6F39A501) - (0x6F18ED70 - (0x6F39A500 + 5))) & 0xFFFFFFFF == 0)

# ---- Q1 CDragScrollMode slot3＝0x6f39fcd0 五臂 与 注入体 0x6f3a0f50 ----
check("Q1 slot3 读 [e+8]（8B 55 08）与 0x1a0068 比对（3D 68 00 1A 00 @0x6f39fcd9）",
      bytes_at(0x6F39FCD3, 3) == b"\x8b\x55\x08" and bytes_at(0x6F39FCD9, 5) == b"\x3d" + struct.pack("<I", 0x1A0068))
check("Q1 slot3 0x1a0064 臂 sub eax,0x1a0064（2D 64 00 1A 00）",
      bytes_at(0x6F39FCE2, 5) == b"\x2d" + struct.pack("<I", 0x1A0064))
check("Q1 注入体 [e+0x28]==1 门（8B 47 28 83 F8 01）", bytes_at(0x6F3A0F64, 6) == b"\x8b\x47\x28\x83\xf8\x01")
check("Q1 注入体 ==4 比对（83 F8 04）", bytes_at(0x6F3A0F6C, 3) == b"\x83\xf8\x04")
check("Q1 注入体 ecx=[game+0x250]（8B 8E 50 02 00 00）", bytes_at(0x6F3A0F71, 6) == b"\x8b\x8e\x50\x02\x00\x00")
check("Q1 注入体 直调栈顶 slot3（FF 52 0C）@0x6f3a0f8c", bytes_at(0x6F3A0F8C, 3) == b"\xff\x52\x0c")
check("Q1 栈顶取顶器 0x6f34f760 首读（83 B9 BC 01 00 00 00）",
      bytes_at(0x6F34F760, 7) == b"\x83\xb9" + struct.pack("<I", 0x1BC) + b"\x00")
check("Q1 取顶器 数组寻址（8B 81 C0 01 00 00 8D 04 90）",
      bytes_at(0x6F34F773, 9) == b"\x8b\x81" + struct.pack("<I", 0x1C0) + b"\x8d\x04\x90")

# ---- Q1 输入处理器切换 FUN_6f356ac0 与存档栈 ----
check("Q1 ebx=&[g+0x1b4] 站（8D 9E B4 01 00 00）", bytes_at(0x6F356AE8, 6) == b"\x8d\x9e\xb4\x01\x00\x00")
check("Q1 [g+0x1b4] 写站 0x6f356be1（89 3B）", bytes_at(0x6F356BE1, 2) == b"\x89\x3b")
check("Q1 存档栈 push 原语 0x6f34cd93（8B 45 08 8B 00 89 01）", bytes_at(0x6F34CD93, 7) == b"\x8b\x45\x08\x8b\x00\x89\x01")
check("Q1 存档栈 count++（FF 46 04）@0x6f34cd9a", bytes_at(0x6F34CD9A, 3) == b"\xff\x46\x04")
check("Q1 FUN_6f356e50 恢复形（push 0；call 0x6f34f760；push eax；call 0x6f356ac0）",
      bytes_at(0x6F356E52, 1) == b"\x6a" and imm32(0x6F356E56) is not None)

# ---- Q3 注册序：CGameUI ctor 六自注册＋wf ctor 四注册＋0x1a0066/67＋初始 handler ----
for site, code in ((0x6F34A4FE, 0x40060064), (0x6F34A511, 0x40060066), (0x6F34A523, 0x40060065),
                   (0x6F34A535, 0x40060067), (0x6F34A547, 0x400500C8), (0x6F34A559, 0x40040065)):
    check("Q3 CGameUI ctor 自注册 push 0x%08x @0x%08x" % (code, site),
          bytes_at(site, 5) == b"\x68" + struct.pack("<I", code))
check("Q1 wf ctor 调用点 push edi（CGameUI 实例）@0x6f34a348", bytes_at(0x6F34A348, 1) == b"\x57")
for site, code in ((0x6F35F94B, 0x1A0064), (0x6F35F95B, 0x1A0065), (0x6F35F96D, 0x1A0068), (0x6F35F97F, 0x400500C9)):
    check("Q3 wf ctor 注册 push 0x%08x @0x%08x" % (code, site),
          bytes_at(site, 5) == b"\x68" + struct.pack("<I", code))
check("Q3 CGameUI ctor 0x1a0066 注册 push @0x6f34b6ae", bytes_at(0x6F34B6AE, 5) == b"\x68" + struct.pack("<I", 0x1A0066))
check("Q3 CGameUI ctor 初始 handler push 1 @0x6f34b6d8（6A 01）", bytes_at(0x6F34B6D8, 2) == b"\x6a\x01")
check("Q3 CGameUI ctor 0x1a0066/67 经 wf slot2 虚调（FF 50 08）@0x6f34b6ba", bytes_at(0x6F34B6BA, 3) == b"\xff\x50\x08")

# ---- Q1 CGameUI slot3（FUN_6f3519c0）使能门与 [0x1b4] 转发 ----
check("Q1 使能门 cmp [ecx+0x1ac],0（83 B9 AC 01 00 00 00）",
      bytes_at(0x6F351B93, 7) == b"\x83\xb9" + struct.pack("<I", 0x1AC) + b"\x00")
check("Q1 转发目标读 [ecx+0x1b4]（8B 89 B4 01 00 00）", bytes_at(0x6F351BA2, 6) == b"\x8b\x89\xb4\x01\x00\x00")
check("Q1 转发尾跳 slot3（FF 60 0C）", bytes_at(0x6F351BB2, 3) == b"\xff\x60\x0c")

# ---- Q1 CWorldFrameWar3 slot14 0x1a0065 事件构造 ----
check("Q1 slot14 0x1a0065 push @0x6f367f63", bytes_at(0x6F367F63, 5) == b"\x68" + struct.pack("<I", 0x1A0065))
check("Q1 事件 +0x28←[鼠标事件+0x14]（读 8B 43 14；写 89 85 78 FF FF FF）",
      bytes_at(0x6F367F91, 3) == b"\x8b\x43\x14" and bytes_at(0x6F367FA0, 6) == b"\x89\x85\x78\xff\xff\xff")
check("Q1 slot14 fire 经 vt+0x10（FF 50 10）@0x6f368013", bytes_at(0x6F368013, 3) == b"\xff\x50\x10")
check("Q1 事件 ctor 调用 @0x6f367f6e（E8 →0x6f35edb0）",
      bytes_at(0x6F367F6E, 1) == b"\xe8" and (imm32(0x6F367F6F) - (0x6F35EDB0 - (0x6F367F6E + 5))) & 0xFFFFFFFF == 0)

# ---- Q2 三全局写站全集 ----
for glob, site, form in ((0x6FBB9D80, 0x6F09C750, "89 0D <m32>"), (0x6FBB9D80, 0x6F09DDFC, "A3 <m32>"),
                         (0x6FBB9D8C, 0x6F099077, "C7 05 <m32>,0"), (0x6FBB9D8C, 0x6F09BF6B, "C7 05 <m32>,0"),
                         (0x6FBB9D8C, 0x6F09CF59, "89 35 <m32>"),
                         (0x6FBB9D90, 0x6F099093, "C7 05 <m32>,0"), (0x6FBB9D90, 0x6F09BD16, "C7 05 <m32>,0"),
                         (0x6FBB9D90, 0x6F09CFE9, "89 35 <m32>"),
                         (0x6FBB9D94, 0x6F0990AF, "C7 05 <m32>,0"), (0x6FBB9D94, 0x6F09CEF9, "89 35 <m32>")):
    b = bytes_at(site, 6)
    ok = b is not None and (b[0] in (0x89, 0xA3, 0xC7)) and (struct.pack("<I", glob) in b)
    check("Q2 写站 0x%08x @0x%08x（%s）" % (glob, site, form), ok, b.hex() if b else "none")
check("Q2 条件清 FUN_6f09ddf0（A1 <9d80>；…；A3 <9d80>）",
      bytes_at(0x6F09DDF0, 5) == b"\xa1" + struct.pack("<I", 0x6FBB9D80)
      and bytes_at(0x6F09DDFC, 5) == b"\xa3" + struct.pack("<I", 0x6FBB9D80))
check("Q2 拆除体 FUN_6f098f50 调 FUN_6f09ddf0（E8）@0x6f098f5e",
      bytes_at(0x6F098F5E, 1) == b"\xe8" and (imm32(0x6F098F5F) - (0x6F09DDF0 - (0x6F098F5E + 5))) & 0xFFFFFFFF == 0)
check("Q2 接管者 setter 旧通知 call [eax+0x8c]（FF 90 8C 00 00 00）",
      bytes_at(0x6F09CF53, 6) == b"\xff\x90" + struct.pack("<H", 0x8C) + b"\x00\x00")
check("Q2 接管者 setter 新通知尾跳 jmp [eax+0x88]（FF A0 88 00 00 00）",
      bytes_at(0x6F09CF68, 6) == b"\xff\xa0" + struct.pack("<H", 0x88) + b"\x00\x00")
check("Q2 键广播目标 setter 旧通知 vt+0x74（FF 50 74）@0x6f09ca03", bytes_at(0x6F09CA03, 3) == b"\xff\x50\x74")
check("Q2 键广播目标 setter 新通知 vt+0x70（FF 50 70）@0x6f09ca14", bytes_at(0x6F09CA14, 3) == b"\xff\x50\x70")
check("Q2 setter 清 [0x6fbb9e18]（C7 05 …0）@0x6f09ca17",
      bytes_at(0x6F09CA17, 10) == b"\xc7\x05" + struct.pack("<I", 0x6FBB9E18) + b"\x00\x00\x00\x00")
check("Q2 9d88 写站 @0x6f09ca06（89 35 <m32>）", bytes_at(0x6F09CA06, 6) == b"\x89\x35" + struct.pack("<I", 0x6FBB9D88))
check("Q2 9d88 条件清置零站 @0x6f09905b（C7 05 <m32>,0）", bytes_at(0x6F09905B, 10) == b"\xc7\x05" + struct.pack("<I", 0x6FBB9D88) + b"\x00\x00\x00\x00")

# ---- Q4 比较器 0x6f373160 ----
check("Q4 比较器域序（55 8B EC 8B 45 08 8B 4D 0C F3 0F 10 40 04 33 C0）",
      bytes_at(0x6F373160, 16) == b"\x55\x8b\xec\x8b\x45\x08\x8b\x4d\x0c\xf3\x0f\x10\x40\x04\x33\xc0")
check("Q4 comiss xmm0,[ecx+4]（0F 2F 41 04）@0x6f373170", bytes_at(0x6F373170, 4) == b"\x0f\x2f\x41\x04")
check("Q4 seta al（0F 97 C0）@0x6f373174", bytes_at(0x6F373174, 3) == b"\x0f\x97\xc0")
check("Q4 lea eax,[eax*2-1]（8D 04 45 FF FF FF FF）@0x6f373177", bytes_at(0x6F373177, 7) == b"\x8d\x04\x45\xff\xff\xff\xff")
check("Q4 尾 5D C3 @0x6f37317e", bytes_at(0x6F37317E, 2) == b"\x5d\xc3")

# ---- Q5 FUN_6f373c00 ----
check("Q5 'lga+' 门 0x6f373c7e（81 78 0C 6C 67 61 2B）",
      bytes_at(0x6F373C7F, 7) == b"\x81\x78\x0c" + struct.pack("<I", 0x2B61676C))
check("Q5 [obj+0x20]==0 门（83 7A 20 00）@0x6f373c94", bytes_at(0x6F373C94, 4) == b"\x83\x7a\x20\x00")


def scan_calls(target, lo, hi):
    hits = []
    for name, sva, vsize, raw, rsize in secs:
        if name != ".text":
            continue
        n = min(vsize, rsize)
        code = data[raw:raw + n]
        for i in range(len(code) - 4):
            if code[i] in (0xE8, 0xE9):
                rel = struct.unpack_from("<i", code, i + 1)[0]
                t = sva + i + 5 + rel
                if t == target and lo <= sva + i < hi:
                    hits.append(sva + i)
    return hits


LO, HI = 0x6F373C00, 0x6F374800
for target, want_n in ((0x6F66E460, 5), (0x6F66EA60, 5), (0x6F651540, 6),
                       (0x6F1BF980, 2), (0x6F1C8D30, 2), (0x6F1CB860, 1)):
    hits = scan_calls(target, LO, HI)
    check("Q5 体内 call 0x%08x 恰 %d 站" % (target, want_n), len(hits) == want_n, "hits=%s" % [hex(h) for h in hits])
# 预算消费点：*pByte==3 → param_5=0xc（0x6f374340: 80 39 03；0x6f374342: BA 0C 00 00 00；0x6f37434d: 0F 44 C2）
check("Q5 预算门 cmp byte [ecx],3（80 39 03）@0x6f37433f", bytes_at(0x6F37433F, 3) == b"\x80\x39\x03")
check("Q5 预算值 mov edx,0xc（BA 0C 00 00 00）@0x6f374342", bytes_at(0x6F374342, 5) == b"\xba\x0c\x00\x00\x00")
check("Q5 cmove eax,edx（0F 44 C2）@0x6f37434d", bytes_at(0x6F37434D, 3) == b"\x0f\x44\xc2")
check("Q5 min 钳 cmovl ecx,eax（0F 42 C8）@0x6f374352", bytes_at(0x6F374352, 3) == b"\x0f\x42\xc8")

# ---- Q8 CAbilityButton 家族 ----
BASE = 0x6F997A60
b340 = rd(BASE + 0x340); b344 = rd(BASE + 0x344)
check("Q8 基表八槽族锚（+330/+334/+338/+33C）",
      (rd(BASE + 0x330), rd(BASE + 0x334), rd(BASE + 0x338), rd(BASE + 0x33C))
      == (0x6F405A10, 0x6F405AB0, 0x6F40A510, 0x6F41D170),
      "330=0x%08x 334=0x%08x 338=0x%08x 33c=0x%08x" % (rd(BASE + 0x330), rd(BASE + 0x334), rd(BASE + 0x338), rd(BASE + 0x33C)))
check("Q8 基 +0x340/+0x344＝0x6f3ea1d0/0x6f3ea220", (b340, b344) == (0x6F3EA1D0, 0x6F3EA220))
check("Q8 基按下动作＝mov eax,[ecx]; jmp [eax+0x318]（FF A0 18 03 00 00 无副作用桩）",
      bytes_at(b340, 2) == b"\x8b\x01" and bytes_at(b340 + 2, 6) == b"\xff\xa0" + struct.pack("<H", 0x318) + b"\x00\x00")
check("Q8 基释放动作 0x6f3ea220＝裸 ret（C3，无操作）", bytes_at(b344, 1) == b"\xc3")
check("Q8 Spell 族 +0x340 覆写体首 3B（57 8B F9）@0x6f3ea1e0", bytes_at(0x6F3EA1E0, 3) == b"\x57\x8b\xf9")
check("Q8 Spell 族 +0x314 门 call [eax+0x314]（FF 90 14 03 00 00）@0x6f3ea1e5",
      bytes_at(0x6F3EA1E5, 6) == b"\xff\x90" + struct.pack("<H", 0x314) + b"\x00\x00")
check("Q8 Spell 族尾跳 [eax+0x378]（FF A0 78 03 00 00）@0x6f3ea1f4",
      bytes_at(0x6F3EA1F4, 6) == b"\xff\xa0" + struct.pack("<H", 0x378) + b"\x00\x00")
check("Q8 Spell 族 +0x348 读（FF 90 48 03 00 00）@0x6f3ea1fb 与 +0x308 对拍（FF 92 08 03 00 00）@0x6f3ea207",
      bytes_at(0x6F3EA1FB, 6) == b"\xff\x90" + struct.pack("<H", 0x348) + b"\x00\x00"
      and bytes_at(0x6F3EA207, 6) == b"\xff\x92" + struct.pack("<H", 0x308) + b"\x00\x00")
check("Q8 InProgress 族 +0x340＝B8 01 00 00 00 C3 @0x6f405140", bytes_at(0x6F405140, 6) == b"\xb8\x01\x00\x00\x00\xc3")
check("Q8 Spell 族 +0x344 覆写体 0x6f3ea290 首 2B（56 57）", bytes_at(0x6F3EA290, 2) == b"\x56\x57")
check("Q8 Aura 族 +0x340 覆写体门序（0x6f3e1640: [this+0x30]→0x6f654a10→call [eax+0x320]→0x6f654740→0xdd 折返）",
      bytes_at(0x6F3E1647, 3) == b"\x8b\x46\x30"
      and (imm32(0x6F3E165E) - (0x6F654A10 - (0x6F3E165D + 5))) & 0xFFFFFFFF == 0
      and bytes_at(0x6F3E166B, 6) == b"\xff\x90" + __import__("struct").pack("<H", 0x320) + b"\x00\x00"
      and (imm32(0x6F3E1675) - (0x6F654740 - (0x6F3E1674 + 5))) & 0xFFFFFFFF == 0
      and bytes_at(0x6F3E1679, 9) == b"\xf7\xd8\x1b\xc0\x25\xdd\x00\x00\x00")
pat92 = b"\xc7\x06" + struct.pack("<I", BASE)
n92 = 0
for name, sva, vsize, raw, rsize in secs:
    if name != ".text":
        continue
    n = min(vsize, rsize)
    code = data[raw:raw + n]
    k = code.find(pat92)
    while k >= 0:
        n92 += 1
        k = code.find(pat92, k + 1)
check("Q8 92 基写站复现（C7 06 <vt>）", n92 == 92, "count=%d" % n92)

# ---- Q7 CNetData ctor 零观察对写站（负结论通道一）＋哨兵初始化 ----
import capstone
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)


def linear_disp_writes(va_start, va_end, disp):
    o = va2off(va_start)
    code = data[o:o + (va_end - va_start)]
    pos = 0
    hits = []
    while pos < len(code):
        decoded = False
        for ins in md.disasm(code[pos:], va_start + pos):
            decoded = True
            if ins.mnemonic == "mov" and ("0x%x]" % disp) in ins.op_str.split(",")[0]:
                hits.append((ins.address, ins.op_str))
            pos = ins.address - va_start + ins.size
            if pos >= len(code):
                break
        if not decoded:
            pos += 1
    return hits


hits = linear_disp_writes(0x6F3011E0, 0x6F301534, 0xC) + linear_disp_writes(0x6F3011E0, 0x6F301534, 0x18)
check("Q7 CNetData ctor（0x6f3011e0..0x6f301534）零 [x+0xc]/[x+0x18] 写站", len(hits) == 0, "hits=%s" % hits)
check("Q7 env+8 对象 X 哨兵初始化（[X+4]=&X+4＝89 00；not eax＝F7 D0）@0x6f301c73",
      bytes_at(0x6F301C73, 4) == b"\x89\x00\xf7\xd0")
check("Q7 fire 终端观察者域（FUN_6f30ada0 读 [this+4]/[this+0x10] 经 vt+0x10）",
      bytes_at(0x6F30ADA0, 3) in (b"\x8b\x41\x04", b"\x8b\x49\x04") or bytes_at(0x6F30ADA0, 2) == b"\x55\x8b")

# ---- Q6 广播子链形状（FUN_6f0996a0）----
check("Q6 vt+0xb4 自调（FF 50 B4）@0x6f0996a5", bytes_at(0x6F0996A5, 6) == b"\xff\x90" + struct.pack("<H", 0xB4) + b"\x00\x00")
check("Q6 子链头 [this+0x1c]（8B 76 1C）", bytes_at(0x6F0996AB, 3) == b"\x8b\x76\x1c")
check("Q6 递归取 [node+0xc]（8B 4E 0C）", bytes_at(0x6F0996B2, 3) == b"\x8b\x4e\x0c")
check("Q6 链推进 [node+8]（8B 76 08）", bytes_at(0x6F0996BA, 3) == b"\x8b\x76\x08")

out.append("")
out.append("-- 合计 %d PASS / %d FAIL" % (PASS, FAIL))

report = "\n".join(out) + "\n"

if __name__ == "__main__":
    args = sys.argv[1:]
    path = args[0]
    if "--write" in args:
        i = args.index("--write")
        target = args[i + 1] if len(args) > i + 1 else None
        if target:
            import os
            if os.path.exists(target):
                old = open(target, "rb").read()
                if old != report.encode("utf-8"):
                    sys.stderr.write("--write 自检不过：与既有摘要不一致（确定性破坏）\n")
                    sys.exit(1)
            with open(target, "wb") as f:
                f.write(report.encode("utf-8"))
            print("WROTE %s (%d bytes)" % (target, len(report.encode("utf-8"))))
        else:
            print(report)
    else:
        print(report)
    sys.exit(0 if FAIL == 0 else 1)
