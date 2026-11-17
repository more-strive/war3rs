
void FUN_6f3ed060(int *param_1,int param_2,undefined4 *param_3,undefined4 *param_4)

{
  int *piVar1;
  bool bVar2;
  int *piVar3;
  uint uVar4;
  int iVar5;
  undefined4 uVar6;
  int *in_ECX;
  undefined4 uVar7;
  undefined4 *puVar8;
  undefined4 *puVar9;
  undefined4 *puVar10;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e62b0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  piVar3 = (int *)in_ECX[0xc];
  if (piVar3 == (int *)0x0) {
    piVar3 = (int *)FUN_6f038ae0(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  }
  uVar4 = (**(code **)(*in_ECX + 0x34c))();
  if (((uVar4 & 0x2000000) != 0) || (bVar2 = false, (*(byte *)(piVar3 + 0x18) & 8) != 0)) {
    bVar2 = true;
  }
  iVar5 = FUN_6f5eb7c0();
  if (iVar5 != 0) {
    iVar5 = (**(code **)(*in_ECX + 0x370))(0);
    if (iVar5 == 0) {
      ExceptionList = local_10;
      return;
    }
    iVar5 = (**(code **)(*in_ECX + 0x3dc))(0,0);
    if (iVar5 != 0) {
      ExceptionList = local_10;
      return;
    }
    if ((param_2 != 0) && (iVar5 = (**(code **)(*in_ECX + 1000))(param_2), iVar5 != 0)) {
      ExceptionList = local_10;
      return;
    }
    if ((param_1 != (int *)0x0) && (iVar5 = (**(code **)(*in_ECX + 0x3ec))(param_1), iVar5 != 0)) {
      ExceptionList = local_10;
      return;
    }
  }
  if (param_2 == 0) {
    in_ECX[0x41] = 0;
    FUN_6f206680(param_1);
  }
  else {
    FUN_6f414320(param_2);
    in_ECX[0x3a] = -1;
    in_ECX[0x39] = -1;
  }
  (**(code **)in_ECX[0x3d])(param_3,1);
  (**(code **)in_ECX[0x3f])(param_4,1);
  in_ECX[8] = in_ECX[8] & 0xfffbffff;
  in_ECX[8] = in_ECX[8] | 0x8000;
  iVar5 = (**(code **)(*in_ECX + 0x314))();
  if (iVar5 == 0) {
    uVar6 = (**(code **)(*in_ECX + 0x348))();
  }
  else {
    uVar6 = (**(code **)(*in_ECX + 0x368))();
  }
  if (bVar2) {
    in_ECX[8] = in_ECX[8] | 0x100;
    FUN_6f3d81f0();
    FUN_6f3de440(0);
    ExceptionList = local_10;
    return;
  }
  FUN_6f675070(0);
  FUN_6f6747f0(0xd0148);
  FUN_6f6747f0(0xd014a);
  FUN_6f674c50(0xd0160,uVar6);
  puVar10 = param_3;
  if (param_2 == 0) {
    if (param_1 != (int *)0x0) {
      in_ECX[8] = in_ECX[8] | 0x10000;
      if (param_1 != piVar3) {
        FUN_6f1d40a0(param_1);
        local_8 = 0;
        if ((param_3 == (undefined4 *)0x0) || (iVar5 = FUN_6f66a800(param_3), iVar5 == 0)) {
          (**(code **)(*in_ECX + 0x408))(&param_2,param_1,0);
          iVar5 = FUN_6f3ffab0(&param_2,param_1);
          if (iVar5 == 0) {
            puVar10 = &param_2;
          }
          else {
            iVar5 = FUN_6f3ff960(param_1,&DAT_6fb593cc);
            if (iVar5 != 0) goto LAB_6f3ed2ea;
            puVar10 = &DAT_6fb59478;
          }
          FUN_6f674f80(0xd0174,param_1,puVar10,0);
        }
LAB_6f3ed2ea:
        local_8 = 0xffffffff;
        if (param_3 != (undefined4 *)0x0) {
          piVar1 = param_3 + 1;
          *piVar1 = *piVar1 + -1;
          if (*piVar1 == 0) {
            (**(code **)*param_3)();
          }
        }
      }
      FUN_6f1b9690(param_1);
      local_8 = 1;
      if (param_4 != (undefined4 *)0x0) {
        iVar5 = (**(code **)(*piVar3 + 0xec))();
        FUN_6f470860(in_ECX[0xd],iVar5);
        in_ECX[0x3c] = iVar5;
      }
      local_8 = 0xffffffff;
      if (param_4 != (undefined4 *)0x0) {
        piVar3 = param_4 + 1;
        *piVar3 = *piVar3 + -1;
        if (*piVar3 == 0) {
          (**(code **)*param_4)();
        }
      }
      goto LAB_6f3ed3b9;
    }
    (**(code **)(*in_ECX + 0x410))(&param_2,param_3,param_4,0);
    iVar5 = FUN_6f03e260(&param_2,puVar10,param_4,1);
    if (iVar5 == 0) {
      puVar9 = &param_2;
      uVar7 = 0xd016b;
      puVar8 = param_4;
    }
    else {
      iVar5 = FUN_6f3ff930(puVar10,param_4,&DAT_6fb593cc);
      if (iVar5 != 0) goto LAB_6f3ed3b9;
      puVar9 = &DAT_6fb59478;
      uVar7 = 0xd016b;
      puVar8 = param_4;
    }
  }
  else {
    in_ECX[8] = in_ECX[8] | 0x10000;
    FUN_6f674c50(0xd0161,uVar6);
    param_4 = (undefined4 *)in_ECX[0x48];
    param_3 = (undefined4 *)in_ECX[0x46];
    puVar9 = &DAT_6fbb81d4;
    puVar10 = &param_3;
    uVar7 = 0xd016e;
    puVar8 = &param_4;
  }
  FUN_6f6749f0(uVar7,puVar10,puVar8,puVar9,0);
LAB_6f3ed3b9:
  FUN_6f674c50(0xd015f,uVar6);
  if ((in_ECX[8] & 0x20000U) == 0) {
    FUN_6f6747f0(0xd0178);
  }
  FUN_6f6747f0(0xd014c);
  FUN_6f6747f0(0xd014e);
  FUN_6f674c50(0xd0144,uVar6);
  FUN_6f675070(3);
  ExceptionList = local_10;
  return;
}

