
undefined4 FUN_6f0f5340(undefined4 param_1,int param_2,undefined4 param_3,int param_4)

{
  int iVar1;
  
  param_4 = param_4 + param_2;
  while( true ) {
    if (param_4 <= param_2) {
      return 1;
    }
    iVar1 = FUN_6f0f5540(param_1,param_2,param_3);
    if (iVar1 == 0) break;
    param_2 = param_2 + 1;
  }
  return 0;
}

