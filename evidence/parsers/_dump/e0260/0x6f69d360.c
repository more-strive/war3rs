
void FUN_6f69d360(void)

{
  int *piVar1;
  ushort uVar2;
  uint uVar3;
  int iVar4;
  uint uVar5;
  int in_ECX;
  undefined4 uVar6;
  undefined4 *puVar7;
  undefined4 *puVar8;
  undefined4 *puVar9;
  undefined4 *puVar10;
  undefined4 uVar11;
  undefined4 *local_238;
  undefined4 *local_234;
  undefined4 *local_230;
  undefined4 local_22c;
  undefined4 local_228;
  undefined4 local_224;
  uint local_220;
  undefined4 *local_21c;
  undefined4 *local_218;
  uint local_214;
  undefined4 *local_20c;
  undefined4 local_208;
  undefined4 local_204;
  undefined4 local_200;
  undefined4 *local_1fc;
  undefined4 *local_1f8;
  undefined4 *local_1f4;
  int local_1f0;
  uint local_1ec;
  undefined1 local_1e8 [4];
  undefined4 local_1e4;
  undefined4 local_1e0;
  undefined1 local_1dc [24];
  undefined4 *local_1c4;
  undefined4 *local_1c0;
  undefined4 *local_1bc;
  undefined4 local_1b8;
  undefined4 local_1b4;
  undefined4 local_1b0;
  uint local_1ac;
  undefined4 *local_1a8;
  undefined4 local_1a4;
  undefined4 local_1a0;
  uint local_19c;
  undefined4 local_180 [90];
  undefined4 local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  int local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f92d9ad;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_1f0 = in_ECX;
  FUN_6f69afe0(local_14);
  local_18 = 0;
  local_8 = 0;
  iVar4 = FUN_6f037350();
  if (iVar4 == 0) {
    if (local_1a8 == (undefined4 *)0x0) goto LAB_6f69d422;
    piVar1 = local_1a8 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1a8)();
    }
  }
  else {
    if (*(int *)(iVar4 + 0xc) == 0x2b61676c) {
      FUN_6f0380b0(*(undefined4 *)(iVar4 + 0x54));
      goto LAB_6f69d422;
    }
    if (local_1a8 == (undefined4 *)0x0) goto LAB_6f69d422;
    piVar1 = local_1a8 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1a8)();
      local_1a8 = (undefined4 *)0x0;
      goto LAB_6f69d422;
    }
  }
  local_1a8 = (undefined4 *)0x0;
LAB_6f69d422:
  iVar4 = FUN_6f1c3330(*(undefined1 *)(in_ECX + 0x15));
  local_1ec = *(undefined4 *)(iVar4 + 0x34);
  local_200 = 1;
  local_1a4 = local_1ec;
  FUN_6f272150(&LAB_6f69f580,&local_200);
  local_1e0 = *(undefined4 *)(in_ECX + 0x2c);
  local_1a0 = local_200;
  local_1e4 = *(undefined4 *)(in_ECX + 0x28);
  FUN_6f02f150();
  local_208 = *(undefined4 *)(in_ECX + 0x40);
  local_204 = *(undefined4 *)(in_ECX + 0x44);
  FUN_6f02f150();
  FUN_6f6854e0(*(undefined4 *)(in_ECX + 0x30),*(undefined4 *)(in_ECX + 0x34),
               *(undefined4 *)(in_ECX + 0x38),(int)*(char *)(in_ECX + 0x3c),&local_208,&local_204);
  puVar8 = (undefined4 *)0x0;
  local_1f8 = (undefined4 *)0x0;
  uVar2 = *(ushort *)(in_ECX + 0x18) >> 2;
  local_214 = uVar2 & 1;
  local_21c = (undefined4 *)0x0;
  puVar10 = (undefined4 *)0x0;
  local_1f4 = (undefined4 *)0x0;
  local_218 = (undefined4 *)0x0;
  puVar7 = (undefined4 *)0x0;
  local_1fc = (undefined4 *)0x0;
  local_20c = (undefined4 *)0x0;
  local_8 = CONCAT31(local_8._1_3_,6);
  if (((*(ushort *)(in_ECX + 0x18) & 8) != 0) && ((uVar2 & 1) == 0)) {
    local_1f8 = (undefined4 *)Ordinal_401(0x10,"NetUnit.cpp",0x901,0);
    if (local_1f8 == (undefined4 *)0x0) {
      local_1f8 = (undefined4 *)0x0;
    }
    else {
      local_1f8[1] = 0;
      local_1f8[2] = 0xffffffff;
      local_1f8[3] = 0xffffffff;
      *local_1f8 = CMoveReq::vftable;
      local_1f8[1] = 1;
    }
    puVar8 = local_1f8;
    local_21c = local_1f8;
    FUN_6f7732d0();
    FUN_6f773630(local_1e4,local_1e0,0);
    FUN_6f773530(*(ushort *)(local_1f0 + 0x18) >> 4 & 1);
    local_1f4 = (undefined4 *)Ordinal_401(0x10,"NetUnit.cpp",0x908,0);
    if (local_1f4 == (undefined4 *)0x0) {
      local_1f4 = (undefined4 *)0x0;
    }
    else {
      local_1f4[1] = 0;
      local_1f4[2] = 0xffffffff;
      local_1f4[3] = 0xffffffff;
      *local_1f4 = CMoveReq::vftable;
      local_1f4[1] = 1;
    }
    puVar10 = local_1f4;
    local_218 = local_1f4;
    FUN_6f7732d0();
    FUN_6f773630(local_1e4,local_1e0,0);
    FUN_6f773530(*(ushort *)(local_1f0 + 0x18) >> 4 & 1);
    if ((*(byte *)(local_1f0 + 0x18) & 0x10) != 0) {
      iVar4 = Ordinal_401(0x10,"NetUnit.cpp",0x90e,0);
      if (iVar4 == 0) {
        local_1fc = (undefined4 *)0x0;
      }
      else {
        local_1fc = (undefined4 *)FUN_6f200970();
        if (local_1fc != (undefined4 *)0x0) {
          local_1fc[1] = local_1fc[1] + 1;
        }
      }
      puVar7 = local_1fc;
      local_20c = local_1fc;
      FUN_6f7732d0();
      FUN_6f773630(local_1e4,local_1e0,0);
      FUN_6f773530(*(ushort *)(local_1f0 + 0x18) >> 4 & 1);
    }
    local_220 = *(ushort *)(local_1f0 + 0x18) >> 4 & 1;
    local_22c = 0;
    local_228 = 0;
    local_224 = 0;
    local_238 = puVar8;
    local_234 = puVar10;
    local_230 = puVar7;
    if ((*(ushort *)(local_1f0 + 0x18) & 0x40) == 0) {
      FUN_6f272150(FUN_6f69b4d0,&local_238);
    }
    else {
      FUN_6f272110(FUN_6f69b4d0,&local_238);
    }
  }
  local_1ac = *(ushort *)(local_1f0 + 0x18) >> 4 & 1;
  local_1b8 = 0;
  local_1b4 = 0;
  local_1b0 = 0;
  local_1c4 = puVar8;
  local_1c0 = puVar10;
  local_1bc = puVar7;
  if ((*(ushort *)(local_1f0 + 0x18) & 0x40) == 0) {
    FUN_6f272150(FUN_6f69deb0,local_1e8);
  }
  else {
    FUN_6f272110(FUN_6f69deb0,local_1e8);
  }
  FUN_6f78bfc0(0x20,FUN_6f69f500);
  uVar3 = local_214;
  local_1ec = 0;
  if (local_19c != 0) {
    puVar9 = local_180;
    do {
      if (uVar3 == 0) {
        uVar6 = puVar9[1];
      }
      else {
        uVar6 = 0;
      }
      uVar11 = *puVar9;
      uVar5 = (uint)*(ushort *)(local_1f0 + 0x18);
      FUN_6f67e290(local_1a8,local_1dc,local_18,&local_1e4,&local_1e0,uVar6,0);
      FUN_6f69bc60(uVar5,uVar11);
      puVar7 = local_1fc;
      puVar8 = local_1f8;
      puVar10 = local_1f4;
      if (uVar3 != 0) break;
      puVar9 = puVar9 + 8;
      local_1ec = local_1ec + 1;
    } while (local_1ec < local_19c);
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
  if (puVar10 != (undefined4 *)0x0) {
    piVar1 = puVar10 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar10)();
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
  if (local_1a8 != (undefined4 *)0x0) {
    piVar1 = local_1a8 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_1a8)();
    }
  }
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

