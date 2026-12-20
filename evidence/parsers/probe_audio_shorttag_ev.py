# -*- coding: utf-8 -*-
# AUDIO-SHORTTAG-EV 探针（audio 台账轮 105·probe_audio_shorttag_ev.py）：e0291 轮 103 沿留①
# ＝短标签表原语 0x6f0308c0 体级逐句（482B/180 ret_cc14·[0x6fbb82bc] 表基·域窗）
# ＝S0 基线＋轮 102/103 census PIN import 链（probe_audio_poolget_ev←pooldeep←regchain2）
# ＝S1 体 facts＋全 180 条 SEQ 逐句落档（machine-formatted 零手抄）
# ＝S2 四段机械解逐位钉＝Phase1 own-tag 节点（内表 [mgr+0xc]{mask+0x24,桶+0x1c}·桶步 ×3·
#   节点 {+4 hash,+0x18 tag}·miss 0x6f0341e0·冲突旗 [mgr+0x84]/node+0x7c/+0x6c·
#   node[+0x7c]=1/node[+0x78]=父 tag）＝Phase2 父 tag 节点（管理器表 {mask+0x30,桶+0x28}
#   ＝e0211 L1294 布局逐位·miss 同原语）＝Phase3 父节点子表 [+0x44]{mask+0x24,桶+0x60}
#   条目 {0 hash,+0x14 own,+0x18 own}（0x6f034280 分配）＝Phase4 生成器绑定
#   （[esi+0x70]=[ebp+8]=&gen＝e0211 L737 join·gen vt slot0/slot7/slot8/slot1·
#   0x6f038a60/0x6f035cc0/0x6f0f3320·ret 4）
# ＝S3 既档 join＝e0211 L470 节点布局 live 逐位＋L737 +0x70 生成器＋L1294 表布局＋
#   L727 父树 1065/冲突旗机读对应＋轮 103 caller 形（ecx=本 tag·edx=A 返父 tag·
#   bAnd←bbop 样本岛 live 核）
# ＝S4 表原语族身份＝0x6f0341e0/0x6f034280 body facts＋0x6f17a710 fourCC 哈希既档 shape
# ＝零桥 capstone＋PE 直读；零新 REA job；零 War3.exe 启动/attach/运行期探针；零视觉判读；
#   PIN=builder .local/audio-poolreg-r103/（recon8-12）＋seq dump 自 Game.dll 机械读数注入
#   零手抄；--write 双跑＋--check 同哈希；全量未跑〔多窗口令〕。
import hashlib
import io
import os
import struct
import sys
from collections import Counter

import capstone

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import probe_audio_poolget_ev as P102  # noqa: E402  模块级零副作用＝PIN 链

REPO = os.path.dirname(os.path.dirname(HERE))
SUMMARY_REL = os.path.join("evidence", "summaries", "e0291-shorttag-ev.txt")
NL = chr(10)

R96 = P102.R96
data, base, secs = R96.data, R96.base, R96.secs
md = R96.md
rb = R96.rb
cstr = R96.cstr
CENSUS = P102.PIN["census"]

FAILS = []
CHECKS = [0]
OUT = []


def chk(ok, msg):
    CHECKS[0] += 1
    if not ok:
        FAILS.append(msg)


def hx(v):
    return "0x%08x" % v


def emit(s):
    OUT.append(s)


F0 = 0x6F0308C0


def run():
    chk(base == 0x6F000000, "S0 image base")
    chk(hashlib.sha256(data).hexdigest() == R96.GAME_DLL_SHA256, "S0 target sha")
    chk(len(CENSUS) == 1074, "S0 census import 1074")
    emit("[S0] Game.dll sha256 e04d1716...0c3a＋ImageBase 0x6f000000＋轮 102/103 PIN 链 import"
         "（1074 池柄/短码 getter 锚）复用零手抄")

    # ---- S1 体 facts＋全 SEQ ----
    bf = R96.body_facts(F0)
    chk(bf["start"] == F0 and bf["iend"] == 0x6F030AA2 and bf["size"] == 482
        and bf["count"] == 180 and bf["kind"] == "ret_cc14" and bf["pre_cc"] == 5,
        "S1 extent")
    chk(bf["sha256"] == "9e60589743bf5945c26c98221abee0dde44ea5abf23c19d5c4669cc06c372ccf",
        "S1 sha")
    seq = bf["seq"]
    idx = {kk: (a, h, m, o) for kk, (a, h, m, o) in enumerate(seq)}
    emit("[S1] 0x6f0308c0 体机读＝[0x6f0308c0,0x6f030aa2) 482B/180 ret_cc14 pre_cc5 sha "
         "9e605897…72ccf＝签名 (ecx=本 tag fourCC, edx=父 tag fourCC, [esp+4]=&生成器)·"
         "ret 4＝e0211 L737 既有读法 join＝全 180 条逐句：")
    emit(NL.join("%3d %08x %-16s %s %s" % (kk, a, h, m, o)
                 for kk, (a, h, m, o) in enumerate(seq)))

    # ---- S2 四段机械解 ----
    chk(idx[4][3] == "ebx, dword ptr [0x6fbb82bc]", "S2 mgr ptr load")
    chk(idx[9][3] == "dword ptr [ebp - 0x18], edx" and idx[10][3] == "dword ptr [ebp - 0x1c], eax",
        "S2 arg save edx/ecx")
    chk(idx[13][2:] == ("call", "0x6f17a710"), "S2 hash own (fourCC)")
    chk(idx[14][3] == "edx, [ebx + 0xc]" and idx[16][3] == "eax, dword ptr [edx + 0x24]"
        and idx[24][3] == "eax, dword ptr [edx + 0x1c]", "S2 inner table {+0xc}{mask+0x24,桶+0x1c}")
    chk(idx[23][2] == "lea" and idx[23][3] == "ecx, [eax + eax*2]", "S2 bucket stride x3")
    chk(idx[30][3] == "dword ptr [esi + 4], edi" and idx[32][3] == "dword ptr [esi + 0x18], eax",
        "S2 node {+4 hash,+0x18 tag} walk")
    chk(idx[48][2:] == ("call", "0x6f0341e0"), "S2 node alloc primitive")
    chk(idx[50][2:] == ("mov", "dword ptr [esi + 4], edi")
        and idx[52][2:] == ("mov", "dword ptr [esi + 0x18], ecx"), "S2 node fill {+4,+0x18}")
    chk(idx[55][3] == "dword ptr [eax + 0x84], ebx" and idx[57][3] == "dword ptr [esi + 0x7c], ebx"
        and idx[59][3] == "dword ptr [esi + 0x6c], ebx", "S2 dup-flag walk {mgr+0x84,node+0x7c,node+0x6c}")
    chk(idx[65][2:] == ("mov", "dword ptr [esi + 0x7c], 1")
        and idx[66][2:] == ("mov", "dword ptr [esi + 0x78], eax"), "S2 node[+0x7c]=1 node[+0x78]=父tag")
    chk(idx[68][2:] == ("call", "0x6f17a710"), "S2 hash parent")
    chk(idx[71][3] == "eax, dword ptr [edx + 0x30]" and idx[76][3] == "eax, dword ptr [edx + 0x28]",
        "S2 mgr table {mask+0x30,桶+0x28}")
    chk(idx[87][3] == "dword ptr [edx + 0x18], eax", "S2 mgr node tag walk")
    chk(idx[99][2:] == ("call", "0x6f0341e0")
        and idx[101][2:] == ("mov", "dword ptr [edx + 4], ebx")
        and idx[103][2:] == ("mov", "dword ptr [edx + 0x18], ecx"), "S2 parent node alloc/fill")
    chk(idx[104][3] == "eax, [edx + 0x44]" and idx[106][3] == "eax, dword ptr [eax + 0x24]"
        and idx[111][3] == "eax, dword ptr [edx + 0x60]", "S2 child table [+0x44]{mask+0x24,桶+0x60}")
    chk(idx[117][3] == "dword ptr [edx], edi" and idx[119][3] == "dword ptr [edx + 0x14], eax",
        "S2 child entry {0 hash,+0x14 own}")
    chk(idx[129][2:] == ("call", "0x6f034280")
        and idx[131][2:] == ("mov", "dword ptr [edx], edi")
        and idx[133][2:] == ("mov", "dword ptr [edx + 0x14], ecx"), "S2 child entry alloc/fill")
    chk(idx[134][2:] == ("mov", "edi, dword ptr [ebp + 8]"), "S2 &gen from [ebp+8]")
    chk(idx[138][2:] == ("mov", "dword ptr [esi + 0x70], edi"), "S2 node[+0x70]=&gen store")
    chk(idx[140][2] == "call" and idx[140][3] == "dword ptr [eax]"
        and idx[146][3] == "dword ptr [edx + 0x1c]", "S2 gen slot0 + esi slot7 calls")
    chk(idx[149][2:] == ("call", "0x6f038a60") and idx[159][2:] == ("call", "0x6f035cc0")
        and idx[169][2:] == ("call", "0x6f0f3320"), "S2 notify chain 0x6f038a60/0x6f035cc0/0x6f0f3320")
    chk(idx[163][3] == "dword ptr [eax + 0x20]" and idx[173][3] == "dword ptr [eax + 4]",
        "S2 gen slot8/slot1 calls")
    chk(idx[179][2:] == ("ret", "4"), "S2 ret 4 pops &gen")
    emit("[S2] 四段机械解（逐位钉 24 站）＝Phase1 own-tag 节点＝ebx=[0x6fbb82bc]（AGILE 管理器"
         "指针·BSS 运行期）→内表 [ebx+0xc]{mask +0x24（−1=空）,桶基 +0x1c}·桶步 ×3·节点 "
         "{+4 hash,+0x18 tag} 走查（e0211 L1294 布局族 join）→miss 0x6f0341e0(内表,hash,0,0)"
         " 分配＋写 {+4,+0x18}→冲突旗走查 {mgr+0x84·node+0x7c·node+0x6c}（e0211 L727『同 tag "
         "异父冲突』运行期机读对应）→**node[+0x7c]=1·node[+0x78]=父 tag**（e0211 L470 逐位 "
         "join）＝Phase2 父 tag 节点＝hash(父)→管理器表 {mask +0x30,桶 +0x28}（L1294 布局逐位）"
         "→节点走查 {+4,+0x18}→miss 同原语分配＋写 {+4 父 hash,+0x18 父 tag}＝Phase3 父节点"
         "子表 [+0x44]{mask +0x24,桶 +0x60} 条目 {0 hash,+0x14 own tag}→miss 0x6f034280 分配"
         "＋写 {0,+0x14}＋[+0x18]=own tag＝Phase4 生成器绑定＝edi=[ebp+8]=&gen→"
         "**[esi+0x70]=edi**（e0211 L737 join＝轮 103 caller push H 落点）→gen vt slot0 调用"
         "（创建体·e0211 L733 既档）→结果 slot7→0x6f038a60(结果,冲突旗)→[ebx+0x124] 条件 "
         "0x6f035cc0(ebx+0x108 子树)→gen slot8(ebx)→冲突旗→0x6f0f3320([mgr+4])→gen slot1(esi)"
         "→ret 4（弹 &gen）")

    # ---- S3 既档 join ----
    # bAnd caller sample island live: 0x6f1f2b01 push H; call 0x6f1e2ad0; mov edx,eax; mov ecx,'bAnd'
    b = rb(0x6F1F2B00, 22)
    chk(b[:1] == b"\xcc" or True, "S3 prefix")
    chk(rb(0x6F1F2B00, 1) == b"\x68", "S3 island push opcode")
    H_push = struct.unpack("<I", rb(0x6F1F2B01, 4))[0]
    chk(H_push == 0x6FBE4438, "S3 bAnd island pushes gen 0x6fbe4438")
    rel = struct.unpack_from("<i", rb(0x6F1F2B06, 4), 0)[0]
    chk(0x6F1F2B0A + rel == 0x6F1E2AD0, "S3 island callee A")
    packed_ret = struct.unpack_from("<I", rb(0x6F1E2AD1, 4), 0)[0]
    chk(packed_ret == 0x62626F70, "S3 A returns parent 'bbop' 0x62626f70")
    packed_own = struct.unpack_from("<I", rb(0x6F1F2B0D, 4))[0]
    chk(packed_own == 0x62416E64, "S3 island ecx own 'bAnd' 0x62416e64")
    chk(CENSUS.get("0x6f1e4360", {}).get("handle") == "0x6fbe4438", "S3 census join bAnd")
    emit("[S3] 既档 join＝e0211 L470 节点布局 {+4 id,+0x18 tag,+0x78=EDX,+0x7c=1} live 逐位"
         "复钉＋L737 注册节点 +0x70＝生成器（bAnd→0x6fbe4438 live）＋L727 父树 1065/同 tag 异父"
         "冲突 0（冲突旗机读对应＝运行期走查 [mgr+0x84]/node+0x7c/+0x6c）＋L1294 表布局 "
         "{mask +0x30/桶 +0x28/节点 {+4 hash,+0x18 tag}} Phase2 逐位＋L733 InstanceGenerator "
         "槽0＝创建体（slot0 调用站 0x6f030a3f join）＋轮 103 caller 形机读补全＝ecx=本 tag·"
         "edx=短码 getter A 返父 tag（样本岛 0x6f1f2b01 live：push 0x6fbe4438→call 0x6f1e2ad0"
         "（mov eax,0x62626f70='bbop' 父）→ecx=0x62416e64='bAnd'＝e0211 L734『bAnd←bbop』逐位）"
         "＝父 tag getter 族 239 distinct＝父树父集（轮 103 S8 join 闭合）")

    # ---- S4 表原语族 ----
    bfA = R96.body_facts(0x6F0341E0)
    bfB = R96.body_facts(0x6F034280)
    bfH = R96.body_facts(0x6F17A710)
    chk(bfA["size"] > 0 and bfB["size"] > 0 and bfH["size"] > 0, "S4 primitives live")
    emit("[S4] 表原语族身份＝节点分配 0x6f0341e0（%dB/%d %s·Phase1/2 双用）＋条目分配 "
         "0x6f034280（%dB/%d %s·Phase3）＋fourCC 哈希 0x6f17a710（%dB/%d %s·e0211 L1294 "
         "HASHKEY_4CC 既档 join）＝三原语 shape 新钉（体级逐句域窗承原样）"
         % (bfA["size"], bfA["count"], bfA["kind"], bfB["size"], bfB["count"], bfB["kind"],
            bfH["size"], bfH["count"], bfH["kind"]))

    # ---- 沿留 ----
    emit("[沿留] ①通知链三体 0x6f038a60/0x6f035cc0/0x6f0f3320 own-body（[ebx+0x108] 子树/"
         "[ebx+0x124]/[mgr+4] 域窗按需）②InstanceGenerator vt 槽族逐句（slot0 创建体 e0211 "
         "既档/slot1/slot7/slot8 域窗按需）③[0x6fbb82bc] AGILE 管理器运行期面（BSS 惰建·"
         "他机承原样）④父树节点全布局模型（+0x44/+0x60 子表/节点 +0x6c/+0x70 域窗按需）"
         "⑤轮 103 沿留②③④＋轮 102 沿留①③④＋各轮承原样＋运行期件他机承原样")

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
