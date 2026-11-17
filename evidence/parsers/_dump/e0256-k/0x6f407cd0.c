
undefined4 FUN_6f407cd0(int param_1)

{
  uint uVar1;
  int iVar2;
  uint uVar3;
  undefined4 uVar4;
  int *piVar5;
  int *piVar6;
  int iVar7;
  int *in_ECX;
  uint *puVar8;
  undefined4 *puVar9;
  undefined4 uVar10;
  undefined4 uVar11;
  undefined4 local_40;
  undefined4 local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  int local_1c;
  undefined4 local_18;
  int *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e8c48;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  uVar1 = *(uint *)(param_1 + 8);
  if (((uVar1 < 0xc) || (uVar1 == 0xd01c1)) ||
     (iVar2 = FUN_6f63bb40(DAT_6fb6a774 ^ (uint)&stack0xfffffffc), iVar2 == 0)) {
    uVar4 = FUN_6f406410(param_1);
    ExceptionList = local_10;
    return uVar4;
  }
  uVar3 = 0;
  puVar8 = (uint *)(in_ECX + 0x33);
  while ((*puVar8 == 0 || (uVar1 != *puVar8))) {
    if ((puVar8[1] != 0) && (uVar1 == puVar8[1])) {
      uVar3 = uVar3 + 1;
      break;
    }
    if ((in_ECX[uVar3 + 0x35] != 0) && (uVar1 == in_ECX[uVar3 + 0x35])) {
      uVar3 = uVar3 + 2;
      break;
    }
    if ((in_ECX[uVar3 + 0x36] != 0) && (uVar1 == in_ECX[uVar3 + 0x36])) {
      uVar3 = uVar3 + 3;
      break;
    }
    if ((in_ECX[uVar3 + 0x37] != 0) && (uVar1 == in_ECX[uVar3 + 0x37])) {
      uVar3 = uVar3 + 4;
      break;
    }
    if ((in_ECX[uVar3 + 0x38] != 0) && (uVar1 == in_ECX[uVar3 + 0x38])) {
      uVar3 = uVar3 + 5;
      break;
    }
    uVar3 = uVar3 + 6;
    puVar8 = puVar8 + 6;
    if (0xb < uVar3) {
      ExceptionList = local_10;
      return 0;
    }
  }
  if (0xb < uVar3) {
    ExceptionList = local_10;
    return 0;
  }
  FUN_6f35e390(*(undefined4 *)(param_1 + 0xc));
  local_8 = 0;
  if (local_14 != (int *)0x0) {
    uVar4 = (**(code **)(*local_14 + 100))();
    local_18 = uVar4;
    iVar2 = (**(code **)(*in_ECX + 0x300))(uVar4,uVar1);
    if (iVar2 == 0) {
      FUN_6f1c3330(uVar4);
      uVar11 = 0;
      uVar10 = 0;
      uVar4 = 0;
      iVar2 = FUN_6f63ae00(0,0,0);
      FUN_6f23db10(-iVar2,uVar4,uVar10,uVar11);
      uVar11 = 0;
      uVar10 = 0;
      uVar4 = 0;
      iVar2 = FUN_6f63c430(0,0,0);
      FUN_6f23db50(-iVar2,uVar4,uVar10,uVar11);
      uVar4 = local_18;
      piVar5 = (int *)(**(code **)(*in_ECX + 0x340))(local_18);
      if (piVar5 == (int *)0x0) {
        piVar6 = (int *)in_ECX[0xc];
        if (piVar6 == (int *)0x0) {
          piVar6 = (int *)FUN_6f038ae0();
        }
        (**(code **)(*piVar6 + 0xb8))(&local_40);
        FUN_6f03b720(uVar4);
        puVar9 = &local_34;
        local_34 = local_40;
        local_30 = local_3c;
        local_2c = local_38;
      }
      else {
        (**(code **)(*piVar5 + 0xb8))(&local_34);
        FUN_6f03b720(uVar4);
        puVar9 = &local_40;
        local_40 = local_34;
        local_3c = local_30;
        local_38 = local_2c;
      }
      local_28 = *puVar9;
      local_24 = puVar9[1];
      local_20 = puVar9[2];
      local_40 = local_34;
      local_3c = local_30;
      local_38 = local_2c;
      iVar2 = FUN_6f63a040(&local_24);
      local_1c = in_ECX[0xc];
      if (local_1c == 0) {
        local_1c = FUN_6f038ae0();
      }
      FUN_6f5e35e0(piVar5,local_18);
      if ((piVar5 != (int *)0x0) &&
         (iVar7 = FUN_6f651470(0,*(uint *)(iVar2 + 0x20) >> 0xb & 1,1), iVar7 == 0)) {
        FUN_6f65f2d0(piVar5,iVar2);
        FUN_6f64be90(iVar2,0);
      }
      FUN_6f3e80e0(uVar1);
      uVar4 = 1;
      goto LAB_6f407f3c;
    }
  }
  uVar4 = 0;
LAB_6f407f3c:
  local_8 = 0xffffffff;
  if (local_14 != (int *)0x0) {
    piVar5 = local_14 + 1;
    *piVar5 = *piVar5 + -1;
    if (*piVar5 == 0) {
      (**(code **)*local_14)();
    }
  }
  ExceptionList = local_10;
  return uVar4;
}

