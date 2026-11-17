
void FUN_6f8a8ad0(undefined4 *param_1)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int iVar4;
  float *pfVar5;
  int in_ECX;
  undefined4 *puVar6;
  undefined4 uVar7;
  undefined4 uVar8;
  undefined4 uVar9;
  undefined1 local_3c [4];
  undefined1 local_38 [4];
  undefined1 local_34 [4];
  int local_30;
  int local_2c;
  int local_28;
  float local_24;
  undefined4 *local_20;
  undefined4 *local_1c;
  undefined4 *local_18;
  undefined4 *local_14;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f942320;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar2 = FUN_6f8a9fa0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  puVar6 = param_1;
  if (iVar2 == 0) {
    ExceptionList = local_10;
    return;
  }
  if (param_1 == (undefined4 *)0x0) {
    ExceptionList = local_10;
    return;
  }
  if ((*(uint *)(in_ECX + 0x6c) & 0x800) == 0) {
    ExceptionList = local_10;
    return;
  }
  if ((*(uint *)(in_ECX + 0x6c) & 2) != 0) {
    ExceptionList = local_10;
    return;
  }
  iVar2 = FUN_6f1c5010(*(undefined4 *)(in_ECX + 0x68),param_1);
  if (iVar2 != 0) {
    ExceptionList = local_10;
    return;
  }
  iVar2 = FUN_6f1e7af0();
  if (iVar2 != 0) {
    iVar2 = FUN_6f8a51c0(puVar6);
    if (iVar2 != 0) {
      ExceptionList = local_10;
      return;
    }
    iVar2 = FUN_6f89b4c0();
    if (iVar2 != 0) {
      ExceptionList = local_10;
      return;
    }
    FUN_6f8a9510(puVar6,0,&DAT_6fbf190c);
    ExceptionList = local_10;
    return;
  }
  if ((*(byte *)(in_ECX + 0x6c) & 0x20) == 0) {
    ExceptionList = local_10;
    return;
  }
  iVar2 = FUN_6f66ea60(1);
  if (iVar2 == 0) {
    ExceptionList = local_10;
    return;
  }
  local_20 = (undefined4 *)FUN_6f89b4c0();
  local_14 = puVar6;
  if (((local_20 != (undefined4 *)0x0) && (local_14 = local_20, local_20 != puVar6)) &&
     (iVar2 = FUN_6f66ea60(1), local_14 = local_20, iVar2 != 0)) {
    ExceptionList = local_10;
    return;
  }
  local_30 = local_14[0x7a];
  local_24 = DAT_6fbb81d4;
  local_28 = 0;
  if ((*(uint *)(in_ECX + 0xb0) & *(uint *)(in_ECX + 0xac)) == 0xffffffff) {
    uVar3 = 0;
  }
  else {
    uVar3 = FUN_6f044150();
  }
  FUN_6f597800(uVar3);
  local_8 = 0;
  if ((local_18 != (undefined4 *)0x0) && (iVar2 = FUN_6f038ae0(), iVar2 != 0)) {
    do {
      iVar4 = *(int *)(iVar2 + 0x1e8);
      if ((iVar4 == 0) || ((*(uint *)(iVar4 + 0x70) & *(uint *)(iVar4 + 0x6c)) == 0xffffffff)) {
        uVar3 = 0;
      }
      else {
        uVar3 = FUN_6f044150();
      }
      FUN_6f1b9690(uVar3);
      local_8 = CONCAT31(local_8._1_3_,1);
      if (((iVar4 == 0) || (FUN_6f479450(local_14,&local_2c), local_2c == -1)) ||
         ((*(int *)(iVar4 + 0xf4 + local_2c * 4) != 3 ||
          (iVar4 = FUN_6f4791b0(local_14,0,0), puVar6 = local_14, iVar4 != 0)))) {
        iVar4 = FUN_6f1e7af0();
        if ((iVar4 == 0) && (pfVar5 = (float *)FUN_6f67c7b0(local_34), local_24 < *pfVar5)) {
          pfVar5 = (float *)FUN_6f67c7b0(local_38);
          local_24 = *pfVar5;
        }
        if ((local_30 == 0) || (iVar4 = FUN_6f4791b0(iVar2,0,0), iVar4 != 0)) {
          puVar6 = local_14;
          FUN_6f8a8500(iVar2,local_14);
          goto LAB_6f8a8cbf;
        }
        uVar7 = 1;
        iVar4 = iVar2 + 0x164;
        uVar3 = FUN_6f8ad600(local_3c,iVar2);
        iVar4 = FUN_6f03e3a0(uVar3,iVar4,uVar7);
        if ((iVar4 == 0) &&
           ((local_1c == (undefined4 *)0x0 || (iVar4 = FUN_6f66ea60(1), iVar4 != 0)))) {
          FUN_6f8ad6e0(iVar2,0xd0014,in_ECX,&DAT_6fbb81d4,&DAT_6fbb81d4);
        }
        local_8 = local_8 & 0xffffff00;
        puVar6 = local_14;
        if (local_1c != (undefined4 *)0x0) {
          piVar1 = local_1c + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*local_1c)();
            puVar6 = local_14;
          }
        }
      }
      else {
        if (local_1c != local_14) {
          FUN_6f8ad6e0(iVar2,0xd000f,local_14,&DAT_6fbb81d4,&DAT_6fbb81d4);
        }
        local_28 = 1;
LAB_6f8a8cbf:
        local_8 = local_8 & 0xffffff00;
        if (local_1c != (undefined4 *)0x0) {
          piVar1 = local_1c + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*local_1c)();
          }
        }
      }
      if ((local_18[10] & local_18[9]) == 0xffffffff) {
        uVar3 = 0;
      }
      else {
        uVar3 = FUN_6f044150();
      }
      FUN_6f5a41e0(uVar3);
    } while ((local_18 != (undefined4 *)0x0) && (iVar2 = FUN_6f038ae0(), iVar2 != 0));
    if (local_28 != 0) {
      if (local_20 != puVar6) {
        FUN_6f8abe30(puVar6);
        puVar6 = param_1;
        *(undefined4 *)(in_ECX + 300) = 0xfffffffd;
        FUN_6f8a9960(param_1,1,1,1,1);
        FUN_6f8ac510();
        FUN_6f8abbd0(puVar6);
        uVar9 = 0;
        uVar8 = 1;
        uVar7 = 1;
        *(undefined4 *)(in_ECX + 0x70) = 0xd0014;
        uVar3 = FUN_6f8a9b30(&param_1);
        FUN_6f03d3e0(puVar6 + 0x59,&DAT_6fbf1908,0xd0198,in_ECX,uVar3,uVar7,uVar8,uVar9);
      }
      goto LAB_6f8a8e63;
    }
  }
  FUN_6f8a9510(local_20,0,&DAT_6fbf190c);
LAB_6f8a8e63:
  local_8 = 0xffffffff;
  if (local_18 != (undefined4 *)0x0) {
    piVar1 = local_18 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*local_18)();
    }
  }
  ExceptionList = local_10;
  return;
}

