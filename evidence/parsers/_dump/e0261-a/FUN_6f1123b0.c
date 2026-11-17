
undefined4 FUN_6f1123b0(undefined4 param_1,undefined4 *param_2)

{
  undefined4 uVar1;
  int iVar2;
  undefined4 uVar3;
  int in_ECX;
  
  uVar3 = *param_2;
  uVar1 = param_2[1];
  iVar2 = FUN_6f114430(param_1,param_2);
  if (iVar2 == 0) {
    return 2;
  }
  iVar2 = FUN_6f1137c0(param_1,param_2);
  if (iVar2 == 0) {
    iVar2 = FUN_6f112890(param_1,param_2);
    if (iVar2 != 0) {
      return 0;
    }
    iVar2 = FUN_6f037350();
    if ((iVar2 != 0) || (*(int *)(in_ECX + 0x94) != 0)) {
      return 1;
    }
  }
  else if (iVar2 == 2) {
    return 2;
  }
  *param_2 = uVar3;
  param_2[1] = uVar1;
  uVar3 = FUN_6f1139e0(param_1);
  return uVar3;
}

