
int FUN_6f0f5ba0(int *param_1,undefined4 param_2)

{
  int iVar1;
  
  iVar1 = FUN_6f0f5100(*param_1,param_1[1]);
  switch(param_2) {
  case 3:
    if (((iVar1 != 0) && (iVar1 = FUN_6f0f5100(*param_1 + -1,param_1[1]), iVar1 != 0)) &&
       (iVar1 = FUN_6f0f5100(*param_1,param_1[1] + 1), iVar1 != 0)) {
      return 1;
    }
    break;
  default:
    goto switchD_6f0f5bca_caseD_4;
  case 6:
    if ((iVar1 != 0) && (iVar1 = FUN_6f0f5100(*param_1 + -1,param_1[1]), iVar1 != 0)) {
      iVar1 = param_1[1] + -1;
LAB_6f0f5bf3:
      iVar1 = FUN_6f0f5100(*param_1,iVar1);
joined_r0x6f0f5c85:
      if (iVar1 != 0) {
        return 1;
      }
    }
    break;
  case 9:
    if ((iVar1 != 0) && (iVar1 = FUN_6f0f5100(*param_1 + 1,param_1[1]), iVar1 != 0)) {
      iVar1 = param_1[1] + 1;
      goto LAB_6f0f5bf3;
    }
    break;
  case 0xc:
    if ((iVar1 != 0) && (iVar1 = FUN_6f0f5100(*param_1 + 1,param_1[1]), iVar1 != 0)) {
      iVar1 = FUN_6f0f5100(*param_1,param_1[1] + -1);
      goto joined_r0x6f0f5c85;
    }
  }
  iVar1 = 0;
switchD_6f0f5bca_caseD_4:
  return iVar1;
}

