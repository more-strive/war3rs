
void FUN_6f379120(undefined4 *param_1,uint param_2,undefined4 param_3,uint param_4,
                 undefined4 *param_5,uint param_6)

{
  undefined2 uVar1;
  undefined4 uVar2;
  bool bVar3;
  bool bVar4;
  undefined4 *puVar5;
  undefined4 *puVar6;
  int iVar7;
  int iVar8;
  int *piVar9;
  undefined4 *puVar10;
  uint uVar11;
  uint uVar12;
  int local_18;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8dc651;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  iVar7 = FUN_6f34f3a0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  if (*(int *)(iVar7 + 0x2a0) == 0) {
    ExceptionList = local_10;
    return;
  }
  uVar1 = *(undefined2 *)(DAT_6fbe4238 + 0x28);
  FUN_6f1c3330(uVar1);
  local_18 = FUN_6f272610();
  local_18 = 0xc - local_18;
  if (param_4 == 0) {
    iVar7 = FUN_6f0576f0();
    param_4 = 1;
    if (iVar7 == 0) goto LAB_6f3791a8;
  }
  else {
LAB_6f3791a8:
    param_4 = 0;
  }
  puVar5 = param_1;
  uVar12 = 0;
  if (param_1[1] != 0) {
    do {
      iVar7 = FUN_6f272c50(*(undefined4 *)(puVar5[2] + uVar12 * 4));
      if (iVar7 != 0) {
        local_18 = local_18 + 1;
      }
      uVar12 = uVar12 + 1;
    } while (uVar12 < (uint)puVar5[1]);
  }
  iVar7 = FUN_6f272380();
  FUN_6f373c00(uVar1,puVar5,(int)&param_4 + 3,param_4,local_18,1,param_5,0,param_6);
  uVar12 = puVar5[1];
  param_6 = uVar12;
  if ((1 < uVar12) && (param_2 == 0)) {
    FUN_6f677e90();
  }
  if (uVar12 == 0) {
    puVar10 = (undefined4 *)0x0;
    param_1 = (undefined4 *)0x0;
    piVar9 = (int *)&param_1;
    bVar4 = true;
    bVar3 = false;
  }
  else {
    param_5 = *(undefined4 **)puVar5[2];
    if (param_5 != (undefined4 *)0x0) {
      param_5[1] = param_5[1] + 1;
    }
    piVar9 = (int *)&param_5;
    bVar4 = false;
    bVar3 = true;
    puVar10 = param_1;
  }
  puVar6 = param_5;
  param_1 = (undefined4 *)*piVar9;
  local_8 = 0;
  if ((bVar4) && (puVar10 != (undefined4 *)0x0)) {
    piVar9 = puVar10 + 1;
    *piVar9 = *piVar9 + -1;
    if (*piVar9 == 0) {
      (**(code **)*puVar10)();
    }
  }
  local_8 = 0xffffffff;
  if ((bVar3) && (puVar6 != (undefined4 *)0x0)) {
    piVar9 = puVar6 + 1;
    *piVar9 = *piVar9 + -1;
    if (*piVar9 == 0) {
      (**(code **)*puVar6)();
    }
  }
  iVar8 = FUN_6f30e9a0();
  if (iVar8 != 0) {
    iVar7 = (int)param_1;
    FUN_6f34f3a0(param_1);
    FUN_6f356ec0(iVar7);
    ExceptionList = local_10;
    return;
  }
  do {
    FUN_6f34f3a0();
    iVar8 = FUN_6f3a7730();
  } while (iVar8 != 0);
  if (param_4._3_1_ == '\x03') {
    if ((param_2 == 0) && ((param_6 != 1 || ((undefined4 *)iVar7 != param_1)))) {
      bVar3 = false;
    }
    else {
      bVar3 = true;
    }
    iVar7 = 0;
    if (bVar3) {
      iVar7 = (int)param_1;
    }
    FUN_6f271ab0(uVar1,iVar7);
  }
  FUN_6f78bfc0(4,FUN_6f37a7d0);
  uVar12 = 0;
  if (param_6 != 0) {
    uVar11 = param_4 >> 0x18;
    param_2 = uVar11;
    do {
      uVar2 = *(undefined4 *)(puVar5[2] + uVar12 * 4);
      if (uVar11 == 1) {
LAB_6f379341:
        FUN_6f26ff80(uVar2,uVar1,0,1,1);
        uVar11 = param_2;
      }
      else if (uVar11 == 2) {
        param_3 = 0;
        FUN_6f274c60(uVar2,uVar1,1,1);
        uVar11 = param_2;
      }
      else if (uVar11 == 3) goto LAB_6f379341;
      uVar12 = uVar12 + 1;
    } while (uVar12 < param_6);
  }
  piVar9 = (int *)FUN_6f272380();
  if (piVar9 != (int *)0x0) {
    uVar12 = piVar9[3];
    if ((int)uVar12 < 0) {
      param_2 = uVar12 & 0x7fffffff;
      if (*(uint *)(DAT_6fbe40a8 + 0x3c) <= param_2) goto LAB_6f37941e;
      iVar7 = *(int *)(*(int *)(DAT_6fbe40a8 + 0x2c) + uVar12 * 8);
    }
    else {
      if (*(uint *)(DAT_6fbe40a8 + 0x1c) <= uVar12) goto LAB_6f37941e;
      iVar7 = *(int *)(*(int *)(DAT_6fbe40a8 + 0xc) + uVar12 * 8);
    }
    if (iVar7 == -2) {
      if ((int)uVar12 < 0) {
        iVar7 = *(int *)(DAT_6fbe40a8 + 0x2c);
        uVar12 = uVar12 & 0x7fffffff;
      }
      else {
        iVar7 = *(int *)(DAT_6fbe40a8 + 0xc);
      }
      iVar7 = *(int *)(iVar7 + 4 + uVar12 * 8);
      iVar8 = 0;
      if (*(int *)(iVar7 + 0x18) == piVar9[4]) {
        iVar8 = iVar7;
      }
      if (iVar8 != 0) {
        iVar7 = 0;
        if (*(int *)(iVar8 + 0xc) == 0x2b61676c) {
          iVar7 = iVar8;
        }
        if ((iVar7 != 0) && (*(int *)(iVar7 + 0x20) == 0)) {
          (**(code **)(*piVar9 + 0x194))(1,param_3,0,0,0xffffffff);
        }
      }
    }
  }
LAB_6f37941e:
  FUN_6f2758f0();
  FUN_6f2735e0(0);
  FUN_6f3599f0();
  ExceptionList = local_10;
  return;
}

