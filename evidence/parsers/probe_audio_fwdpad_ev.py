# -*- coding: utf-8 -*-
# AUDIO-FWDPAD-EV 探针（audio 台账轮 109·probe_audio_fwdpad_ev.py）：e0291 轮 108 沿留移交①
# ＝0x6f107f80 转发垫五站宿主归容（第五站 0x6f10ab5c 域窗按需）
# ＝S0 基线＋轮 99..108 PIN 链 import（probe_audio_notifchain3_ev←notifchain2←notifchain←
#   shorttag←poolget←pooldeep←regchain2←…）
# ＝S1 五站宿主归容总表：wrapper census 五站（轮 108 S4 live join）＋逐站 host_of 机读
#   归容 {0x6f0f34ac∈0x6f0f3470/0x6f0f34fc∈0x6f0f34c0/0x6f0f354c∈0x6f0f3510/0x6f0f359c∈
#   0x6f0f3560（轮 108 事实⑤ join）/0x6f10ab5c∈0x6f10ab20（本窗新钉）}＋五宿主形态 PIN
# ＝S2 第五宿主 0x6f10ab20 own-body extent PIN（71B/22 ret_cc9 pre_cc12）＋边界墙
#   （前 cc12→0x6f10aaf0 尾/后 cc9→0x6f10ab70 经典序言）＋体带四件＋e0250 插入原语既档 join
# ＝S3 22 条 SEQ 逐句落档＋机械解＝同族模板第五件（双域装载栈对/双 −1 哨兵/
#   ecx=[0x6fbc5fb0]/push 0 变体·装配反转）
# ＝S4 装配形对拍＝五体 push 序机读（四件 (实参,&对,const)／第五件 (0,&对,实参) 反转）＋
#   masked 形五 distinct＋caller 谱（0x6f0f3350 slot17 包装体既档 join/孪生 join/
#   0x6f0f23b0 新登记/0x6f0f34c0 与 0x6f10ab20 静态三通道零引用）
# ＝S5 转发垫 0x6f107f80 轮 108 PIN live join
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-fwdpad-ev-r109/（gen_probe.py 自 Game.dll 机械读数注入零手抄）；
#   --write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_notifchain3_ev as P108  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-fwdpad-ev.txt")
NL = chr(10)

R96 = P108.R96
rb = R96.rb
CENSUS = P108.R96.CENSUS if hasattr(P108.R96, "CENSUS") else P108.CENSUS

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def emit(s):
    OUT.append(s)


def site_aligned(f, site):
    return any(a == site for a, h, m, o in f["seq"])


def host_of(site, maxcand=12, maxforward=6):
    cands = []
    p = site - 1
    while p > site - 2500 and len(cands) < maxcand:
        if rb(p, 1) == bytes([0xCC]) and rb(p + 1, 1) != bytes([0xCC]):
            cands.append(p + 1)
        p -= 1
    ok = []
    seen = set()
    for anchor in cands:
        va = anchor
        for _ in range(maxforward):
            if va in seen:
                break
            seen.add(va)
            f = R96.body_facts(va)
            if f["start"] <= site < f["iend"] and f["kind"] not in ("bad_decode", "too_long", "oob"):
                if site_aligned(f, site):
                    ok.append(f)
            if f["kind"] in ("hit_cc", "bad_decode", "oob", "too_long"):
                break
            va = f["iend"]
            while rb(va, 1) == bytes([0xCC]):
                va += 1
    if not ok:
        return None
    pro = [f for f in ok if rb(f["start"], 1)[0] in (0x55, 0x56, 0x53, 0x57, 0x6A, 0x8B, 0x83, 0x81)]
    pool = pro if pro else ok
    pool.sort(key=lambda f: f["size"])
    return pool[0]


def masked(f):
    raw = bytearray(rb(f["start"], f["size"]))
    for a, h, m, o in f["seq"]:
        off = a - f["start"]
        bs = bytes.fromhex(h)
        if m in ("call", "jmp") and h[:2] in ("e8", "e9") and len(bs) == 5:
            raw[off + 1:off + 5] = b"\x00\x00\x00\x00"
            continue
        for k in range(len(bs) - 3):
            v = struct.unpack("<I", bs[k:k + 4])[0]
            if v >= 0x6F000000:
                raw[off + k:off + k + 4] = b"\x00\x00\x00\x00"
    return hashlib.sha256(bytes(raw)).hexdigest()


ST = 0x6F10AB5C
HOST = 0x6F10AB20
PAD = 0x6F107F80
STATIONS = [(0x6F0F34AC, 0x6F0F3470), (0x6F0F34FC, 0x6F0F34C0), (0x6F0F354C, 0x6F0F3510),
            (0x6F0F359C, 0x6F0F3560), (ST, HOST)]
FAMSHAPES = {"6f0f3470": [71, 22, "ret_cc9", 9, 1863267511, "d20ead29625d4109c2742f8f1d0b10b0b8cb34f593482185d332906cf8cbb588"], "6f0f34c0": [71, 22, "ret_cc9", 9, 1863267591, "121bc6b11f30c81bd121cab5281bfedfcc1452cc2f0ba357e983936c8364b923"], "6f0f3510": [71, 22, "ret_cc9", 9, 1863267671, "7e3124b64801d949da66423f644e91a5dc44510754224bb0e752eb1e99e1e75c"], "6f0f3560": [71, 22, "ret_cc9", 9, 1863267751, "d05bb2fd2bbfffda75a0426d94c1556fecd88abb989f97f50b985218a016dc88"], "6f10ab20": [71, 22, "ret_cc9", 12, 1863363431, "b007ddf7469cb201dc997e36197a8134ba35191462038a7f70626bb7d0b8e68f"]}
FAMPUSHES = {"6f0f3470": [["6f0f3470", "ebp"], ["6f0f3496", "dword ptr [ebp + 8]"], ["6f0f34a2", "eax"], ["6f0f34a3", "2"]], "6f0f34c0": [["6f0f34c0", "ebp"], ["6f0f34e6", "dword ptr [ebp + 8]"], ["6f0f34f2", "eax"], ["6f0f34f3", "0"]], "6f0f3510": [["6f0f3510", "ebp"], ["6f0f3536", "dword ptr [ebp + 8]"], ["6f0f3542", "eax"], ["6f0f3543", "3"]], "6f0f3560": [["6f0f3560", "ebp"], ["6f0f3586", "dword ptr [ebp + 8]"], ["6f0f3592", "eax"], ["6f0f3593", "1"]], "6f10ab20": [["6f10ab20", "ebp"], ["6f10ab4f", "0"], ["6f10ab51", "eax"], ["6f10ab52", "dword ptr [ebp + 8]"]]}
MASKED = {"6f0f3470": "8b3593ce15ea8014ef4d40cf1624f4ef3df997fa6684921819b1c8e43a41b967", "6f0f34c0": "39a2c70e7668c6055394d710f5d52d551ecf70c14c0c639942ba0dde0506dd2c", "6f0f3510": "9f4b288d7ec0bd46942e924f004c99318f4dea114a9aa98b3da7ddcf33a7cbaa", "6f0f3560": "d685616e80b3943b371eb156008e94c0a2373d68505058ba46ede13308a96a37", "6f10ab20": "b7eed30445cb7308a6a0a1342f9d134ccdc62945241c985c90eaa2c348269039"}
SEQPIN = [[1863363360, "55", "push", "ebp"], [1863363361, "8bec", "mov", "ebp, esp"], [1863363363, "83ec0c", "sub", "esp, 0xc"], [1863363366, "85c9", "test", "ecx, ecx"], [1863363368, "740e", "je", "0x6f10ab38"], [1863363370, "8b4114", "mov", "eax, dword ptr [ecx + 0x14]"], [1863363373, "8945f4", "mov", "dword ptr [ebp - 0xc], eax"], [1863363376, "8b4118", "mov", "eax, dword ptr [ecx + 0x18]"], [1863363379, "8945f8", "mov", "dword ptr [ebp - 8], eax"], [1863363382, "eb0e", "jmp", "0x6f10ab46"], [1863363384, "c745f8ffffffff", "mov", "dword ptr [ebp - 8], 0xffffffff"], [1863363391, "c745f4ffffffff", "mov", "dword ptr [ebp - 0xc], 0xffffffff"], [1863363398, "8b0db05fbc6f", "mov", "ecx, dword ptr [0x6fbc5fb0]"], [1863363404, "8d45f4", "lea", "eax, [ebp - 0xc]"], [1863363407, "6a00", "push", "0"], [1863363409, "50", "push", "eax"], [1863363410, "ff7508", "push", "dword ptr [ebp + 8]"], [1863363413, "c745fc00000000", "mov", "dword ptr [ebp - 4], 0"], [1863363420, "e81fd4ffff", "call", "0x6f107f80"], [1863363425, "8be5", "mov", "esp, ebp"], [1863363427, "5d", "pop", "ebp"], [1863363428, "c20400", "ret", "4"]]
CALLERHOSTS = {"6f0f3350": {"target": "6f0f3470", "e8": ["6f0f337a"], "station": "6f0f337a", "size": 52, "count": 21, "kind": "ret_cc12"}, "6f0f23b0": {"target": "6f0f3560", "e8": ["6f0f23bf"], "station": "6f0f23bf", "size": 99, "count": 30, "kind": "ret_cc13"}}
BAND = {"6f10aa60": {"size": 127, "count": 45, "kind": "ret_cc1", "pre_cc": 13, "iend": 1863363295}, "6f10aae0": {"size": 4, "count": 2, "kind": "ret_cc12", "pre_cc": 1, "iend": 1863363300}, "6f10aaf0": {"size": 36, "count": 16, "kind": "ret_cc12", "pre_cc": 12, "iend": 1863363348}, "6f10ab70": {"size": 25, "count": 10, "kind": "ret_cc7", "pre_cc": 9, "iend": 1863363465}}
TWIN = {"count": 73, "iend": 1863267040, "kind": "ret_true_pad"}
PADPIN = {"start": 1863352192, "iend": 1863352220, "size": 28, "count": 11, "kind": "ret_cc4", "pre_cc": 8, "sha256": "cf22871e256317d255ed9b8ba7f5ee34c54860f5f16a436580390ecee7d45478"}


def run():
    chk(R96.base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(R96.data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    chk(len(CENSUS) == 1074, "S0 census import 1074")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 99..108 PIN 链 import"
         "（1074 池柄/短码/通知链/孪生/转发垫锚）复用零手抄")

    # ---- S1 五站宿主归容总表 ----
    i8W, i9W, dwW = R96.callers_of(PAD)
    chk(sorted(hex(x) for x in i8W) == ['0x6f0f34ac', '0x6f0f34fc', '0x6f0f354c', '0x6f0f359c', '0x6f10ab5c'],
        "S1 wrapper census five stations live join")
    chk(len(i9W) == 0 and len(dwW) == 0, "S1 wrapper E9/dw zero")
    for site, host in STATIONS:
        h = host_of(site)
        chk(h is not None and h["start"] == host, "S1 host_of 0x%08x -> 0x%08x" % (site, host))
    for key, shape in FAMSHAPES.items():
        f = R96.body_facts(int(key, 16))
        got = (f["size"], f["count"], f["kind"], f["pre_cc"], f["iend"], f["sha256"])
        chk(got == tuple(shape), "S1 family body %s shape PIN" % key)
    emit("[S1] 五站宿主归容总表＝转发垫 0x6f107f80 census E8 恰 5 站（轮 108 S4 live join）"
         "＋逐站 host_of 机读归容 {0x6f0f34ac∈0x6f0f3470·0x6f0f34fc∈0x6f0f34c0·"
         "0x6f0f354c∈0x6f0f3510·0x6f0f359c∈0x6f0f3560＝**轮 108 事实⑤ join**/"
         "0x6f10ab5c∈**0x6f10ab20＝本窗新钉**}＝五宿主 own-body 形态 PIN 全钉"
         "（五件 71B/22 ret_cc9·pre_cc {9,9,9,9,12}）＝**0x6f0f34 系四联族扩为跨打包区五联**"
         "（0x6f0f34 系四件间隔 0x50＋第五件 0x6f10a 系）")

    # ---- S2 第五宿主 extent＋边界＋体带 ----
    f = R96.body_facts(HOST)
    chk((f["start"], f["iend"], f["size"], f["count"], f["kind"], f["pre_cc"]) ==
        (HOST, 0x6f10ab67, 71, 22, "ret_cc9", 12), "S2 fifth host extent PIN")
    chk(f["sha256"] == "b007ddf7469cb201dc997e36197a8134ba35191462038a7f70626bb7d0b8e68f", "S2 fifth host sha")
    chk(rb(HOST - 12, 12) == bytes([0xCC]) * 12, "S2 pre-wall 12 cc")
    chk(rb(0x6f10ab67, 9) == bytes([0xCC]) * 9, "S2 post-wall 9 cc")
    nxt = BAND["6f10ab70"]
    nf = R96.body_facts(0x6F10AB70)
    chk((nf["size"], nf["count"], nf["kind"], nf["pre_cc"]) ==
        (nxt["size"], nxt["count"], nxt["kind"], nxt["pre_cc"]), "S2 next body shape live join")
    chk(rb(0x6F10AB70, 8).hex() == "558bec837d080074", "S2 next body prologue 8B")
    prv = BAND["6f10aaf0"]
    pf2 = R96.body_facts(0x6F10AAF0)
    chk((pf2["size"], pf2["count"], pf2["kind"], pf2["iend"]) ==
        (prv["size"], prv["count"], prv["kind"], prv["iend"]), "S2 predecessor shape live join")
    ae = BAND["6f10aae0"]
    af = R96.body_facts(0x6F10AAE0)
    chk((af["size"], af["count"], af["kind"]) == (ae["size"], ae["count"], ae["kind"]),
        "S2 stub 0x6f10aae0 live join")
    ins = BAND["6f10aa60"]
    inf2 = R96.body_facts(0x6F10AA60)
    chk((inf2["size"], inf2["count"], inf2["kind"]) == (ins["size"], ins["count"], ins["kind"]),
        "S2 e0250 insert-primitive join 0x6f10aa60")
    emit("[S2] 第五宿主 0x6f10ab20 own-body extent PIN＝[0x6f10ab20,0x6f10ab67) 71B/22"
         " ret_cc9 pre_cc12 sha b007ddf7469cb201…＝前邻 cc12（→0x6f10aaf0 36B/16 尾＝pred iend"
         " 0x6f10ab14）/后邻 cc9（→0x6f10ab70 25B/10 经典序言 558bec cmp [ebp+8],0）＝"
         "边界自证＝体带 {0x6f10aa60 127B/45 ret_cc1＝**e0250 prov 排队体插入原语既档 join**/"
         "0x6f10aae0 4B/2 ret_cc12/0x6f10aaf0 36B/16 ret_cc12/0x6f10ab20 71B/22（本面）/"
         "0x6f10ab70 25B/10 ret_cc7}＝0x6f10a 系邻域带机读全钉")

    # ---- S3 22 条 SEQ＋机械解 ----
    idx = {k: (m, o) for k, (a, h, m, o) in enumerate(f["seq"])}
    got_seq = [[a, h, m, o] for a, h, m, o in f["seq"]]
    chk(got_seq == SEQPIN, "S3 seq rows equality (%d)" % len(got_seq))
    chk(len(f["seq"]) == 22, "S3 count 22")
    chk(idx[5] == ("mov", "eax, dword ptr [ecx + 0x14]"), "S3 i5 field +0x14")
    chk(idx[7] == ("mov", "eax, dword ptr [ecx + 0x18]"), "S3 i7 field +0x18")
    chk(idx[10] == ("mov", "dword ptr [ebp - 8], 0xffffffff"), "S3 i10 sentinel -1")
    chk(idx[11] == ("mov", "dword ptr [ebp - 0xc], 0xffffffff"), "S3 i11 sentinel -1")
    chk(idx[12] == ("mov", "ecx, dword ptr [0x6fbc5fb0]"), "S3 i12 jass mgr ptr")
    chk(idx[14] == ("push", "0"), "S3 i14 push 0 variant")
    chk(idx[15] == ("push", "eax"), "S3 i15 push &triple")
    chk(idx[16] == ("push", "dword ptr [ebp + 8]"), "S3 i16 push arg")
    chk(idx[18] == ("call", "0x6f107f80"), "S3 i18 call pad")
    chk(facts_station_aligned(), "S3 station 0x6f10ab5c aligned idx 18")
    emit("[S3] 第五宿主 0x6f10ab20 全 22 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (k, a, h, m, o)
                 for k, (a, h, m, o) in enumerate(f["seq"])))
    emit("[S3b] 机械解＝**同族模板第五件·常量变体 push 0·装配反转**＝签名 (ecx=实例,"
         "[esp+4]=尾调实参)·ret 4＝sub esp,0xc→空门 test/je→**{+0x14,+0x18} 双域装载栈"
         " 8B 对 {[ebp-0xc],[ebp-8]}**／实例空→双 −1 哨兵（e0278:299 join）→[ebp-4]=0＝"
         "**ecx=[0x6fbc5fb0]＝JASS 会话管理器对象指针**（e0269:65/e0211 既档 join）→"
         "**push 0·push &对·push [ebp+8]**（装配反转＝与四件 (实参,&对,const) 序互逆）→"
         "call 0x6f107f80＝转发垫三栈参 (0,&对,实参)·ret 4＝e0278 G5『拷贝 {[q+0x14],"
         "[q+0x18],0}』同形 join（0x6f0f3470 站表既档）")

    # ---- S4 装配形对拍＋caller 谱 ----
    for key, pushes in FAMPUSHES.items():
        ff = R96.body_facts(int(key, 16))
        got = [[a, o] for a, h, m, o in
               ((("%08x" % a), h, m, o) for a, h, m, o in ff["seq"]) if m == "push"]
        chk(got == pushes, "S4 push order %s" % key)
    shapes = set()
    for key, sha in MASKED.items():
        ff = R96.body_facts(int(key, 16))
        s = masked(ff)
        shapes.add(s)
        chk(s == sha, "S4 masked shape %s" % key)
    chk(len(shapes) == 5, "S4 masked distinct 5")
    emit("[S4] 装配形对拍＝五体 push 序机读全钉（四件 {0x6f0f3470 const 2/0x6f0f34c0 const 0/"
         "0x6f0f3510 const 3/0x6f0f3560 const 1}＝(实参,&对,const) 序·第五件 0x6f10ab20＝"
         "**(0,&对,实参) 反转序**＝常量 0 落转发 stack 位/尾调实参落转发 ecx 位＝"
         "与四件互逆·如实登记不猜语义）＝masked 形五 distinct＝**常量装配形差异机读成立"
         "（轮 108 事实⑤『常量装配形差异如实』扩为五体全钉）**")
    for key, chv in CALLERHOSTS.items():
        i8, i9, dw = R96.callers_of(int(chv["target"], 16))
        chk(["%08x" % x for x in i8] == chv["e8"], "S4 caller site %s" % key)
        cf = R96.body_facts(int(key, 16))
        chk((cf["size"], cf["count"], cf["kind"]) == (chv["size"], chv["count"], chv["kind"]),
            "S4 caller host shape %s" % key)
        chk(site_aligned(cf, int(chv["station"], 16)), "S4 caller station aligned %s" % key)
    t8, t9, tdw = R96.callers_of(0x6F0F3510)
    chk(["%08x" % x for x in t8] == ["6f0f32d3"], "S4 twin caller site")
    tw = R96.body_facts(0x6F0F3220)
    chk((tw["count"], tw["iend"], tw["kind"]) == (TWIN["count"], TWIN["iend"], TWIN["kind"]),
        "S4 twin shape live join round-107")
    chk(site_aligned(tw, 0x6F0F32D3), "S4 twin station aligned")
    for key in ("6f0f34c0", "6f10ab20"):
        i8, i9, dw = R96.callers_of(int(key, 16))
        chk(len(i8) == 0 and len(i9) == 0 and len(dw) == 0, "S4 zero-ref %s" % key)
    emit("[S4b] caller 谱＝0x6f0f3470 E8 恰 1 站 0x6f0f337a∈**0x6f0f3350（52B/21 ret_cc12）"
         "＝e0231:1288『slot17=0x6f0f3350』＋e0278:853『slot17 实测=0x6f0f3350 包装体非 "
         "FUN_6f0f3470 本尊』＋e0278 G5『slot17 尾委托核 E8 唯一 0x6f0f337a』既档 join**／"
         "0x6f0f3510 E8 恰 1 站 0x6f0f32d3∈孪生体 0x6f0f3220（轮 107/108 PIN live join）／"
         "0x6f0f3560 E8 恰 1 站 0x6f0f23bf∈**0x6f0f23b0（99B/30 ret_cc13）＝新登记"
         "（宿主域窗逐句沿留·登记不展开）**／**0x6f0f34c0 与 0x6f10ab20 E8/E9/dw 三通道"
         "全零＝静态零引用**（字节 E8/E9 扫＋全节 dword 值扫双通道成立＝运行期注册通道"
         "未证·不猜语义·归注册域窗沿留）")

    # ---- S5 转发垫轮 108 PIN live join ----
    pw = R96.body_facts(PAD)
    chk((pw["start"], pw["iend"], pw["size"], pw["count"], pw["kind"], pw["pre_cc"]) ==
        (PADPIN["start"], PADPIN["iend"], PADPIN["size"], PADPIN["count"],
         PADPIN["kind"], PADPIN["pre_cc"]), "S5 pad extent live join")
    chk(pw["sha256"] == PADPIN["sha256"], "S5 pad sha live join")
    emit("[S5] 转发垫 0x6f107f80 轮 108 PIN live join＝[0x6f107f80,0x6f107f9c) 28B/11"
         " ret_cc4 pre_cc8 sha cf22871e…恒等（本窗零重证·引用即闭）＝e0250 增补十八③"
         "『mgr+0x254 回调分发体 28B/3 块 RET 0xc』既档 join")

    emit("[沿留] ①0x6f0f23b0 宿主域窗逐句（99B/30 ret_cc13·0x6f0f3560 caller·新登记·按需）"
         "②轮 108 清单②③④承原样（族四体常量差异逐句＝族域窗另刀/0x6f0307e0＝Ipse 归属窗/"
         "实例 {+0x14,+0x18} 域写方＝注册域窗）③第五族体 0x6f10ab20 与 0x6f0f34c0 静态零"
         "引用通道＝注册域窗沿留（与④同窗）④轮 107 沿留②③④＋各轮承原样＋运行期件他机"
         "承原样＝**轮 108 沿留移交①「0x6f107f80 转发垫五站宿主归容」就此闭合（五站宿主"
         "全归容＋第五宿主 own-body 全 SEQ 落档·落档不落码）**")

    emit("TOTAL %d  PASS %d  FAIL %d" % (CHECKS[0], CHECKS[0] - len(FAILS), len(FAILS)))
    if FAILS:
        for fl in FAILS:
            emit("[FAIL] " + fl)
    print(NL.join(OUT))
    if FAILS:
        sys.exit(1)


def facts_station_aligned():
    return site_aligned(R96.body_facts(HOST), ST)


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
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        mode = "WRITE-NEW" if h_old == "absent" else ("REWRITE-SAME" if h_new == h_old else "REWRITE-DIFF")
        with open(path, "w", encoding="utf-8", newline=NL) as fh:
            fh.write(out)
        sys.stderr.write("[probe] summary %s sha256 %s\n" % (mode, h_new))
        if FAILS:
            sys.exit(1)
    elif "--check" in sys.argv:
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
        h_old = hashlib.sha256(open(path, "rb").read()).hexdigest() if os.path.exists(path) else "absent"
        sys.stderr.write("[probe] check %s sha256 %s\n"
                         % ("MATCH" if h_new == h_old else "MISMATCH", h_new))
        if h_new != h_old or FAILS:
            sys.exit(1)
    else:
        run()
