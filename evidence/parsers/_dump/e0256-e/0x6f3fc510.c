
undefined4 FUN_6f3fc510(undefined4 param_1,undefined4 param_2)

{
  int iVar1;
  int *in_ECX;
  
  iVar1 = (**(code **)(*in_ECX + 0x30c))(param_2);
  if (iVar1 != 0) {
    iVar1 = FUN_6f248a60(iVar1);
    if (iVar1 == 0) {
      return 0;
    }
  }
  return 1;
}

