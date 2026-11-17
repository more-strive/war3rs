
undefined4 FUN_6f0f5d90(int *param_1,undefined4 param_2)

{
  int iVar1;
  undefined4 uVar2;
  
  switch(param_2) {
  case 1:
    uVar2 = FUN_6f0f5540(*param_1 + -1,param_1[1] + -1,2);
    return uVar2;
  case 2:
    uVar2 = FUN_6f0f53d0(*param_1,param_1[1] + -1,2);
    return uVar2;
  case 3:
    iVar1 = FUN_6f0f5540(*param_1 + -2,param_1[1] + -1,3);
    if (iVar1 == 0) {
      return 0;
    }
    iVar1 = param_1[1];
    break;
  case 4:
    uVar2 = FUN_6f0f5540(*param_1 + -1,param_1[1],2);
    return uVar2;
  default:
    uVar2 = FUN_6f0f5340(*param_1 + -1,param_1[1] + -1,2,2);
    return uVar2;
  case 6:
    iVar1 = FUN_6f0f5540(*param_1 + -2,param_1[1],3);
    if (iVar1 == 0) {
      return 0;
    }
    iVar1 = param_1[1] + -2;
    break;
  case 8:
    uVar2 = FUN_6f0f53d0(*param_1 + -1,param_1[1] + -1,2);
    return uVar2;
  case 9:
    iVar1 = FUN_6f0f5540(*param_1 + -1,param_1[1] + -1,3);
    if (iVar1 == 0) {
      return 0;
    }
    iVar1 = param_1[1];
    goto LAB_6f0f5e2d;
  case 0xc:
    iVar1 = FUN_6f0f5540(*param_1 + -1,param_1[1],3);
    if (iVar1 == 0) {
      return 0;
    }
    iVar1 = param_1[1] + -2;
LAB_6f0f5e2d:
    iVar1 = FUN_6f0f53d0(*param_1 + -1,iVar1,2);
    if (iVar1 == 0) {
      return 0;
    }
    return 1;
  }
  iVar1 = FUN_6f0f53d0(*param_1,iVar1,2);
  if (iVar1 == 0) {
    return 0;
  }
  return 1;
}

