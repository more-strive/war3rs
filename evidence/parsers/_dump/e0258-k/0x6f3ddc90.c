
int FUN_6f3ddc80(int *param_1,int *param_2)

{
  int iVar1;
  
  iVar1 = param_2[4] - param_1[4];
  if ((((iVar1 == 0) && (iVar1 = param_2[3] - param_1[3], iVar1 == 0)) &&
      (iVar1 = param_2[2] - param_1[2], iVar1 == 0)) &&
     (iVar1 = param_1[1] - param_2[1], iVar1 == 0)) {
    return *(int *)(*param_2 + 0xc) - *(int *)(*param_1 + 0xc);
  }
  return iVar1;
}

