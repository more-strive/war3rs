
int FUN_6f41dd20(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  int iVar1;
  int *in_ECX;
  int iVar2;
  
  iVar1 = (**(code **)(*in_ECX + 800))(param_1,param_2,param_3);
  iVar2 = 0xdd;
  if (iVar1 != 2) {
    iVar2 = iVar1;
  }
  return iVar2;
}

