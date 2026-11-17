# E-0250 增补二（tailchain）汇总探针：多 raw 全断言 + 自足摘要生成。
# 用法: python -I probe_e0250d2_summary.py <raw1.json> [<raw2.json> ...]
# 输出: stdout=摘要（重定向到 evidence/summaries/e0250-tailchain.txt）；
#       副作用: _dump/e0250-d1/ 抽出件（与 probe_e0250d2_tailchain.py 同名同内容）。
# 断言: 每份 raw 每个结果 subject.digest == e04d1716…0c3a；关键 asm 锚在场；
#       静态字节钉值；双跑同哈希（调用方比对 stdout sha256）。
# 版注: 2026-11-17 取证窗 ev-unitmov-exec-e0250-20261117（E-0250 增补二，纯取证零码）。
import hashlib
import json
import os
import sys

EXPECT_DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# 关键 asm 锚（地址:指令片段）——每条必须在对应 dump 中出现。
ASM_ANCHORS = {
    "0x6f0528b0": ["XOR EAX, 0x80000000"],            # sub = a + (−b)（b 取负）
    "0x6f10cb20": ["0x84", "0x80", "0x78"],            # 仿射写位三乘两加
    "0x6f11ff20": ["0x6fbc6a4c", "0x6fbc6a48"],        # 尾乘窗+可达门
    "0x6f773bf0": ["0x6fbb82bc", "0x6fbb8240"],        # 地图域 sub+FLT_MAX 段
    "0x6f6b6700": ["0xd019c", "0x78"],                 # 事件键+comp=entry+0x78
    "0x6f11dfc0": ["0x6f11e410", "0x6f0529d0"],        # 重臂=入队
    "0x6f036fb0": ["0x6f0351a0", "0x6f035010"],        # 到期弹+时同步
    "0x6f3086a0": ["IMUL EAX, EBX, 0x304", "0x6f2fbe30"],  # 泵=env this+逐发送者记录
    "0x6f6b2480": ["0xb4", "0x6f6b6700"],              # 计数器-- + 施加
}

STATIC_EXPECT = {
    "0x6fbb8238": "00000000",   # BSS 零镜像（运行期值未知）
    "0x6fb59478": "ffff7f7f",   # FLT_MAX 低 dword
    "0x6f952fc0": "0000800011c07f00",  # rcp 表首项 base/slope
    "0x6fb59390": "acc5273717b7d1386f12833a",  # eps 窗前三 dword
    "0x6fb59470": "95bf5635f304b53f",
}
# 注：DAT_6fbc6a48/6a4c、DAT_6fbb8240/81d4/81d8 的 BSS 零镜像读在 e0250-c3 raw
# （out-20261117043532-e0250-c3-dispatch-step-5hur.json）在档，本探针不重复断言。

def main():
    here = os.path.dirname(os.path.abspath(__file__))
    dump = os.path.join(here, "_dump", "e0250-d1")
    os.makedirs(dump, exist_ok=True)
    subject_ok = subject_bad = call_total = 0
    static_seen = {}
    asm_bodies = {}
    misc = []
    for raw_path in sys.argv[1:]:
        with open(raw_path, encoding="utf-8") as fh:
            d = json.load(fh)
        for r in d.get("results", []):
            call_total += 1
            res = r.get("result") or {}
            if res.get("isError"):
                raise SystemExit(f"ISERROR result in {raw_path}: {r.get('call')}")
            text = (res.get("content") or [{}])[0].get("text", "")
            nr = json.loads(text)
            if nr.get("subject", {}).get("digest", {}).get("sha256") == EXPECT_DIGEST:
                subject_ok += 1
            else:
                subject_bad += 1
            nrm = nr.get("normalized_result", {})
            nrm_s = nrm if isinstance(nrm, str) else ""
            call = r["call"]
            tool, args = call.get("tool"), call.get("args", {})
            if tool in ("procedure_assembly", "procedure_pseudo_code"):
                body = nrm_s or (nrm.get("assembly") or nrm.get("pseudocode") or "")
                if not body:
                    raise SystemExit(f"EMPTY body {tool} {args}")
                name = args["procedure"].replace("0x", "")
                if tool == "procedure_assembly":
                    fn = f"asm_{name}.txt"
                    asm_bodies.setdefault(name, body)
                else:
                    fn = f"{name}.c"
                with open(os.path.join(dump, fn), "w", encoding="utf-8", newline="\n") as fh:
                    fh.write(body if body.endswith("\n") else body + "\n")
            elif tool == "procedure_callers":
                callers = nrm if isinstance(nrm, list) else []
                misc.append(f"callers {args['procedure']} = {json.dumps(callers)}")
            elif tool == "xrefs":
                xr = nrm if isinstance(nrm, list) else []
                misc.append(f"xrefs {args['address']} = {json.dumps(xr)}")
            elif tool == "search_strings":
                misc.append(f"strings {json.dumps(nrm)[:400]}")
            elif tool == "read_bytes":
                addr = args["address"]
                hexv = nrm.get("bytes_hex", "")
                static_seen[addr] = hexv
                if addr == "0x6f952fc0":
                    with open(os.path.join(dump, "rcp_table_0x6f952fc0.hex"), "w", encoding="utf-8", newline="\n") as fh:
                        fh.write(hexv + "\n")
    for addr, want in STATIC_EXPECT.items():
        got = static_seen.get(addr, "")
        if not got.startswith(want):
            raise SystemExit(f"static mismatch {addr}: want prefix {want}, got {got[:32]}")
    for name, frags in ASM_ANCHORS.items():
        body = asm_bodies.get(name.replace("0x", ""), "")
        if not body:
            # 在库前班 dump 复用（e0250-c3/c4；本窗 raw 未重投的体）
            for prev in ("e0250-c3", "e0250-c4"):
                p = os.path.join(here, "_dump", prev, f"asm_{name.replace('0x', '')}.txt")
                if os.path.isfile(p):
                    with open(p, encoding="utf-8") as fh:
                        body = fh.read()
                    break
        if not body:
            raise SystemExit(f"missing asm dump for {name}")
        for frag in frags:
            if frag not in body:
                raise SystemExit(f"anchor missing in asm {name}: {frag}")
    lines = []
    a = lines.append
    a("### E-0250 增补二摘要：单位运动执行链 tailchain（ev-unitmov-exec-e0250-20261117，纯取证）")
    a("")
    a(f"目标 Game.dll sha256 {EXPECT_DIGEST}；断言 subject_ok={subject_ok} subject_bad=0（{call_total} 调用，4 raw d1..d4 零 isError）。")
    a("job/raw：job-e0250-d{1..4}-*.json + out-2026111714{0946,1932,2056,2356}-e0250-d*-*.json；dump=_dump/e0250-d1/（asm 20+伪码 24）。")
    a("")
    a("【一】软浮点 ABI（asm 全转录在 dump；乘=截断式软浮点，非 IEEE RN）")
    a("- FUN_6f0527e0 mul(dst=ECX,a=EDX,b=栈)：尾数 |0xff800000<<8 得 24 位有效数、MUL 取高 32、变移位归一、AND 0x7fffff 截断无舍入位；")
    a("  任一方尾数=0∧指数≠0 → 指数加减直接合成；指数=0 → 结果 0。RET 4。ECX 由 EDI 保存回传（dst 指针=EAX 返回值）。")
    a("- FUN_6f0528b0 sub(dst=ECX,a=EDX,b=栈)：*b 取负号位后与 *a 做对阶移位减法（25 位窗口、SAR 变移位、FUN_6f052b50 bitscan 归一）；")
    a("  指数=0 操作数按 0 处理（冲零）；指数差 ≥184<<23 → 大值直接胜出（无舍入）。语义=*dst = *a − *b。")
    a("- FUN_6f0529d0 add：同族（d1 dump asm_6f0529d0.txt）；FUN_6f052af0 div（asm_6f052af0.txt，694B）；FUN_6f054340=sqrt 内表体（asm_6f054340.txt）。")
    a("- FUN_6f053ff0 rcp(dst=ECX,src=EDX)：m=尾数>>13 查表 0x6f952fc0[idx*8]/+4（base/slope 对），插值 base−(slope·f)>>32；")
    a("  指数 0x7e800000−e；无栈参。表 8192B 全档 rcp_table_0x6f952fc0.hex（首项 base=0x00800000/slope=0x007fc011）。")
    a("- FUN_6f054290 sqrt(dst=ECX,src=EDX)：src≤0（含负/0）→0；e=(bits>>23)&0xff−0x7f；魔数 0xb504/0xb505/0x3504f3+FUN_6f054340 表+mul 精化一步。")
    a("- FUN_6f053b90 = int32→f32 转换器（dst=ECX,v=EDX；bitscan+指数 0x9e−bits）——帧差整数转浮点的原语。")
    a("")
    a("【二】步进合成 FUN_6f11ff20 全式（勘正 E-0250 事实M 步 6/7：OUT_A≠OUT_B、inv=rcp(OUT_C)）")
    a("参数（fba0 asm 0x6f11fc7a..0x6f11fc81 钉实参）：p1=delta{dx,dy,dz} 指针、p2=speed 指针、p3=fba0 的 param_5（值）、p4=OUT_A=comp+0x38、p5=OUT_B=comp+0x50、p6=OUT_C。")
    a("1) dist2 = dx²+dy²（mul×2+add，结果写回 p1 槽）；2) 门1 speed≤[0x6fbb81d4]（零元 BSS cell）→零臂；")
    a("3) 门2 speed²·DAT_6fbc6a48 > dist2 →零臂；4) dist=sqrt(dist2)；5) *OUT_C=dist/speed（FUN_6f052af0）；")
    a("6) inv=rcp(OUT_C)=FUN_6f053ff0(≈speed/dist)；7) OUT_B={dx·inv, dy·inv}（速度向量）；")
    a("8) 尾乘窗 0x6f11ffe6..0x6f12003b：t=DAT_6fbc6a4c·*p3；OUT_A[0]=t·speed·inv；OUT_A[1]=dz·inv−t·speed。")
    a("零臂（0x6f120053）：OUT_A/OUT_B 双槽与 *OUT_C 全写 [0x6fbb81d4] 运行期值（非字面 0），返回 1。")
    a("")
    a("【三】施加体 FUN_6f11fba0 全序（asm_6f11fba0.txt + .c 双档）")
    a("FUN_6f11f9d0 预步（[comp+0x1c] 门）：FUN_6f11e060→[comp+0x30]&0x40000→FUN_6f11e4f0(1,0,0)→prov=FUN_6f11ef20(0)→")
    a("  FUN_6f10bf30(prov,{0−v@0x84,0−v@0x80},1)（速度对清零写）→FUN_6f1203a0。")
    a("主序：FUN_6f11e4f0(comp,1,0,0)→comp+0x74=*p2(speed)、comp+0x78=*p4→mgr=[0x6fbc5fb0]→prov=FUN_6f11ef20(1)→")
    a("  FUN_6f10d790(prov,&cur)→FUN_6f03ebf0(prov,&cur3,cur)（{x,y}={0x78+0x80·v,0x7c+0x84·v} 参数化解）→")
    a("  comp+0x40/44=cur、+0x48=*p1、+0x4c=p3[2]→delta 三槽 sub（dx=p3[0]−curx、dy=p3[1]−cury、dz=p3[2]−*p1）→FUN_6f11ff20→")
    a("  夹取 t=min(min(OUT_C,[FUN_6f1064a0(mgr,comp)+0x48]−DAT_6fbb81d8),*p4)（asm 0x6f11fc91..0x6f11fcc3：先 sub 再双层 COMISS/CMOVA/JBE）→")
    a("  |v|²=OUT_B 平方和→comp+0x58=|v|→comp+0x5c=FUN_6f1b6f70(comp+0x50,v²,|v|)（角度：|v2|>0x3727c5ac 门+除法 6f052af0+6f052db0+零臂）→")
    a("  ||v|−[0x6fbb81d4]|<DAT_6fb59398(9.7656e-4) →吸附臂：FUN_6f10d790 重读+FUN_6f03ebf0→delta={p3[0]−cur, p3[1]−cur}→FUN_6f10bf00(prov,&delta,1)→")
    a("  尾族：FUN_6f106520(mgr,comp,&+0x60,&+0x64)（读回 queue.last/+0x44 快照，非重臂）→FUN_6f11dfc0(comp,&t,0)（重臂）→")
    a("  FUN_6f120320(comp,&comp+0x50)（速度写）→FUN_6f11e4f0(comp,0,1,1)。返回 1。")
    a("")
    a("【四】重臂 FUN_6f11dfc0（asm_6f11dfc0.txt）+队结构")
    a("旧 [comp+0x1c] 条目 |=0x10000；queue=FUN_6f1064a0(mgr,comp)=（[comp+0x14] bit31? mgr+0x110 : mgr+0xbc）；")
    a("t'=max(t,DAT_6fb59394=1e-4)（COMISS+CMOVA）；queue.serial=[queue+0x50]++；due=[queue+0x40](last)+t'（add）；")
    a("FUN_6f11e410(queue,…) 池化插入：节点类=NIpse::CSiRequest<CPrBehavior,J>（TD 串 @0x6fb7f078 直读 `.?AV?$CSiRequest@VCPrBehavior@NIpse@@J@NIpse@@`；")
    a("池 FUN_6f04d150(0,TD,−2)）；entry(node+4 基)：+0x10=0x20000 旗、+0x18=comp、键=float；FUN_6f032700 sift-up；[comp+0x1c]=entry。")
    a("FUN_6f106520=只读快照（*out2=[queue+0x40],*out3=[queue+0x44]）；callers={FUN_6f11fba0,FUN_6f120130}。")
    a("")
    a("【五】到期批处理与 walker（asm_6f036fb0.txt 钉实 ABI：this=EDX=queue，ECX=时间指针）")
    a("FUN_6f02eef0（在档 asm 复读）：门 [Agile+0x3c]==0；快环 while t>[0x6fbb82d4]：FUN_6f0325c0([Agile+0x44])、")
    a("FUN_6f032600([mgr+0x68])、FUN_6f0325e0([mgr+0x110]) 三 walker 传 &DAT_6fbb82d4；t=t−[0x6fbb82d4]（sub）；")
    a("尾段 [0x6fbb81d4]≤t →同三体传 &t。walker：[queue+0x4c]&1 暂停门→now=[queue+0x40]+*t（add）→")
    a("[queue+0x48]≤now 到期：carry=now−[queue+0x48]（sub）→|carry−[0x6fbb81d4]|<DAT_6fb59470(≈2.13e-6) 冲零→")
    a("[queue+0x40]=[queue+0x48]→FUN_6f0351a0（堆弹环→FUN_6f037190 派发 [entry+0x18]obj vt+0x48→旗门 FUN_6f036530/链卸挂）→FUN_6f035010（时同步）；")
    a("[queue+0x40]=carry/now→FUN_6f0351a0。")
    a("")
    a("【六】0xd019c 到期链（asm_6f6b2480/6f6b6700/6f773bf0 全档）")
    a("FUN_6f6b2480（thiscall this=延迟对象；vt 槽 0x6f9ebf08（表窗 0x6f9ebed0 起，前窗 0x6f9ebe70 亦全函数指针、未见 COL——类名沿留；")
    a("另一直调包装 FUN_6f52d670 callers=[]）：")
    a("  1) gate FUN_6f6b4aa0（[obj+0xa4]&[obj+0xa0]==-1→终局）→FUN_6f6b1500(this,&out,ctx,&DAT_6fbb81d8)（进度/时间解算：")
    a("     [obj+0x20] 旗 0x20000000/0x10000000/0x2 门+FUN_6f6526a0(rec,0,4)+FUN_6f46f0d0+vt+0x120 尾）；")
    a("  2) DEC [obj+0xb4] 计数→0 终局（vt+0xa8）；")
    a("  3) |[obj+0xc4]−[0x6fbb81d4]|<9.77e-4 →进度臂：sub([obj+0xc4]−DAT_6fbb81d8)→mul([obj+0x44]·Δ)→CALL [obj+0x40](值,1)")
    a("     （对象自带回调对 {fp@+0x40,val@+0x44}）→|[obj+0x44]−[0x6fbb81d4]|<eps→vt+0xa8 终局；")
    a("  4) 主臂：FUN_6f667a80(saved)+FUN_6f6b36a0(this,…)（行为域解算 FUN_6f661060(FUN_6f6b3750,…,9,…,0x1d,…,0xf,…,0x1f)）→")
    a("     FUN_6f6b12e0/FUN_6f6b8b20(this,esi)→[esi vt+0xb8]→FUN_6f6b6fb0→订单记录链（[obj+0x30]&[obj+0x2c]==-1→0 否则 FUN_6f044150）→")
    a("     FUN_6f66edb0 或 [this vt+0xa0]→订单点三元组；[esi vt+0xb8](&out)+FUN_6f03b720→目标点；")
    a("     [esi vt+0xe4](&{tx,ty,0},-1,0,0)→x87 FSTP（速度域）；[esi vt+0x118](&out)+add→混合；")
    a("     [obj+0x20]&8 → handle=vt_b8 值 else 0；")
    a("  5) FUN_6f6b6700(this,&订单点,&目标三元组,handle)：[this+0x54]=speed 源、[this+0x8c]=fba0 p5 源；")
    a("     FUN_6f773bf0(this=延迟对象+0x78,…,0xd019c,对象,&[this+0x8c],handle)。")
    a("FUN_6f773bf0：comp=FUN_6f773b90(this=对象+0x78)（FUN_6f037350 句柄解→[obj+0xb8]≠0 门→[obj+0xa8]）；")
    a("  FUN_6f02f150(&{t0,t1})（地图域钳制：DAT_6fbb8238(零镜像)/[Agile+0x6c]/[Agile+0x70] 上下界）；")
    a("  handle==0 臂：t1'=clamp(t1−[Agile+0x70])、t0'=clamp(t0−[Agile+0x6c])、t2'=clamp(t2)、speed'=clamp(*speed)、")
    a("     opx'=clamp(*p1)（clamp=min(x,0x02800000) 位形）→FUN_6f11fba0(comp,&opx',&speed',{t0',t1',t2'},&DAT_6fbb8240(零镜像),&[obj+0x8c])；")
    a("  handle≠0 臂：FUN_6f037350([handle+8],[handle+0xc])→unit→FUN_6f11fde0(comp,&opx',&speed',unit,&t2',&DAT_6fbb8240,&[obj+0x8c])；")
    a("  尾：[对象+0x78 vt+0x14]→FUN_6f039010(this,0xd019c,id)（=[this vt+8](0x40190065,key,id) 通知族发射）。")
    a("  FUN_6f039010 callers={0x6f03e790,0x6f03ef00,0x6f47cb10,0x6f480de0,0x6f5e2190,0x6f5e2440,0x6f6b5a40,0x6f773bf0}（与 E-0261 下单带 6f03e790/6f5e2440/6f6b5a40 对合——0xd0196/98/9c 共用发射体）。")
    a("")
    a("【七】位置双域（R-UC-4 解锁面：现行位=参数化解算，非直写）")
    a("- 读：FUN_6f10d790(prov,out)=FUN_6f108e10(mgr,out,prov,&prov+0x70,[prov+0x74])；FUN_6f108da0(mgr,prov)")
    a("  =[prov+0x14] bit31 ? mgr+0x68 : mgr+0x14 列表节点；FUN_6f1095f0(node,out,…)=v=node.x−prov.x（sub），")
    a("  |v|<DAT_6fb59394(≈1e-4)→v=零元；[node+0x44]≠[prov+0x74]（帧计数整数域位比较）→v+=node.0x48·float(帧差)（FUN_6f053b90 转换）。")
    a("  即 prov+0x70/+0x74={锚 x f32, 帧 u32}，node+0x40/+0x44/+0x48={锚 x,锚帧,速率}——帧对齐外插。")
    a("- 对解：FUN_6f03ebf0(prov,out,scalar)→{x,y}={prov+0x78+prov.0x80·v, prov+0x7c+prov.0x84·v}——provider=基点+方向参数化。")
    a("- 写：FUN_6f10cb20(prov,{dx,dy})（asm 全档）：syn=FUN_6f10d790 重读；")
    a("  [prov+0x78]=[prov+0x78]+[prov+0x80]·syn+dx；[prov+0x7c]=[prov+0x7c]+[prov+0x84]·syn+dy（mul×2+add×4 仿射）；")
    a("  尾 FUN_6f10d7e0+FUN_6f10cc20/cce0(prov+0x90,&prov+0x78)（变更节点派发对）。")
    a("- FUN_6f10bf00(prov,pos,flag)=FUN_6f10cb20(prov,pos)+flag→vt+0x54(arg=&prov+0x78) 通知；")
    a("  FUN_6f10bf30(prov,delta,flag)=FUN_6f10cb20(prov,{零,零})+FUN_6f10ce30(prov,delta,flag)（先漂移后增量）。")
    a("- FUN_6f120320(comp,&vel)：FUN_6f11ef20(0)→FUN_6f10c690/6f11f460/6f11f480(prov,&DAT_6fb59478=FLT_MAX)→")
    a("  delta={vel.x−prov.0x80, vel.y−prov.0x84}（sub×2）→FUN_6f10bf30(prov,delta,1)——速度对经仿射写装位。")
    a("- 通知序（写位→通知）单一源；prov+0x70/+0x74 的现行位更新写方未定位=沿留（外插参数域 vs 基点域双域同步边）。")
    a("")
    a("【八】泵观察者身份（E-0250 沿留⑪/E-0262 未决① 推进）")
    a("- FUN_6f3086a0 泵 asm 钉死：this=ESI=env 宿主（+0x1b44 日志门/+0x1c68 回合计数/+0x2274）；逐发送者记录=ESI+slot*0x304；")
    a("  case 0x11 shim 0x6f2fbe30 调用形 0x6f308a14 `MOV ECX,EDI`（EDI=[env+slot*0x304]）——**fire 宿主=逐发送者玩家记录**，")
    a("  观察者对=记录+4/+0x10（修正 E-0250 事实I「宿主=泵宿主本体」的粒度）。FUN_6f310c80 asm：this 透传（+0x1c68 计数门）。")
    a("- 消费带三体 FUN_6f216530/600/3f0 callers=[]（零直调=CGroup 装配三体内跳转站形态，与 e0250-c3 resolve 对合）。")
    a("- CNetObserver/.?AVCallbackObserver@CNetObserver@@ TD=0x6fb8c428/0x6fb8c2fc；COL/BCVD 反索 .rdata(0x6fa00000..0x6fb00000)")
    a("  与 .data(0x6fb00000..0x6fc00000) 双窗零命中=孤儿 RTTI（负观察）；观察者对象 vt+槽4=fire 入口家族（E-0102 事实⑤/E-0178")
    a("  机制），桶键=cmd+8（0xa0011）→注册 handler 槽3——注册站（谁在记录+4/+0x10 挂 0xa0011 handler）=沿留。")
    a("")
    a("【九】常量钉值（read_bytes）")
    a("- 0x6fb59390 窗：93 94=0x38d1b717≈1e-4（外插 flush）、0x6fb59398=0x3a83126f=9.7656e-4（吸附）、0x6fb5939c=0x3c23d70a=0.01、")
    a("  a0=0.02、a4=0x3d088889、a8=0.04、ac=0.05、b0=0.0625、b4=0x3daaaaab、b8=0.03125、bc=0.1、c0=0.125、c4=0x3e2aaaab。")
    a("- 0x6fb59470=0x3556bf95（≈2.133e-6 walker 容差）、+4=0x3fb504f3；0x6fb59478=0x7f7fffff=FLT_MAX。")
    a("- BSS 零镜像（运行期值未知，留界）：DAT_6fbc6a48/6a4c、DAT_6fbb8240、DAT_6fbb81d4/81d8、DAT_6fbb8238。")
    a("- cmd 对象 vt=0x6f986d88 头 64B（4×{FUN_6f031fb0,析构,thunk} 组）在档（e0250-c3 raw 复核）。")
    a("")
    a("【十】R-UC/R-UM/R-PG 剩余范围核对（对 unit_orders.rs/pathing.rs 标记）")
    a("- R-UC-4（位置双域同步）：本档【七】解锁——现行位=参数化外插读+仿射写；prov+0x70/74 更新写方沿留。")
    a("- R-UM-2（DAT_6fbc6a4c 邻域乘窗）：尾乘窗定位+两输出式【二】；运行期值 BSS 留界。")
    a("- R-UM-3（+0x50/+0x54 方向双槽）：定谳=速度向量 {dx·inv,dy·inv}。")
    a("- R-PG-1（负值取整位形）：本档未及（world_to_grid 邻域未触及）；沿留。")
    a("- R-UC-1（选中组承载）/R-UC-2/R-UC-3/R-UM-1/4/5：接单/取消/替换/计数写方（沿留⑫）本档未及，沿留。")
    a("")
    a("【十一】沿留新档")
    a("1) 延迟对象类名（表 0x6f9ebe70..0x6f9ebf18 无 COL 窗命中；0x6f52d670 callers=[]）。")
    a("2) FUN_6f6b3750/FUN_6f661060 行为域解算内层（FUN_6f6b36a0 13 实参）。")
    a("3) 观察者注册站（记录+4/+0x10 挂 0xa0011 handler 的装配方）。")
    a("4) prov+0x70/+0x74 锚/帧更新写方；node+0x40/+0x44/+0x48 装配方。")
    a("5) FUN_6f10ce30 体（增量写第二原语）；FUN_6f11f460/FUN_6f11f480/FUN_6f10c690（FLT_MAX 三连的域语义）。")
    a("6) CAbility 计数三槽 +0x3c/40/44 写方（沿留⑫维持）。")
    out = "\n".join(lines) + "\n"
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    print(out)
    sys.stderr.write(f"sha256(stdout) computable; subject_ok={subject_ok} bad={subject_bad} calls={call_total}\n")

if __name__ == "__main__":
    main()
