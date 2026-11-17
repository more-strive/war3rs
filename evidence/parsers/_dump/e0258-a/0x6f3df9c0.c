
int FUN_6f3df9c0(int param_1,undefined4 param_2)

{
  int iVar1;
  int *in_ECX;
  
  if ((((param_1 != 0xd0003) && (param_1 != 0xd0002)) && (param_1 != 0xd0032)) &&
     (param_1 != 0xd0033)) {
    return 0xdd;
  }
  iVar1 = (**(code **)(*in_ECX + 0x31c))(param_2);
  if (iVar1 == 0xdd) {
    iVar1 = FUN_6f3e1fc0(param_2);
    if (iVar1 == 0xdd) {
      iVar1 = (**(code **)(*in_ECX + 0x324))(param_1);
    }
  }
  return iVar1;
}

