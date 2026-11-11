#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""E-0085 FDF 值语义第二刀：106 属性处理器被调闭包 152 体逐体分类。
确定性重生成（无时间戳；UTF-8/LF）。输入：
  evidence/raw/out-20261110141941-e82a-attr22-3p4y.json   (106 处理器体之一部分)
  evidence/raw/out-20261110142152-e82b-attr83-pxg4.json   (106 处理器体之另一部分)
  evidence/raw/out-20261111014729-e85a-attr-callee1-ugih.json (闭包 51 体)
  evidence/raw/out-20261111014738-e85b-attr-callee2-aim1.json (闭包 51 体)
  evidence/raw/out-20261111014819-e85c-attr-callee3-ls2n.json (闭包 50 体)
  evidence/summaries/e0083-attr-handlers.txt (170 行联表，解析 fnA→名)
输出：evidence/summaries/e0085-value-semantics.txt
"""
import json, re, sys, hashlib, io
from collections import OrderedDict

ROOT = r"D:/code/GameCode/war3rs"
RAW_82A = ROOT + "/evidence/raw/out-20261110141941-e82a-attr22-3p4y.json"
RAW_82B = ROOT + "/evidence/raw/out-20261110142152-e82b-attr83-pxg4.json"
RAW_E85A = ROOT + "/evidence/raw/out-20261111014729-e85a-attr-callee1-ugih.json"
RAW_E85B = ROOT + "/evidence/raw/out-20261111014738-e85b-attr-callee2-aim1.json"
RAW_E85C = ROOT + "/evidence/raw/out-20261111014819-e85c-attr-callee3-ls2n.json"
SUM_83 = ROOT + "/evidence/summaries/e0083-attr-handlers.txt"
OUT = ROOT + "/evidence/summaries/e0085-value-semantics.txt"

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

def load_bodies(path):
    """返回 {addr_hex_lowercase: pseudocode}；同时校验 subject 摘要。"""
    j = json.load(open(path, "r", encoding="utf-8"))
    bodies = {}
    for r in j["results"]:
        if r["call"]["tool"] != "batch_decompile":
            continue
        inner = json.loads("".join(c["text"] for c in r["result"]["content"] if c["type"] == "text"))
        subj = inner["subject"]["digest"]["sha256"]
        assert subj == GAME_SHA, "subject digest mismatch in %s: %s" % (path, subj)
        for it in inner["normalized_result"]["items"]:
            assert it["status"] == "ok", "decompile failed: %s" % it["address"]
            bodies[it["address"].lower()] = it["pseudocode"]
    return bodies

def fun_calls(pc):
    """体内调用的 FUN_ 地址集合（含签名行自引用，调用方过滤）。"""
    return set("0x" + m.lower() for m in re.findall(r"FUN_([0-9a-fA-F]{7,8})\(", pc))

# ============ 152 体语义分类表（本窗通读逐体裁定；机械断言双向校验） ============
# (family, brief)  family 取值见 FAM_DESC
CLS = {
 "0x6f051310": ("RCASSIGN", "RCString 句柄赋值本体：释旧(in_ECX+8 vtable[+8])→查/建计数节点(+0x4 递增)→挂新句柄；被全部串 setter 复用"),
 "0x6f0516f0": ("TMPL_GET", "当前模板名 getter：in_ECX+8 非空返回 *(+8)+0x1c，否则 0；INHERITS 链与 scope 检查的当前名源"),
 "0x6f071bd0": ("SET1", "直存 in_ECX+0x128=param（单值 setter）"),
 "0x6f071be0": ("EVENTREG", "事件处理器注册：Ordinal_401(0x30,FrameHandlers.cpp:0x295) 分配→8 字段拷入(param_2/param_4 为 8B 对)→挂 in_ECX+0x98；旧非空先 Ordinal_403 释放(:0x294)"),
 "0x6f071d90": ("INTERN", "Storm stpl.h:0xad7/0xad8 具名节点：Ordinal_590 哈希→FUN_6f073150 建节点→Ordinal_507 串 intern→puVar3[5..0xc] 6 字段挂值"),
 "0x6f071e20": ("ARRPUSH", "动态数组 push（+0xd8 头{cap,count,data,grow} 0x10B 步）：满则 FUN_6f072080 取步长+FUN_6f075160 扩容"),
 "0x6f071e80": ("NODE_NEW", "FUN_6f073540 新节点填 5 参→FUN_6f051310(param_2) 挂句柄（SetPoint 节点装配）"),
 "0x6f071ec0": ("NODE_NEW", "同 71e80 + 清 in_ECX+0x50（Layer 子句变体）"),
 "0x6f071f10": ("ARRPUSH", "动态数组 push（+0x88 头同构）——Texture 列表（c640 case0x1dc 消费）"),
 "0x6f0727e0": ("NAMEVAL", "sprintf→Ordinal_508('OUTLINE') 名校验循环（调试/断言面，guard cookie DAT_6fb6a774）"),
 "0x6f0729c0": ("ANCHOR", "锚点→槽位：线性扫 DAT_6fb660ac[0..9) 比较 in_ECX，中→槽号，未中→-1（SetPoint 锚解析）"),
 "0x6f072a10": ("NAMEVAL", "sprintf→扫 PTR_s_BOUNDINGFRAMEREPOSITION_6fb66158 11 名(步8)——校验面"),
 "0x6f072b70": ("NAMEVAL", "sprintf→扫 PTR_DAT_6f956b44 7 名(对表)——校验面"),
 "0x6f073950": ("HASHLOOK", "具名哈希查找：Ordinal_590(param)→in_ECX+0x1c 表/+0x24 桶掩码→Ordinal_508 比名→节点；未中→0"),
 "0x6f0751f0": ("ARRLIGHT", "LightNode 数组重设：count→*in_ECX，Ordinal_405(<<6,'AU LightNode')/401 扩容→旧元 0x10 dword 对拷→Ordinal_403 释旧"),
 "0x6f075b30": ("MASK_SET1", "Backdrop 面：+0x50 |= 8；+0x9c=param"),
 "0x6f075b50": ("SET1", "直存 +0x70 = param（byte）"),
 "0x6f075c80": ("STRSET", "空串守卫→FUN_6f051310 句柄赋值"),
 "0x6f075cb0": ("STRSET_FLAG", "空串守卫→句柄赋值 + +0x50|=4 + +0x8c=p2 +0x94=p3"),
 "0x6f075d00": ("MASK_SET1", "+0x50 |= 2；+0x88=param"),
 "0x6f075d20": ("SET1", "+0x5c=param 且 +0x50=0（清旗标）"),
 "0x6f075d40": ("TEXHASH", "TextureHashNode 列表重置：旧元 +0x24!=0 逐个 delete→Ordinal_403('AUTextureHashNodeListNode')→清 +0xc8/0xcc/0xd0→重扩容→append"),
 "0x6f075e40": ("SET4", "四值存 +0x6c/+0x64/+0x60/+0x68（HitRectInsets 语义位）"),
 "0x6f075ea0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f075ee0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f075f00": ("MASK_SET1", "+0x50 |= 1；+0x84=param"),
 "0x6f075f20": ("SET1", "+0x58=param 且 +0x50=0"),
 "0x6f078d50": ("INHERIT_RESOLVE", "INHERITS 模板名解析：'/'→直查 dca0；否则当前前缀+f050/dc50 作用域迭代器逐层 '%s/%s'→全局哈希 DAT_6fbb8a60/68 查"),
 "0x6f07b2c0": ("BLOCK_TEX", "Texture 模板块体（0x60 IFDFile.cpp）：0x18a 继承→78d50；f890(0x7b'{')；循环止 0x7d'}'：0x121 背景串/0x122 tile→+0x2c=1/0x123 insets 4f→+0x38..44/0x125 角旗→82e90→+0x28/0x126/0x127 size f→+0x30/+0x34/0x12e 边串(+0x28 未定→0xff)；每值后 860(0x2c',')"),
 "0x6f07b770": ("BLOCK_FONT", "Font/Text 模板块体（0x90 IFDFile.cpp）：0x18a→8ea0；'{'；case 0x16b Font(串+height f→+0x34,'font name needed!')/0x16c FontColor(3f+可选A默认1.0→ARGB包→+0x4c)/0x170 JustH(0x178/0x179/0x17a→1/2/4→+0x5c)/0x171 JustV(0x175/0x176/0x177→8/0x10/0x20→+0x60)/0x172 JustOffset 2f→+0x64,68/0x173 ShadowColor→+0x50/0x174 ShadowOffset 2f→+0x54,58/0x180 Height→+0x70/0x1b8 SetPoint 六段/0x1d8 Text 串/0x1d9 TextLength=950→+0x3c/0x1e0 Width→+0x6c；缺省警告 unknown keyword"),
 "0x6f07c2b0": ("INHERIT_APPLY", "INHERITS 应用主链：32B 名→590 哈希→a990 查模板→ac70 建表器→名长>0x3e 报错→dea0 查→句柄；p1==0→516f0 当前名→6aef0 全局查→67e00；0x18a 后 0x18b WITHCHILDREN 串→[0xd]=1→aae0 施加入口；f890('{')；DAT_6fbb898c+4+型*0x430→0x101 dword 栈拷贝（每型行布局直证）；循环 785b0 属性环"),
 "0x6f07c640": ("BLOCK_LAYER", "Layer 块体：值=INT0..4 或 BACKGROUND=0/ARTWORK=2/ARTWORK_OVERLAY=3/HIGHLIGHT=4→75c60；'{'；块内 0x119→74f80(Texture 处理器复用)/0x11a→74540(String)/0x1dc 串 scope 查 8ff0 未中→'texture %s not defined in scope!'→71f10 push/0x1dd 同→71e20；'layer must be in the range of 0 to 4'"),
 "0x6f07c990": ("BLOCK_SPRITE", "Sprite/StatusBar 块体（0x70）：0x18a→8ff0；0x11d AlphaMode(DISABLE=0/ALPHAKEY=1/BLEND=2/DAT_6f958078=3→+0x38)/0x11e 相机+2f/0x144 颜色文法→+0x34/0x163 文件串/0x180 Height→+0x40/0x1b8 SetPoint/0x1da 4f→+0x48,50,44,4c/0x1e0 Width→+0x3c"),
 "0x6f07e000": ("ITEM_TEX", "Texture/String 条目读取（带名）：可选 0x1ab 名→507 intern；0x102→8ea0 scope 查命中→复用；未中→401(0x90)+623c0 新对象；可跟第二串"),
 "0x6f07e240": ("ITEM_TEX_AM", "同 e000 + 未命中 scope 时先试 DISABLE/BLEND/ALPHAKEY/<6f958078>→alpha 0/2/1/3→+0x38，随后下一串才是文件"),
 "0x6f07f860": ("EXPECT", "ExpectToken(t)：fcf0 取名比对，不等→fa80(t,got)"),
 "0x6f07f890": ("EXPECT", "ExpectToken 变体（token 已读，仅比对，名由 p3 给）"),
 "0x6f07f8b0": ("RD_FLOAT", "ReadFloat：0x101 直接 float 采纳/0x100 整数→float（E-0086 strtol→0x100 互证）/其他→fdc0 名+faa0 报错"),
 "0x6f07f950": ("RD_RAW", "ReadRaw：fcf0 后不验型交 FUN_6f07f910（f910 体=残项①）"),
 "0x6f07f9c0": ("RD_STRING", "ReadString：0x102 直接返回；否则 fdc0+faa0 报错"),
 "0x6f07fa10": ("ERR_DUP", "错误面：'Found duplicate \"%s\"'→vtable[+0xc]，置解析态 in_ECX[2]|=1"),
 "0x6f07faa0": ("ERR_EXP", "错误面：'Expected \"%s\", but found \"%s\"'（8b0/9c0 类型不符走此）"),
 "0x6f07fb40": ("ERR_UNEXP", "错误面：'Unexpected token \"%s\"'"),
 "0x6f07fbc0": ("ERRLIC", "位置前缀格式化→静态缓冲 DAT_6fbb99a0（调用方传 (ctx+0x34 文件名, 名/行) 双参；Ghidra 伪码仅显返回缓冲，张力登记）"),
 "0x6f07fcf0": ("NEXT", "语句值读取原语：懒推进 FUN_6f06d6d0（0→fa50；-2→0；成功 flags|=3）；token 0x1ea 特例名取语句对象+0x28；数值恒读语句对象+0x24"),
 "0x6f07fdc0": ("TOKNAME", "TokenName：<0x100→表 DAT_6fbb9aa8+tok*2；>0x1ea 钳 0x1ea；否则名表[基+tok*8+0xc]（token 名表结构锚）"),
 "0x6f0804b0": ("NAMEVAL", "sprintf→扫 PTR_s_AUTODOWN_6f959b28 11 名(步 0xc)——ControlStyle 校验面"),
 "0x6f080c80": ("STRSET_CLEAR", "先 FUN_6f051310(0) 清句柄→空串守卫→句柄赋值"),
 "0x6f080cb0": ("STRSET_CLEAR", "同 80c80"),
 "0x6f080ce0": ("STRSET_CLEAR", "同 80c80"),
 "0x6f080d10": ("STRSET_CLEAR", "同 80c80"),
 "0x6f080d40": ("STRSET_CLEAR", "同 80c80"),
 "0x6f080d70": ("STRSET_CLEAR", "同 80c80"),
 "0x6f080da0": ("STRSET_CLEAR", "同 80c80"),
 "0x6f080f60": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f0812d0": ("ENUMTBL", "3 对 {token→值} 查表 DAT_6f959c48（未中 -1）"),
 "0x6f081470": ("MASK_SET1", "+0x104 |= 1；+0x108=param"),
 "0x6f081490": ("MASK_SET1", "+0x104 |= 2；+0x10c=param"),
 "0x6f081900": ("ENUMTBL", "3 对查表 DAT_6fb661d0"),
 "0x6f081920": ("NAMEVAL", "sprintf→扫 PTR_s_FIXEDSIZE_6f959c98 8 名——FrameStyle 校验面"),
 "0x6f0819d0": ("ENUMTBL", "3 对查表 DAT_6fb661e8"),
 "0x6f081fb0": ("MASK_SET4", "+0x190(400) |= 2；+0x198..1a4 4 值"),
 "0x6f081fd0": ("MASK_SET4", "+0x190 |= 0x100；+0x1b8..1c4 4 值"),
 "0x6f082000": ("MASK_SET1", "+0x190 |= 1；+0x194=param"),
 "0x6f082020": ("MASK_SET4", "+0x190 |= 4；+0x1a8..1b4 4 值"),
 "0x6f082040": ("MASK_SET1", "+0x190 |= 0x20；+0x1f4(500)=param"),
 "0x6f082060": ("MASK_SET2", "+0x190 |= 8；+0x1e0/1e4 2 值"),
 "0x6f082090": ("MASK_SET4", "+0x190 |= 0x10；+0x1c8..1d4 4 值"),
 "0x6f0820b0": ("MASK_SET2", "+0x1d8/1dc 2 值 + +0x190 |= 0x80"),
 "0x6f0820e0": ("INTERN", "串 intern（Ordinal_507, TextFrameHandlers.cpp:0x25a）→+0x1e8；旧非空先 403(:0x259)"),
 "0x6f082140": ("MASK_SET1", "+0x190 |= 0x40；+0x1f8=param"),
 "0x6f082e90": ("NAMEVAL", "sprintf(32B)→扫 PTR_DAT_6f959db0 8 名(步8)——BackdropCornerFlags 校验面"),
 "0x6f0839c0": ("STRSET_CLEAR", "同 80c80"),
 "0x6f0839f0": ("SET4", "四值存 +0x124/0x128/0x12c(300)/0x130"),
 "0x6f083a10": ("MASK_SET1", "+0x110 |= 2；+0x120=param"),
 "0x6f083a40": ("STRSET_FLAG", "清句柄→守卫赋值 + +0x114 |= 8 + 再清一次"),
 "0x6f083a90": ("STRSET_CLEAR", "清→赋值→再清"),
 "0x6f083ad0": ("MASK_SET1", "+0x110 |= 1；+0x11c=param"),
 "0x6f083af0": ("STRSET_CLEAR", "同 80c80"),
 "0x6f083b30": ("STRSET_FLAG", "清→赋值 + +0x114 |= 1"),
 "0x6f083b90": ("STRSET_FLAG", "清→赋值 + +0x114 |= 2"),
 "0x6f083bf0": ("STRSET_FLAG", "清→赋值 + +0x114 |= 4"),
 "0x6f084260": ("SET2", "双值存 +0x19c/1a0"),
 "0x6f084860": ("STRSET_CLEAR", "同 80c80"),
 "0x6f0848a0": ("STRSET_CLEAR", "同 80c80"),
 "0x6f0853b0": ("MASK_SET1", "+0x190 |= 1；+0x198=param"),
 "0x6f0853d0": ("MASK_SET4", "+0x190 |= 8；+0x1b4..1c0 4 值"),
 "0x6f0853f0": ("MASK_SET4", "+0x190 |= 0x80；+0x1c4..1d0 4 值"),
 "0x6f085410": ("MASK_SET1", "+0x190 |= 0x40；+0x1d8=param"),
 "0x6f085430": ("INTERN", "串 intern（EditBoxHandlers.cpp:0x15c/0x15d）→+0x194；param!=0 时 +0x190 |= 0x10"),
 "0x6f085490": ("MASK_SET4", "+0x190 |= 4；+0x1a4..1b0 4 值"),
 "0x6f0854b0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f0854e0": ("MASK_SET1", "+0x190 |= 0x20；+0x1d4=param"),
 "0x6f085500": ("MASK_SET2", "+0x190 |= 2；+0x19c/1a0 2 值"),
 "0x6f085d00": ("MASK_SET1", "+0x1ac |= 8；+0x1bc=param"),
 "0x6f085d50": ("MASK_SET1", "+0x1ac |= 2；+0x1b4=param"),
 "0x6f085d70": ("MASK_SET1", "+0x1ac |= 1；+0x1b0=param"),
 "0x6f085d90": ("MASK_SET1", "+0x1ac |= 4；+0x1b8=param"),
 "0x6f085db0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f085de0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f0860b0": ("MASK_SET2", "+0x114 |= 2；+0x10c/110 2 值"),
 "0x6f0860e0": ("MASK_SET2", "+0x114 |= 1；+0x104/108 2 值"),
 "0x6f0866a0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f0866d0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f086700": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f086730": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f086e30": ("SCOPE_CHK", "scope 引用检查（位 0x200 门）：+0x44 链走→比当前模板名→+0x48&0x200→87940/87790 查找、新节点 +0x18=宿主；返回 1 空/2 无链/3 门拒/0 成"),
 "0x6f087fa0": ("COLRD", "颜色读取器：3×ReadFloat+可选第 4（缺省 1.0，非','才消费）→4 值输出；门控 *(in_ECX+8)&1"),
 "0x6f088170": ("MASK_SET4", "+0x21c |= 2；+0x20c..218 4 值"),
 "0x6f088190": ("MASK_SET4", "+0x21c |= 1；+0x1fc..208 4 值"),
 "0x6f088990": ("SCOPE_CHK", "同 86e30（门 +0x2c==0xf；89760/895b0 查找；新节点 +0x1c=p2）"),
 "0x6f088c60": ("ENUMTBL", "2 对查表 DAT_6f959fb8（未中 0）"),
 "0x6f088c90": ("NAMEVAL", "sprintf→Ordinal_508('MULTISELECT') 校验面"),
 "0x6f089c50": ("MASK_SET1", "+0x1b8 |= 2；+0x1c0=param"),
 "0x6f089d70": ("MASK_SET1", "+0x1b8 |= 8；+0x1c4=param"),
 "0x6f089db0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08a1e0": ("ENUMTBL", "3 对名查表 PTR_DAT_6f95a0d4（Ordinal_508 比对→值）；未中→fbc0+错误"),
 "0x6f08a480": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08a4b0": ("MASK_SET1", "+0x11c |= 4；+0x128=param"),
 "0x6f08a4d0": ("MASK_SET2", "+0x11c |= 1；+0x120/124 2 值"),
 "0x6f08a6e0": ("ENUMTBL", "6 对名查表 DAT_6f95a164（Ordinal_508）"),
 "0x6f08a7a0": ("ENUMTBL", "3 对名查表 DAT_6f95a14c"),
 "0x6f08ad70": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08ada0": ("SET1", "直存 +0x134=param"),
 "0x6f08adb0": ("MASK_SET1", "+0x104 |= 8；+0x124=param"),
 "0x6f08add0": ("MASK_SET4", "+0x104 |= 1；+0x108..114 4 值"),
 "0x6f08adf0": ("SET1", "直存 +0x118=param"),
 "0x6f08ae00": ("MASK_SET1", "+0x104 |= 2；+0x11c=param"),
 "0x6f08ae20": ("MASK_SET1", "+0x104 |= 4；+0x120=param"),
 "0x6f08b170": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08b700": ("STRSET_CLEAR", "同 80c80"),
 "0x6f08b730": ("STRSET_CLEAR", "同 80c80"),
 "0x6f08b760": ("STRSET_CLEAR", "同 80c80"),
 "0x6f08ba30": ("MENUHASH", "Menu 哈希 push：+0x194 头/+0x198 count/+0x19c data(+0x1a0 grow) 8B 节点 {Ordinal_507 intern 串, 值}（MenuHashNode.cpp:0x51）"),
 "0x6f08c0d0": ("MASK_SET1", "+0x190 |= 4；+0x1bc=param"),
 "0x6f08c0f0": ("MASK_SET1", "+0x190 |= 3；+0x1b8=param"),
 "0x6f08c110": ("MASK_SET1", "+0x190 |= 1；+0x1a4=param"),
 "0x6f08c130": ("MASK_SET4", "+0x190 |= 2；+0x1a8..1b4 4 值"),
 "0x6f08c760": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08c790": ("MASK_SET1", "+0x190 |= 1；+0x1c4=param"),
 "0x6f08c7b0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08c7e0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08cda0": ("MASK_SET1", "+0x1b8 |= 2；+0x1b4=param"),
 "0x6f08cdc0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08cdf0": ("MASK_SET1", "+0x1b8 |= 1；+0x1b0=param"),
 "0x6f08ce10": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08d230": ("MASK_SET1", "+0x1b0 |= 1；+0x1a8=param"),
 "0x6f08d250": ("MASK_SET1", "+0x1b0 |= 4；+0x1a4=param"),
 "0x6f08d270": ("MASK_SET1", "+0x1b0 |= 2；+0x1a0=param"),
 "0x6f08d290": ("MASK_SET1", "+0x1b0 |= 8；+0x1ac=param"),
 "0x6f08d2b0": ("STRSET", "空串守卫→句柄赋值"),
 "0x6f08d580": ("MASK_SET1", "+0x194 |= 1；+0x190(400)=param"),
}

FAM_DESC = OrderedDict([
 ("NEXT",      "语句值读取原语（token/数值/名字三出口）"),
 ("RD_FLOAT",  "ReadFloat（0x101 浮点直采/0x100 整型转换）"),
 ("RD_STRING", "ReadString（0x102）"),
 ("RD_RAW",    "ReadRaw（不验型，交 910）"),
 ("EXPECT",    "ExpectToken（逗号/花括号消费）"),
 ("ERR_DUP",   "错误面·重复"),
 ("ERR_EXP",   "错误面·期望不符"),
 ("ERR_UNEXP", "错误面·意外 token"),
 ("ERRLIC",    "错误面·file//line 前缀格式化"),
 ("TOKNAME",   "token→名表（0x100..0x1ea 8B 槽）"),
 ("BLOCK_TEX",   "语句块解析体·Texture"),
 ("BLOCK_FONT",  "语句块解析体·Font/Text"),
 ("BLOCK_SPRITE","语句块解析体·Sprite/StatusBar"),
 ("BLOCK_LAYER", "语句块解析体·Layer"),
 ("ITEM_TEX",    "纹理/串条目读取（带名+scope 引用）"),
 ("ITEM_TEX_AM", "同上+alpha 模式内联文法"),
 ("INHERIT_APPLY",  "INHERITS 应用主链（0x430 行拷贝+属性环）"),
 ("INHERIT_RESOLVE","INHERITS 模板名逐作用域解析"),
 ("SCOPE_CHK",  "scope 引用检查（Texture/String 作用域域）"),
 ("STRSET",      "串句柄 setter·守卫直赋"),
 ("STRSET_CLEAR","串句柄 setter·先清后赋"),
 ("STRSET_FLAG", "串句柄 setter·赋值+位旗标"),
 ("RCASSIGN",    "RCString 句柄赋值本体"),
 ("TMPL_GET",    "当前模板名 getter"),
 ("SET1", "字段 setter·单值"),
 ("SET2", "字段 setter·双值"),
 ("SET4", "字段 setter·四值"),
 ("MASK_SET1", "位掩码 setter·1 值"),
 ("MASK_SET2", "位掩码 setter·2 值"),
 ("MASK_SET4", "位掩码 setter·4 值"),
 ("ARRPUSH",  "动态数组 push"),
 ("ARRLIGHT", "LightNode 数组重设"),
 ("TEXHASH",  "TextureHashNode 列表重置"),
 ("MENUHASH", "Menu 哈希 push"),
 ("EVENTREG", "事件处理器注册（FrameHandlers.cpp）"),
 ("NODE_NEW", "节点装配（SetPoint 等）"),
 ("INTERN",   "具名串 intern"),
 ("ENUMTBL",  "枚举名/值→值 查表"),
 ("NAMEVAL",  "名校验表（调试/断言面）"),
 ("ANCHOR",   "锚点名→槽位（0..8）"),
 ("HASHLOOK", "具名哈希查找"),
])

# 分类附加机械断言：家族→必须出现的模式
FAM_REQUIRE = {
 "STRSET":      ["FUN_6f051310"],
 "STRSET_CLEAR":["FUN_6f051310("],
 "STRSET_FLAG": ["FUN_6f051310"],
 "RCASSIGN":    ["FUN_6f0510b0"],
 "TMPL_GET":    ["+ 0x1c"],
 "NEXT":        ["FUN_6f06d6d0", "0x1ea"],
 "RD_FLOAT":    ["0x101", "0x100"],
 "RD_STRING":   ["0x102"],
 "EXPECT":      ["FUN_6f07fa80"],
 "TOKNAME":     ["0x1ea"],
 "ERR_DUP":     ["Found duplicate"],
 "ERR_EXP":     ["Expected", "but found"],
 "ERR_UNEXP":   ["Unexpected token"],
 "ANCHOR":      ["DAT_6fb660ac"],
 "ENUMTBL":     ["do {"],
 "INTERN":      ["Ordinal_507"],
 "EVENTREG":    ["Ordinal_401", "Ordinal_403"],
 "ARRLIGHT":    ["AULIGHTNODE"],
 "TEXHASH":     ["AUTEXTUREHASHNODELISTNODE"],
 "MENUHASH":    ["MenuHashNode"],
 "INHERIT_APPLY": ["0x430", "0x18a", "0x18b", "FUN_6f0785b0", "FUN_6f07ac70", "FUN_6f06aef0"],
 "INHERIT_RESOLVE": ["FUN_6f07f050"],
 "BLOCK_TEX":   ["IFDFile.cpp", "0x18a", "FUN_6f07f860"],
 "BLOCK_FONT":  ["IFDFile.cpp", "Error, font name needed!", "0x16b"],
 "BLOCK_SPRITE":["IFDFile.cpp", "DISABLE", "ALPHAKEY"],
 "BLOCK_LAYER": ["BACKGROUND", "ARTWORK_OVERLAY", "HIGHLIGHT"],
 "ITEM_TEX_AM": ["DISABLE", "ALPHAKEY"],
 "SCOPE_CHK":   ["FUN_6f0516f0", "Ordinal_508"],
 "COLRD":       ["FUN_6f07f8b0", "0x2c"],
 "ARRPUSH":     ["FUN_6f07"],
 "HASHLOOK":    ["Ordinal_590", "Ordinal_508"],
}

# 位掩码断言：addr → (掩码寄存器偏移字面量, 位值字面量)
MASK_ASSERT = {
 "0x6f075b30": ("0x50", "8"), "0x6f075d00": ("0x50", "2"), "0x6f075f00": ("0x50", "1"),
 "0x6f075cb0": ("0x50", "4"),
 "0x6f081470": ("0x104", "1"), "0x6f081490": ("0x104", "2"), "0x6f08adb0": ("0x104", "8"),
 "0x6f08add0": ("0x104", "1"), "0x6f08ae00": ("0x104", "2"), "0x6f08ae20": ("0x104", "4"),
 "0x6f083a10": ("0x110", "2"), "0x6f083ad0": ("0x110", "1"),
 "0x6f083a40": ("0x114", "8"), "0x6f083b30": ("0x114", "1"), "0x6f083b90": ("0x114", "2"), "0x6f083bf0": ("0x114", "4"),
 "0x6f0860b0": ("0x114", "2"), "0x6f0860e0": ("0x114", "1"),
 "0x6f08a4b0": ("0x11c", "4"), "0x6f08a4d0": ("0x11c", "1"),
 "0x6f081fb0": ("400", "2"), "0x6f081fd0": ("400", "0x100"), "0x6f082000": ("400", "1"),
 "0x6f082020": ("400", "4"), "0x6f082040": ("400", "0x20"), "0x6f082060": ("400", "8"),
 "0x6f082090": ("400", "0x10"), "0x6f0820b0": ("400", "0x80"), "0x6f082140": ("400", "0x40"),
 "0x6f0853b0": ("400", "1"), "0x6f0853d0": ("400", "8"), "0x6f0853f0": ("400", "0x80"),
 "0x6f085410": ("400", "0x40"), "0x6f085490": ("400", "4"), "0x6f0854e0": ("400", "0x20"),
 "0x6f085500": ("400", "2"), "0x6f08c0d0": ("400", "4"), "0x6f08c0f0": ("400", "3"),
 "0x6f08c110": ("400", "1"), "0x6f08c130": ("400", "2"), "0x6f08c790": ("400", "1"),
 "0x6f085d00": ("0x1ac", "8"), "0x6f085d50": ("0x1ac", "2"), "0x6f085d70": ("0x1ac", "1"), "0x6f085d90": ("0x1ac", "4"),
 "0x6f089c50": ("0x1b8", "2"), "0x6f089d70": ("0x1b8", "8"),
 "0x6f08cda0": ("0x1b8", "2"), "0x6f08cdf0": ("0x1b8", "1"),
 "0x6f08d230": ("0x1b0", "1"), "0x6f08d250": ("0x1b0", "4"), "0x6f08d270": ("0x1b0", "2"), "0x6f08d290": ("0x1b0", "8"),
 "0x6f088170": ("0x21c", "2"), "0x6f088190": ("0x21c", "1"),
 "0x6f08d580": ("0x194", "1"),
}

def main():
    out = io.StringIO()
    A = []  # 断言
    def check(name, cond):
        A.append((name, bool(cond)))

    hb = {}
    hb.update(load_bodies(RAW_82A))
    hb.update(load_bodies(RAW_82B))
    cb = {}
    cb.update(load_bodies(RAW_E85A))
    cb.update(load_bodies(RAW_E85B))
    cb.update(load_bodies(RAW_E85C))
    check("处理器体 106", len(hb) == 106)
    check("闭包体 152", len(cb) == 152)
    check("两集合不相交", not (set(hb) & set(cb)))
    check("分类覆盖 152/152", set(CLS) == set(cb))

    # 家族计数
    fam_count = OrderedDict()
    for a, (f, _) in sorted(CLS.items(), key=lambda kv: int(kv[0], 16)):
        fam_count[f] = fam_count.get(f, 0) + 1

    # FAM_REQUIRE 机械断言
    for addr, (f, _) in CLS.items():
        for pat in FAM_REQUIRE.get(f, []):
            check("%s %s 含 %s" % (addr, f, pat), pat in cb[addr])
    # MASK_ASSERT 机械断言（位与偏移均在体文本中出现）
    for addr, (off, bit) in MASK_ASSERT.items():
        f = CLS[addr][0]
        assert f.startswith("MASK_SET") or f == "STRSET_FLAG", (addr, f)
        pc = cb[addr]
        check("%s 掩码位 %s" % (addr, bit),
              ("| " + bit) in pc or ("| " + bit + ")") in pc or re.search(r"\|\s*%s\b" % re.escape(bit), pc) is not None)
        check("%s 偏移 %s" % (addr, off),
              ("in_ECX + " + off) in pc or ("in_ECX + 0x" + "%x" % int(off, 0)) in pc
              or (off.startswith("0x") is False and ("in_ECX + " + str(int(off))) in pc))

    # 处理器→被调映射（剔除签名行自引用）
    hmap = OrderedDict()
    for a in sorted(hb, key=lambda x: int(x, 16)):
        calls = fun_calls(hb[a]) - {a}
        hmap[a] = sorted(calls, key=lambda x: int(x, 16))
    # 闭包覆盖校验：处理器直接被调中属于 0x6f05/0x6f07/0x6f08 带的应全部在 cb（CRT 0x6f77 除外）
    missing = set()
    for a, cs in hmap.items():
        for c in cs:
            if c.startswith("0x6f77") or c in cb or c in hb:
                continue
            missing.add(c)
    check("处理器直接被调无未覆盖引擎函数（0x6f05..0x6f08 带）", len(missing) == 0)

    # E-0083 联表解析：fnA → [(型, token, 名)]
    rows = []
    sec3 = False
    for line in open(SUM_83, "r", encoding="utf-8"):
        if line.startswith("## 三、"):
            sec3 = True; continue
        if sec3:
            m = re.match(r"\|\s*(\d+)\s*\|\s*(\d+)\s*\|\s*(0x[0-9a-f]+)\s*\|\s*([A-Za-z]+)\s*\|\s*(0x[0-9a-f]+)\s*\|", line)
            if m:
                rows.append((int(m.group(1)), int(m.group(2)), int(m.group(3), 16), m.group(4), m.group(5).lower()))
    check("E-0083 联表 170 行", len(rows) == 170)
    fna_set = set(r[4] for r in rows)
    check("联表 fnA 集合==106 体集合", fna_set == set(hb))

    # ============ 摘要输出 ============
    w = out.write
    w("# E-0085 FDF 值语义第二刀：106 属性处理器被调闭包 152 体逐体分类\n")
    w("# probe_e0085_value_semantics.py 确定性重生成（无时间戳；UTF-8/LF）\n")
    w("# 身份：Game.dll sha256=%s\n" % GAME_SHA)
    w("# 输入：e82a(处理器 84 体)+e82b(22 体，随 e0083 刀)+e85a(51)+e85b(51)+e85c(50)\n")
    w("# 方法：闭包自 e82a/e82b raw 机械提取（签名行自引用剔除、CRT 0x6f77 剔除）→ 查库\n")
    w("#       （docs/evidence 全文 + summaries + raw 全库 grep 'int FUN_x('）零体在库 → e85a/b/c 投桥\n")
    w("#       → 本分类表为逐体通读裁定 + MASK/家族机械断言双向校验\n")
    w("\n# 断言：%d/%d 通过\n" % (sum(1 for _, ok in A if ok), len(A)))
    fails = [n for n, ok in A if not ok]
    for n in fails:
        w("# 断言失败: %s\n" % n)
    if fails:
        for n in fails:
            print("FAIL:", n)
        raise SystemExit("assertions failed: %d" % len(fails))

    w("\n## 一、覆盖与闭包\n\n")
    w("- 106 处理器体（e82a/e82b）直接被调共引 %d 个地址；剔除签名行自引用与 CRT 0x6f77xxxx 后，\n"
      "  引擎带（0x6f05..0x6f08）闭包 = **152 函数**（含值读取五族本体）；docs/evidence+summaries+raw\n"
      "  全库 grep `int FUN_x(` 零体在库 → e85a/b/c 三 job 全 152/152 ok（见 raw sha 摘要节）。\n" % (len(set().union(*[fun_calls(hb[a]) for a in hb]))))
    w("- 处理器直接被调断言：0x6f05..0x6f08 带内无未覆盖函数（闭包=闭，未投第三层被调——见未决）。\n")

    w("\n## 二、值读取五族与错误面（E-0083 未决①核心）\n\n")
    w("**FUN_6f07fcf0 = 语句值读取原语（NextValue）**——106 处理器骨架的首环：\n")
    w("```\n")
    for ln in ("if ((*(byte *)(in_ECX + 2) & 2) == 0) {", "  iVar2 = FUN_6f06d6d0();",
               "    in_ECX[2] = in_ECX[2] | 3;", "    if (iVar2 == 0x1ea) {",
               "      uVar1 = *(undefined4 *)(*in_ECX + 0x28);",
               "      uVar1 = FUN_6f07fdc0();", "    *param_2 = *(undefined4 *)(*in_ECX + 0x24);"):
        assert ln in cb["0x6f07fcf0"], ln
        w("  " + ln + "\n")
    w("```\n")
    w("- 懒推进词法器 FUN_6f06d6d0（E-0014/E-0086 词法器本体）；token==0→FUN_6f07fa50（EOF 错误面，体=残项）；\n"
      "  -2→0；成功置语句游标 flags|=3（bit0 已消费/bit1 已取值）。再次进入且 bit1 已置→直接返回 0（值序列终止）。\n")
    w("- token 0x1ea 特例：名字取自语句对象 +0x28 字段（非 fdc0 名表）；数值**恒**读语句对象 +0x24；返回 token。\n\n")
    w("**FUN_6f07f8b0 = ReadFloat**：`0x101`→值按 float 直接采纳；`0x100`→(int) 转 float（**E-0086 事实⑤ strtol→0x100 整数字面量互证**）；\n其他 token→fdc0(名)+faa0 报错返回 0。\n\n")
    w("**FUN_6f07f9c0 = ReadString**：`0x102`→直接返回语句对象值；否则 fdc0+faa0 报错返回 0。\n\n")
    w("**FUN_6f07f860 = ExpectToken(t)**：fcf0 取名与 t 比对，不等→FUN_6f07fa80(t,got)（fa80 体=残项）；\n"
      "**FUN_6f07f890 = ExpectToken 变体**（token 已读，仅比对，名由第三参给——块体在期望 '{' 时用）。\n\n")
    w("**FUN_6f07f950 = ReadRaw**：fcf0 后不验型直交 FUN_6f07f910（f910 体=残项①）；E-0052「默认工厂助手」\n在属性面中的真实角色 = **无类型约束值读取**（b770 case 0x1d9 TextLength 消费实证）。\n\n")
    w("**错误面**（均置解析态 in_ECX[2]|=1，经错误宿主 vtable[+0xc] 输出）：\n")
    w("- fa10 `Error (%s:%d): Found duplicate \"%s\"`；faa0 `Expected \"%s\", but found \"%s\"`；fb40 `Unexpected token \"%s\"`。\n")
    w("- fbc0 = file//line 前缀格式化→静态缓冲 DAT_6fbb99a0；调用方恒以 (ctx+0x34 文件名, 名或行) 双参传入，\n"
      "  配「(%s//%d) …」文面。Ghidra 伪码只显返回缓冲指针（63B 体），双参格式化细节=残项③。\n")
    w("- fdc0 = TokenName：<0x100→表 `&DAT_6fbb9aa8 + tok*2`；>0x1ea 钳到 0x1ea；否则 `*(基 + tok*8 + 0xc)`——\n  **token 名表 0x100..0x1ea 每项 8B 槽 +0xc 基**（结构锚，基址 dump=未决④）。\n\n")

    w("## 三、语句块解析体四件 + 条目/继承链（FDF 值文法定案层）\n\n")
    w("公共骨架（b2c0/b770/c990/c640 同构）：读首值（0x102 名）→ INHERITS `0x18a` 分支（E-0079 ③字节级实证）→\n")
    w("f890(0x7b='{') → 循环 fcf0 直至 0x7d='}'，每 case 内值间 f860(0x2c=',')；缺省 case→「(%s//%d) Warning, unknown keyword in context: %s」。\n")
    w("定位锚：Ordinal_401(tag 字节数,\"IFDFile.cpp\",行) 分配——**模板对象即 IFDFile.cpp 域**（E-0065 工厂层行号系同源）。\n\n")
    w("### 文法定案（字节级）\n\n")
    w("- **颜色文法** = `R,G,B[,A]`：3×ReadFloat + 探测 fcf0，非 `,` 才消费第 4 值，**A 缺省 1.0**；\n"
      "  逐字节 `(((r&0xff)<<8|g&0xff)<<8|b&0xff)<<8|a&0xff` 包 dword（b770 +0x4c/+0x50、c990 +0x34）。\n"
      "  float→byte 钳位 helper=FUN_6f7712e0（CRT 带，体=残项②）；独立实现 FUN_6f087fa0（SelectedColor/FocusColor 族）+ 门控 *(in_ECX+8)&1（语义未决⑧）。\n")
    w("- **锚点名→槽位** = FUN_6f0729c0 线性扫 DAT_6fb660ac[0..9)，未中 -1→「Error, expected anchor point, found \\\"%s\\\"」。\n")
    w("- **SetPoint 文法六段** = 数值, 锚, \"帧名\"(≤0x40 Ordinal_501 拷 64B), 数值, 锚, x, y → FUN_6f073540 节点\n  {x@+0,y@+4,anchorFrom@+8,anchorTo@+c} + FUN_6f051310(名句柄)；两锚均 -1 则整条丢弃（b770/c990 同构）。\n")
    w("- **Layer 值文法** = INT 0..4 | 名 `BACKGROUND`=0/`ARTWORK`=2/`ARTWORK_OVERLAY`=3/`HIGHLIGHT`=4（超域警告\n  「layer must be in the range of 0 to %d」%d=4）。块内语句 `0x119 Texture`/`0x11a String` **直接复用属性处理器** 74f80/74540，\n  `0x1dc`/`0x1dd` = scope 引用（8ff0/8ea0 查，未中报「texture|string %s not defined in scope!」→ 71f10/71e20 push）。\n")
    w("- **AlphaMode 枚举** = `DISABLE`=0/`ALPHAKEY`=1/`BLEND`=2/`DAT_6f958078 名`=3→+0x38（c990 case 0x11d；e240 未命中 scope 时内联同文法：先试模式名、命中则下一串才是文件）。\n")
    w("- **Justification 枚举**：JustH token `0x178/0x179/0x17a`→1/2/4→+0x5c；JustV `0x175/0x176/0x177`→8/0x10/0x20→+0x60（b770）。\n")
    w("- **TextLength**（0x1d9）用 f950 无型读取（b770 实证）。\n")
    w("- **纹理条目文法** = `[0x1ab 名] 串[,串]`：0x1ab 名→Ordinal_507 intern；串 scope 查命中→引用复用；未中→新对象\n（401(0x90,\"IFDFile.cpp\")+623c0）；e000/e240 分别为不带/带 alpha 内联变体（db40/dee0/dab0 族消费）。\n")
    w("- **Backdrop 块**（b2c0）case：0x121 背景串、0x122 tile→+0x2c=1、0x123 insets 4f→+0x38..0x44、0x125 角旗串→82e90 校验→+0x28、\n  0x126/0x127 size f→+0x30/+0x34、0x12e 边串（+0x28 未设→0xff 特例）。\n")
    w("- **Font/Text 块**（b770）case：0x16b=**Font**（串+height→+0x34，『Error, font name needed!』——E-0079 ③ 0x16b=Font 字节实证）、\n  0x16c FontColor、0x170/0x171 Just、0x172 JustOffset、0x173 ShadowColor、0x174 ShadowOffset、0x180 Height→+0x70、\n  0x1b8 SetPoint、0x1d8 Text（『Error, no text specified!』）、0x1d9 TextLength、0x1e0 Width→+0x6c。\n")
    w("- **Sprite 块**（c990）case：0x11d AlphaMode、0x11e 相机+2f、0x144 颜色、0x163 文件串、0x180 Height、0x1b8 SetPoint、\n  0x1da 4f→+0x48/+0x50/+0x44/+0x4c、0x1e0 Width。\n\n")
    w("### INHERITS 应用主链（FUN_6f07c2b0，与 E-0027/E-0088/E-0065 互证）\n\n")
    w("```\n")
    for ln in ("puVar3 = (undefined4 *)(DAT_6fbb898c + 4 + puVar2[0xb] * 0x430);",
               "for (iVar5 = 0x101; iVar5 != 0; iVar5 = iVar5 + -1) {",
               "iVar5 = FUN_6f0785b0(in_ECX,local_448,puVar2,local_42c,uVar1)",
               "if (iVar5 == 0x18b) {", "puVar2[0xd] = 1;"):
        assert ln in cb["0x6f07c2b0"], ln
        w("  " + ln + "\n")
    w("```\n")
    w("- 模板按名（Ordinal_590 哈希→a990）查；**每型行 0x430B 从 DAT_6fbb898c+4+型*0x430 拷 0x101(=257) dword 栈副本**\n  ——E-0066 每型行布局的解析侧消费直证；`WITHCHILDREN` 0x18b 串→模板对象 +0x34[0xd]=1 → FUN_6f07aae0 施加（E-0027 入口）；\n  param_1==0 时走 FUN_6f06aef0 全局查+67e00（嵌套查顶层——E-0027 口径字节复证）；循环体=FUN_6f0785b0 **属性环**（E-0066 主环）。\n")
    w("- INHERITS 模板名解析（FUN_6f078d50）：名首 `/`→直查；否则当前前缀作用域迭代器（f050/dc50/eed0）逐层拼 `%s/%s`\n  → 全局哈希 DAT_6fbb8a60/68（桶掩码 DAT_6fbb8a68）查名。\n\n")

    w("## 四、setter 逐体分类表（152 行全量）\n\n")
    w("| addr | 家族 | 语义 | 断言 | \n|---|---|---|---|\n")
    for a in sorted(CLS, key=lambda x: int(x, 16)):
        f, note = CLS[a]
        marks = []
        if a in MASK_ASSERT:
            marks.append("mask")
        if f in FAM_REQUIRE:
            marks.append("req")
        w("| %s | %s | %s | %s |\n" % (a, f, note, "+".join(marks) or "-"))

    w("\n家族图例与计数：" + "；".join("%s×%d" % (k, v) for k, v in fam_count.items()) + "\n")
    w("\n三套运行时对象位掩码面（与 E-0083 store 偏移可对齐）：\n")
    w("- Backdrop 面：+0x50 旗标{1,2,4,8} + 值域 +0x84/+0x88/+0x8c&+0x94/+0x9c（BackdropTile*/BlendAll/EdgeFile 族）。\n")
    w("- FontString/TextFrame 面：+0x190(十进制 400 写法) 位掩码 {1,2,4,8,0x10,0x20,0x40,0x80,0x100} + 值域 +0x194..+0x1f8：\n  1×FontHeight(+0x194)、4×FontColor(+0x198..1a4)、4×(+0x1a8..1b4)、4×Disabled(+0x1b8..1c4)、4×Shadow(+0x1c8..1d4)、\n  2×JustOffset(+0x1d8..dc)、2×ShadowOffset(+0x1e0..e4)、串名(+0x1e8 intern)、FontFlags(+0x1f8)。\n")
    w("- EditBox 面（EditBoxHandlers.cpp）：+0x190 同掩码复用 + 值域 +0x194..+0x1f8（5430 intern 条件位 0x10）。\n")
    w("- 其他小对象面：+0x104/+0x110/+0x114/+0x11c/+0x1ac/+0x1b0/+0x1b8/+0x21c 各自旗标掩码（行见上表 mask 标记）。\n")
    w("- 枚举查表（ENUMTBL）：3 对 DAT_6f959c48/DAT_6fb661d0/DAT_6fb661e8、2 对 DAT_6f959fb8、6 对 DAT_6f95a164、\n  3 对 DAT_6f95a14c、3 对名查 PTR_DAT_6f95a0d4——**表内容 dump=未决⑤**。\n")
    w("- 名校验表（NAMEVAL）：8 名 PTR_DAT_6f959db0(CornerFlags)、8 名 PTR_s_FIXEDSIZE(FrameStyle)、11 名 PTR_s_AUTODOWN(ControlStyle)、\n  11 名 PTR_s_BOUNDINGFRAMEREPOSITION、7 名 PTR_DAT_6f956b44、'OUTLINE'、'MULTISELECT'——调试/断言面（不写帧对象）。\n\n")

    w("## 五、处理器→被调链联表（106 处理器 × E-0083 名字）\n\n")
    w("| fnA | 型/token/名（E-0083 表三） | 直接被调（本窗分类） |\n")
    w("|---|---|---|\n")
    by_fna = OrderedDict()
    for r in rows:
        by_fna.setdefault(r[4], []).append(r)
    for a in sorted(hb, key=lambda x: int(x, 16)):
        entries = by_fna.get(a, [])
        names = " ".join("t%d/%s/0x%x" % (r[1], r[3], r[2]) for r in entries)
        chain = " ".join("%s:%s" % (c, CLS[c][0]) if c in CLS else ("HB" if c in hb else "CRT" if c.startswith("0x6f77") else c)
                         for c in hmap[a])
        w("| %s | %s | %s |\n" % (a, names, chain))

    w("\n## 六、token 域观察（互证与张力）\n\n")
    w("- 解析域 token 实锚：`0x100`=整数字面量（8b0 整转浮 + E-0086 strtol 双证）、`0x101`=浮点字面量、`0x102`=字符串字面量、\n"
      "  `0x2c`=','、`0x7b`='{'、`0x7d`='}'、`0x1ab`=条目名前缀、`0x18a`=INHERITS、`0x18b`=WITHCHILDREN、`0x1ea`=fdc0 名表上限/语句对象名特例。\n")
    w("- **语句 token 与属性 token 同域复用**：Layer 块内 `0x119/0x11a` 即 Texture/String 语句名；另有块域专用 token\n  （0x11d/0x11e/0x121..0x12e/0x144/0x163/0x1dc/0x1dd），其中多者不在 170 属性 token 集内——语句名空间的独立子集，\n  名字定名须 fdc0 名表 dump（未决④⑥）。\n")
    w("- **与 E-0079 字典 +1 位移张力**：E-0079 定案字典列值=词法 token+1（列 0x101..0x1ea）。本刀 fdc0 表按 token 直索引\n  （0x100..0x1ea 槽），两表并存皆 8B/槽结构；字典列 0x101..0x1ea 与 fdc0 槽 0x100..0x1e9 的关系仍未定案——\n  本刀新增锚：fcf0 对 0x1ea 的特例（语句对象 +0x28）与 fdc0 的 >0x1ea 钳位，留未决⑦。\n")
    w("- 逗号 ',' 是**值分隔符而非终止符**：颜色第 4 值靠「探测非','」实现可选性（87fa0/b770/c990 同构）。\n\n")

    w("## 七、raw 身份与双跑\n\n")
    for p in (RAW_82A, RAW_82B, RAW_E85A, RAW_E85B, RAW_E85C):
        h = hashlib.sha256(open(p, "rb").read()).hexdigest()
        w("- `%s` sha256 %s\n" % (p.replace(ROOT + "/", ""), h))
    w("- 本摘要由 probe 确定性生成：双跑逐字节同哈希（登记流程验证）。\n")

    w("\n## 适用范围\n\n")
    w("- 152 体逐体语义分类、值读取五族与错误面、四语句块文法定案、INHERITS 应用链消费面、\n")
    w("  三套位掩码 setter 面、枚举/校验表结构、token 域观察。均为静态反编译（Ghidra 12.1.4）观察。\n")
    w("- **不含**：f910/fa50/fa80/6f7712e0/6f072080/6f072140/6f075160/6f075470/6f073150/6f073540/6f078c00 等\n")
    w("  闭包外层被调逐体（见未决①②）、枚举/名表内容 dump（未决⑤）、token 名表基址（未决④）、运行时行为。\n")
    w("\n## 未决\n\n")
    w("1. FUN_6f07f910（f950 的被调）体——RD_RAW 语义终局。\n")
    w("2. FUN_6f7712e0（float→byte 钳位）与 fa50/fa80（EOF/期望错误发射器）体。\n")
    w("3. fbc0 双参格式化细节（Ghidra 伪码仅显返回静态缓冲 DAT_6fbb99a0；caller 侧恒传 (文件名, 名/行)）。\n")
    w("4. fdc0 token 名表基址与 0x100..0x1ea 全表 dump（&DAT_6fbb9aa8 运行时表 + .rdata 静态表两处）。\n")
    w("5. 枚举查表内容 dump（DAT_6f959c48/6fb661d0/6fb661e8/6f959fb8/6f95a164/6f95a14c/6f95a0d4 名值对）。\n")
    w("6. 块域语句 token（0x11d/0x11e/0x121..0x12e/0x144/0x163/0x1dc/0x1dd）名字定名（依赖④）。\n")
    w("7. E-0079 字典列值+1 位移与 fdc0 槽表的关系（本刀新增 0x1ea 特例/钳位锚）。\n")
    w("8. COLRD 门控位 *(in_ECX+8)&1 语义（87fa0）。\n")
    w("9. 三套位掩码对象与 E-0053 拷贝集/RTTI 类布局对齐（沿 E-0083 未决②）。\n")

    data = out.getvalue()
    data = data.replace("\r\n", "\n")
    open(OUT, "w", encoding="utf-8", newline="\n").write(data)
    print("assertions: %d/%d" % (sum(1 for _, ok in A if ok), len(A)))
    print("wrote %s (%d bytes) sha256 %s" % (OUT, len(data.encode("utf-8")),
          hashlib.sha256(data.encode("utf-8")).hexdigest()))

if __name__ == "__main__":
    main()
