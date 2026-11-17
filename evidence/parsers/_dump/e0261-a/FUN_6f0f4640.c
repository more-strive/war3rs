
undefined4 FUN_6f0f4640(undefined4 param_1,undefined4 param_2,undefined4 param_3,code *param_4)

{
  int iVar1;
  
  iVar1 = FUN_6f0f5a10(param_1,param_2,param_3);
  if (iVar1 == 0) {
    return 0;
  }
  if (param_4 != (code *)0x0) {
    FUN_6f053b90();
    FUN_6f053b90();
    iVar1 = (*param_4)();
    if (iVar1 == 0) {
      return 0;
    }
  }
  return 1;
}

