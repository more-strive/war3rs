
uint FUN_6f0f5460(int param_1,int param_2,int param_3,int param_4)

{
  int iVar1;
  int iVar2;
  int iVar3;
  uint uVar4;
  int iVar5;
  uint local_8;
  
  param_2 = param_2 - param_3;
  local_8 = 0;
  param_1 = param_1 - param_3;
  uVar4 = 1;
  for (iVar5 = param_1; iVar5 < param_4 + param_1; iVar5 = iVar5 + 1) {
    iVar1 = FUN_6f0f5100(iVar5,param_2);
    if (iVar1 == 0) {
      local_8 = local_8 | uVar4;
    }
    uVar4 = uVar4 * 2;
  }
  iVar3 = param_2 + 1;
  for (iVar1 = iVar3; iVar1 < param_4 + param_2; iVar1 = iVar1 + 1) {
    iVar2 = FUN_6f0f5100(iVar5 + -1,iVar1);
    if (iVar2 == 0) {
      local_8 = local_8 | uVar4;
    }
    uVar4 = uVar4 * 2;
  }
  for (iVar5 = iVar5 + -2; param_1 <= iVar5; iVar5 = iVar5 + -1) {
    iVar2 = FUN_6f0f5100(iVar5,iVar1 + -1);
    if (iVar2 == 0) {
      local_8 = local_8 | uVar4;
    }
    uVar4 = uVar4 * 2;
  }
  iVar1 = iVar1 + -2;
  if (iVar1 < iVar3) {
    return local_8;
  }
  do {
    iVar2 = FUN_6f0f5100(iVar5 + 1,iVar1);
    if (iVar2 == 0) {
      local_8 = local_8 | uVar4;
    }
    iVar1 = iVar1 + -1;
    uVar4 = uVar4 * 2;
  } while (iVar3 <= iVar1);
  return local_8;
}

