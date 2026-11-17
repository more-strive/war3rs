
undefined4 FUN_6f0f5540(int param_1,undefined4 param_2,int param_3)

{
  int iVar1;
  
  param_3 = param_3 + param_1;
  while( true ) {
    if (param_3 <= param_1) {
      return 1;
    }
    iVar1 = FUN_6f0f5100(param_1,param_2);
    if (iVar1 == 0) break;
    param_1 = param_1 + 1;
  }
  return 0;
}

