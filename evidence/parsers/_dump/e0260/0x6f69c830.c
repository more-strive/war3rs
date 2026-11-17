
void FUN_6f69c830(void)

{
  int *piVar1;
  bool bVar2;
  int iVar3;
  int iVar4;
  uint uVar5;
  int in_ECX;
  undefined4 uVar6;
  undefined4 uVar7;
  undefined4 *puVar8;
  undefined4 *puVar9;
  undefined4 *puVar10;
  undefined4 *puVar11;
  undefined4 uVar12;
  undefined4 *local_24c;
  undefined4 *local_248;
  undefined4 *local_244;
  undefined4 local_240;
  undefined4 local_23c;
  undefined4 local_238;
  uint local_234;
  undefined4 *local_230;
  undefined4 *local_228;
  undefined4 *local_224;
  undefined4 *local_220;
  int local_21c;
  undefined4 local_218;
  undefined4 *local_214;
  undefined4 *local_210;
  undefined4 *local_20c;
  int local_208;
  uint local_204;
  undefined1 local_200 [4];
  undefined4 local_1fc;
  undefined4 local_1f8;
  int *local_1f4;
  undefined4 *local_1f0;
  undefined4 *local_1ec;
  undefined4 *local_1e8;
  undefined4 local_1e4;
  undefined4 local_1e0;
  undefined4 local_1dc;
  uint local_1d8;
  undefined4 *local_1d4;
  undefined4 local_1d0;
  undefined4 local_1cc;
  uint local_1c8;
  undefined4 local_1a8 [101];
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f92d938;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_208 = in_ECX;
  FUN_6f69b150(local_14);
  local_8 = 0;
  iVar3 = FUN_6f037350();
  if (iVar3 == 0) {
    if (local_1f4 != (int *)0x0) {
      piVar1 = local_1f4 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*local_1f4)();
      }
LAB_6f69c8a2:
      local_1f4 = (int *)0x0;
    }
  }
  else if (*(int *)(iVar3 + 0xc) == 0x2b61676c) {
    FUN_6f1d8c90(*(undefined4 *)(iVar3 + 0x54));
  }
  else if (local_1f4 != (int *)0x0) {
    piVar1 = local_1f4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 != 0) goto LAB_6f69c8a2;
    (**(code **)*local_1f4)();
    local_1f4 = (int *)0x0;
  }
  iVar3 = FUN_6f037350();
  if (iVar3 == 0) {
    if (local_1d4 != (undefined4 *)0x0) {
      piVar1 = local_1d4 + 1;
      *piVar1 = *piVar1 + -1;
      if (*piVar1 == 0) {
        (**(code **)*local_1d4)();
      }
LAB_6f69c90f:
      local_1d4 = (undefined4 *)0x0;
    }
  }
  else if (*(int *)(iVar3 + 0xc) == 0x2b61676c) {
    FUN_6f0380b0(*(undefined4 *)(iVar3 + 0x54));
  }
  else if (local_1d4 != (undefined4 *)0x0) {
    piVar1 = local_1d4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 != 0) goto LAB_6f69c90f;
    (**(code **)*local_1d4)();
    local_1d4 = (undefined4 *)0x0;
  }
  iVar3 = FUN_6f1c3330(*(undefined1 *)(in_ECX + 0x15));
  local_204 = *(undefined4 *)(iVar3 + 0x34);
  local_218 = 1;
  local_1d0 = local_204;
  FUN_6f272150(&LAB_6f69f580,&local_218);
  local_1f8 = *(undefined4 *)(in_ECX + 0x2c);
  local_1cc = local_218;
  local_1fc = *(undefined4 *)(in_ECX + 0x28);
  FUN_6f02f150();
  if (local_1f4 != (int *)0x0) {
    iVar3 = (**(code **)(*local_1f4 + 0x1c))();
    iVar4 = FUN_6f63a8d0();
    if (iVar3 == iVar4) {
      bVar2 = true;
      goto LAB_6f69c9e0;
    }
  }
  bVar2 = false;
LAB_6f69c9e0:
  if (((*(int *)(in_ECX + 0x1c) == 0xd0003) || (*(int *)(in_ECX + 0x1c) == 0xd000d)) && (bVar2)) {
    bVar2 = true;
  }
  else {
    bVar2 = false;
  }
  if (((*(ushort *)(in_ECX + 0x18) & 4) != 0) || (local_21c = 0, bVar2)) {
    local_21c = 1;
  }
  puVar9 = (undefined4 *)0x0;
  local_210 = (undefined4 *)0x0;
  local_228 = (undefined4 *)0x0;
  puVar11 = (undefined4 *)0x0;
  local_20c = (undefined4 *)0x0;
  local_220 = (undefined4 *)0x0;
  puVar8 = (undefined4 *)0x0;
  local_214 = (undefined4 *)0x0;
  local_224 = (undefined4 *)0x0;
  local_8 = CONCAT31(local_8._1_3_,6);
  local_230 = local_1d4;
  if (((*(ushort *)(in_ECX + 0x18) & 8) != 0) && (local_21c == 0)) {
    local_210 = (undefined4 *)Ordinal_401(0x10,"NetUnit.cpp",0x5a8,0);
    if (local_210 == (undefined4 *)0x0) {
      local_210 = (undefined4 *)0x0;
    }
    else {
      local_210[1] = 0;
      local_210[2] = 0xffffffff;
      local_210[3] = 0xffffffff;
      *local_210 = CMoveReq::vftable;
      local_210[1] = 1;
    }
    puVar9 = local_210;
    local_228 = local_210;
    FUN_6f7732d0();
    FUN_6f773630(local_1fc,local_1f8,0);
    FUN_6f773530(*(ushort *)(local_208 + 0x18) >> 4 & 1);
    local_20c = (undefined4 *)Ordinal_401(0x10,"NetUnit.cpp",0x5ae,0);
    if (local_20c == (undefined4 *)0x0) {
      local_20c = (undefined4 *)0x0;
    }
    else {
      local_20c[1] = 0;
      local_20c[2] = 0xffffffff;
      local_20c[3] = 0xffffffff;
      *local_20c = CMoveReq::vftable;
      local_20c[1] = 1;
    }
    puVar11 = local_20c;
    local_220 = local_20c;
    FUN_6f7732d0();
    FUN_6f773630(local_1fc,local_1f8,0);
    FUN_6f773530(*(ushort *)(local_208 + 0x18) >> 4 & 1);
    if ((*(byte *)(local_208 + 0x18) & 0x10) != 0) {
      iVar3 = Ordinal_401(0x10,"NetUnit.cpp",0x5b4,0);
      if (iVar3 == 0) {
        local_214 = (undefined4 *)0x0;
      }
      else {
        local_214 = (undefined4 *)FUN_6f200970();
        if (local_214 != (undefined4 *)0x0) {
          local_214[1] = local_214[1] + 1;
        }
      }
      puVar8 = local_214;
      local_224 = local_214;
      FUN_6f7732d0();
      FUN_6f773630(local_1fc,local_1f8,0);
      FUN_6f773530(*(ushort *)(local_208 + 0x18) >> 4 & 1);
    }
    local_234 = *(ushort *)(local_208 + 0x18) >> 4 & 1;
    local_240 = 0;
    local_23c = 0;
    local_238 = 0;
    local_24c = puVar9;
    local_248 = puVar11;
    local_244 = puVar8;
    if ((*(ushort *)(local_208 + 0x18) & 0x40) == 0) {
      FUN_6f272150(FUN_6f69b4d0,&local_24c);
    }
    else {
      FUN_6f272110(FUN_6f69b4d0,&local_24c);
    }
  }
  local_1d8 = *(ushort *)(local_208 + 0x18) >> 4 & 1;
  local_1e4 = 0;
  local_1e0 = 0;
  local_1dc = 0;
  local_1f0 = puVar9;
  local_1ec = puVar11;
  local_1e8 = puVar8;
  if ((*(ushort *)(local_208 + 0x18) & 0x40) == 0) {
    FUN_6f272150(FUN_6f69d0c0,local_200);
  }
  else {
    FUN_6f272110(FUN_6f69d0c0,local_200);
  }
  FUN_6f78bfc0(0x24,FUN_6f69f500);
  iVar3 = local_21c;
  local_204 = 0;
  if (local_1c8 != 0) {
    puVar10 = local_1a8;
    do {
      if (iVar3 == 0) {
        uVar6 = puVar10[1];
        uVar7 = *puVar10;
      }
      else {
        uVar6 = 0;
        uVar7 = 0;
      }
      uVar12 = puVar10[-1];
      uVar5 = (uint)*(ushort *)(local_208 + 0x18);
      FUN_6f67e640(local_230,local_1f4,&local_1fc,&local_1f8,uVar7,uVar6);
      FUN_6f69bc60(uVar5,uVar12);
      puVar8 = local_214;
      puVar9 = local_210;
      puVar11 = local_20c;
      if (iVar3 != 0) break;
      puVar10 = puVar10 + 9;
      local_204 = local_204 + 1;
    } while (local_204 < local_1c8);
  }
  local_8._0_1_ = 2;
  if (puVar8 != (undefined4 *)0x0) {
    piVar1 = puVar8 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar8)();
    }
  }
  local_8._0_1_ = 1;
  if (puVar11 != (undefined4 *)0x0) {
    piVar1 = puVar11 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar11)();
    }
  }
  local_8 = (uint)local_8._1_3_ << 8;
  if (puVar9 != (undefined4 *)0x0) {
    piVar1 = puVar9 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar9)();
    }
  }
  local_8 = 7;
  if (local_1d4 != (undefined4 *)0x0) {
    piVar1 = local_1d4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1d4)();
    }
  }
  local_8 = 0xffffffff;
  if (local_1f4 != (int *)0x0) {
    piVar1 = local_1f4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1f4)();
    }
  }
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

