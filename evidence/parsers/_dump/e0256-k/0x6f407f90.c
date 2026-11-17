
undefined4 FUN_6f407f90(int param_1)

{
  uint uVar1;
  int iVar2;
  uint uVar3;
  undefined4 uVar4;
  int iVar5;
  int *piVar6;
  int *in_ECX;
  uint *puVar7;
  undefined4 *puVar8;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  int local_20;
  int local_1c;
  uint local_18;
  int *local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e8c78;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  uVar1 = *(uint *)(param_1 + 8);
  if (((uVar1 < 0xc) || (uVar1 == 0xd01c1)) ||
     (iVar2 = FUN_6f66ec30(DAT_6fb6a774 ^ (uint)&stack0xfffffffc), iVar2 == 0)) {
    uVar4 = FUN_6f406410(param_1);
    ExceptionList = local_10;
    return uVar4;
  }
  uVar3 = 0;
  puVar7 = (uint *)(in_ECX + 0x33);
  while ((*puVar7 == 0 || (uVar1 != *puVar7))) {
    if ((puVar7[1] != 0) && (uVar1 == puVar7[1])) {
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
    puVar7 = puVar7 + 6;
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
    iVar2 = (**(code **)(*in_ECX + 0x300))(uVar4,uVar1);
    if (iVar2 == 0) {
      iVar2 = FUN_6f1c3330(uVar4);
      iVar5 = (**(code **)(*in_ECX + 0x310))(iVar2,uVar1);
      if (iVar5 != 0) {
        piVar6 = (int *)in_ECX[0xc];
        if (piVar6 == (int *)0x0) {
          piVar6 = (int *)FUN_6f038ae0();
        }
        puVar8 = &local_38;
        (**(code **)(*piVar6 + 0xb8))(puVar8);
        FUN_6f03b720(puVar8);
        local_2c = local_38;
        local_28 = local_34;
        local_24 = local_30;
        iVar5 = FUN_6f65b3c0();
        local_18 = (uint)(iVar5 == 0x10);
        if (in_ECX[0xc] == 0) {
          FUN_6f038ae0();
        }
        iVar5 = FUN_6f650cb0(&local_2c,0,local_18);
        if (iVar5 == 0) {
          FUN_6f3589e0(0);
          uVar4 = 1;
        }
        else {
          FUN_6f3e54f0(uVar1,uVar4,&local_18,&local_1c,&local_20);
          FUN_6f23db10(-local_18,0,0,0);
          FUN_6f23db50(-local_1c,0,0,0);
          FUN_6f3d8580(-local_20);
          local_18 = FUN_6f65a140(&local_2c,&local_28,&DAT_6fbb81d4,0x502,0,0xffffffff);
          if (in_ECX[0xc] == 0) {
            FUN_6f038ae0();
          }
          FUN_6f5e35e0(local_18,uVar4);
          if (local_18 != 0) {
            FUN_6f673710();
            *(int *)(iVar2 + 600) = *(int *)(iVar2 + 600) + 1;
            FUN_6f3e80e0(uVar1);
            if (in_ECX[0xc] == 0) {
              FUN_6f038ae0();
            }
            iVar2 = FUN_6f46f440(0x416e6575,0,0,1,1);
            if (iVar2 == 0) {
              uVar4 = 0;
            }
            else {
              uVar4 = FUN_6f3f9370(uVar4,0,0,0);
            }
            FUN_6f65f1a0(local_18,uVar4);
          }
          uVar4 = 1;
        }
        goto LAB_6f40825a;
      }
    }
  }
  uVar4 = 0;
LAB_6f40825a:
  local_8 = 0xffffffff;
  if (local_14 != (int *)0x0) {
    piVar6 = local_14 + 1;
    *piVar6 = *piVar6 + -1;
    if (*piVar6 == 0) {
      (**(code **)*local_14)();
    }
  }
  ExceptionList = local_10;
  return uVar4;
}

