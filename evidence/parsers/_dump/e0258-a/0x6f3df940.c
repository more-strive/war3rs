
int FUN_6f3df940(int param_1,int param_2)

{
  int iVar1;
  int *in_ECX;
  
  if ((((param_1 != 0xd0003) && (param_1 != 0xd0002)) && (param_1 != 0xd0032)) &&
     (param_1 != 0xd0033)) {
    return 0xdd;
  }
  iVar1 = (**(code **)(*in_ECX + 800))(param_2);
  if (iVar1 == 0xdd) {
    iVar1 = FUN_6f57aa50();
    if (iVar1 != 0) {
      param_2 = iVar1;
    }
    iVar1 = FUN_6f3e1ec0(param_2,1,1);
    if (iVar1 == 0xdd) {
      iVar1 = (**(code **)(*in_ECX + 0x324))(param_1);
    }
  }
  return iVar1;
}

