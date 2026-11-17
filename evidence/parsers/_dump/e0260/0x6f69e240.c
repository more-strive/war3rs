
void FUN_6f69e240(void)

{
  int *piVar1;
  ushort uVar2;
  undefined4 *puVar3;
  int iVar4;
  uint uVar5;
  int in_ECX;
  undefined4 uVar6;
  undefined4 *puVar7;
  undefined4 *puVar8;
  undefined4 *puVar9;
  undefined4 *puVar10;
  undefined4 uVar11;
  undefined4 *local_208;
  undefined4 *local_204;
  undefined4 *local_200;
  undefined4 local_1fc;
  undefined4 local_1f8;
  undefined4 local_1f4;
  uint local_1f0;
  undefined4 *local_1ec;
  undefined4 *local_1e8;
  undefined4 *local_1e4;
  undefined4 local_1e0;
  uint local_1dc;
  undefined4 *local_1d8;
  undefined4 *local_1d4;
  undefined4 *local_1d0;
  undefined4 *local_1cc;
  int local_1c8;
  uint local_1c4;
  undefined1 local_1c0 [4];
  undefined4 local_1bc;
  undefined4 local_1b8;
  undefined4 *local_1b4;
  undefined4 *local_1b0;
  undefined4 *local_1ac;
  uint local_1a8;
  undefined4 *local_1a4;
  undefined4 local_1a0;
  undefined4 local_19c;
  uint local_198;
  undefined4 local_17c [90];
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f92da97;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_1c8 = in_ECX;
  FUN_6f69b220(local_14);
  local_8 = 0;
  iVar4 = FUN_6f037350();
  if (iVar4 == 0) {
    if (local_1a4 == (undefined4 *)0x0) goto LAB_6f69e2fb;
    piVar1 = local_1a4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1a4)();
    }
  }
  else {
    if (*(int *)(iVar4 + 0xc) == 0x2b61676c) {
      FUN_6f0380b0(*(undefined4 *)(iVar4 + 0x54));
      goto LAB_6f69e2fb;
    }
    if (local_1a4 == (undefined4 *)0x0) goto LAB_6f69e2fb;
    piVar1 = local_1a4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1a4)();
      local_1a4 = (undefined4 *)0x0;
      goto LAB_6f69e2fb;
    }
  }
  local_1a4 = (undefined4 *)0x0;
LAB_6f69e2fb:
  iVar4 = FUN_6f1c3330(*(undefined1 *)(in_ECX + 0x15));
  local_1c4 = *(undefined4 *)(iVar4 + 0x34);
  local_1e0 = 1;
  local_1a0 = local_1c4;
  FUN_6f272150(&LAB_6f69f580,&local_1e0);
  local_1b8 = *(undefined4 *)(in_ECX + 0x2c);
  local_19c = local_1e0;
  local_1bc = *(undefined4 *)(in_ECX + 0x28);
  FUN_6f02f150();
  puVar8 = (undefined4 *)0x0;
  uVar2 = *(ushort *)(in_ECX + 0x18) >> 2;
  local_1dc = uVar2 & 1;
  local_1d0 = (undefined4 *)0x0;
  local_1e8 = (undefined4 *)0x0;
  puVar9 = (undefined4 *)0x0;
  local_1cc = (undefined4 *)0x0;
  local_1e4 = (undefined4 *)0x0;
  puVar7 = (undefined4 *)0x0;
  local_1d4 = (undefined4 *)0x0;
  local_1ec = (undefined4 *)0x0;
  local_1d8 = local_1a4;
  if (local_1a4 != (undefined4 *)0x0) {
    local_1a4[1] = local_1a4[1] + 1;
  }
  local_8 = CONCAT31(local_8._1_3_,4);
  if (((*(byte *)(local_1c8 + 0x18) & 8) != 0) && ((uVar2 & 1) == 0)) {
    local_1d0 = (undefined4 *)Ordinal_401(0x10,"NetUnit.cpp",0x485,local_1dc);
    if (local_1d0 == (undefined4 *)0x0) {
      local_1d0 = (undefined4 *)0x0;
    }
    else {
      local_1d0[1] = 0;
      local_1d0[2] = 0xffffffff;
      local_1d0[3] = 0xffffffff;
      *local_1d0 = CMoveReq::vftable;
      local_1d0[1] = 1;
    }
    puVar8 = local_1d0;
    local_1e8 = local_1d0;
    FUN_6f7732d0();
    FUN_6f773630(local_1bc,local_1b8,0);
    iVar4 = local_1c8;
    FUN_6f773530(*(ushort *)(local_1c8 + 0x18) >> 4 & 1);
    if ((*(byte *)(iVar4 + 0x18) & 0x10) != 0) {
      iVar4 = Ordinal_401(0x10,"NetUnit.cpp",0x48d,0);
      if (iVar4 == 0) {
        local_1d4 = (undefined4 *)0x0;
      }
      else {
        local_1d4 = (undefined4 *)FUN_6f200970();
        if (local_1d4 != (undefined4 *)0x0) {
          local_1d4[1] = local_1d4[1] + 1;
        }
      }
      puVar7 = local_1d4;
      local_1ec = local_1d4;
      FUN_6f7732d0();
      FUN_6f773630(local_1bc,local_1b8,0);
      FUN_6f773530(1);
    }
    local_1cc = (undefined4 *)Ordinal_401(0x10,"NetUnit.cpp",0x493,0);
    if (local_1cc == (undefined4 *)0x0) {
      local_1cc = (undefined4 *)0x0;
    }
    else {
      local_1cc[1] = 0;
      local_1cc[2] = 0xffffffff;
      local_1cc[3] = 0xffffffff;
      *local_1cc = CMoveReq::vftable;
      local_1cc[1] = 1;
    }
    puVar9 = local_1cc;
    local_1e4 = local_1cc;
    FUN_6f7732d0();
    FUN_6f773630(local_1bc,local_1b8,0);
    FUN_6f773530(*(ushort *)(local_1c8 + 0x18) >> 4 & 1);
    local_1fc = 0;
    local_1f0 = *(ushort *)(local_1c8 + 0x18) >> 4 & 1;
    local_1f8 = 0;
    local_1f4 = 0;
    local_208 = puVar8;
    local_204 = puVar9;
    local_200 = puVar7;
    if ((*(ushort *)(local_1c8 + 0x18) & 0x40) == 0) {
      FUN_6f272150(FUN_6f69b4d0,&local_208);
    }
    else {
      FUN_6f272110(FUN_6f69b4d0,&local_208);
    }
  }
  local_1a8 = *(ushort *)(local_1c8 + 0x18) >> 4 & 1;
  local_1b4 = puVar8;
  local_1b0 = puVar9;
  local_1ac = puVar7;
  if ((*(ushort *)(local_1c8 + 0x18) & 0x40) == 0) {
    FUN_6f272150(FUN_6f69e770,local_1c0);
  }
  else {
    FUN_6f272110(FUN_6f69e770,local_1c0);
  }
  FUN_6f78bfc0(0x20,FUN_6f69f500);
  puVar3 = local_1d8;
  local_1c4 = 0;
  if (local_198 != 0) {
    puVar10 = local_17c;
    do {
      if (local_1dc == 0) {
        uVar6 = puVar10[1];
      }
      else {
        uVar6 = 0;
      }
      uVar11 = *puVar10;
      uVar5 = (uint)*(ushort *)(local_1c8 + 0x18);
      FUN_6f673990(puVar3,&local_1bc,&local_1b8,uVar6);
      FUN_6f69bc60(uVar5,uVar11);
      puVar7 = local_1d4;
      puVar8 = local_1d0;
      puVar9 = local_1cc;
      if (local_1dc != 0) break;
      puVar10 = puVar10 + 8;
      local_1c4 = local_1c4 + 1;
    } while (local_1c4 < local_198);
  }
  local_8._0_1_ = 3;
  if (local_1d8 != (undefined4 *)0x0) {
    piVar1 = local_1d8 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1d8)();
    }
  }
  local_8._0_1_ = 2;
  if (puVar7 != (undefined4 *)0x0) {
    piVar1 = puVar7 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar7)();
    }
  }
  local_8._0_1_ = 1;
  if (puVar9 != (undefined4 *)0x0) {
    piVar1 = puVar9 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar9)();
    }
  }
  local_8 = (uint)local_8._1_3_ << 8;
  if (puVar8 != (undefined4 *)0x0) {
    piVar1 = puVar8 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar8)();
    }
  }
  local_8 = 0xffffffff;
  if (local_1a4 != (undefined4 *)0x0) {
    piVar1 = local_1a4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1a4)();
    }
  }
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

