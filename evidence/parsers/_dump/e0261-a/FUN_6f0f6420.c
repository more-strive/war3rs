
undefined4 FUN_6f0f6420(int *param_1,undefined4 param_2)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  
  switch(param_2) {
  case 1:
    uVar3 = FUN_6f0f5540(*param_1 + -2,param_1[1] + -2,4);
    return uVar3;
  case 2:
    uVar3 = FUN_6f0f53d0(*param_1 + 1,param_1[1] + -2,4);
    return uVar3;
  case 3:
    iVar2 = FUN_6f0f5540(*param_1 + -3,param_1[1] + -2,5);
    if (iVar2 == 0) {
      return 0;
    }
    iVar2 = param_1[1] + -1;
    iVar1 = *param_1 + 1;
    goto LAB_6f0f64da;
  case 4:
    uVar3 = FUN_6f0f5540(*param_1 + -2,param_1[1] + 1,4);
    return uVar3;
  default:
    uVar3 = FUN_6f0f5340(*param_1 + -2,param_1[1] + -2,4,4);
    return uVar3;
  case 6:
    iVar2 = FUN_6f0f5540(*param_1 + -3,param_1[1] + 1,5);
    if (iVar2 == 0) {
      return 0;
    }
    iVar2 = param_1[1] + -3;
    iVar1 = *param_1 + 1;
    goto LAB_6f0f64da;
  case 8:
    uVar3 = FUN_6f0f53d0(*param_1 + -2,param_1[1] + -2,4);
    return uVar3;
  case 9:
    iVar2 = FUN_6f0f5540(*param_1 + -2,param_1[1] + -2,5);
    if (iVar2 == 0) {
      return 0;
    }
    iVar2 = param_1[1] + -1;
    break;
  case 0xc:
    iVar2 = FUN_6f0f5540(*param_1 + -2,param_1[1] + 1,5);
    if (iVar2 == 0) {
      return 0;
    }
    iVar2 = param_1[1] + -3;
  }
  iVar1 = *param_1 + -2;
LAB_6f0f64da:
  iVar2 = FUN_6f0f53d0(iVar1,iVar2,4);
  if (iVar2 == 0) {
    return 0;
  }
  return 1;
}

