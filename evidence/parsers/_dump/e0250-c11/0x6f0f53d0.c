
undefined4 FUN_6f0f53d0(undefined4 param_1,int param_2,int param_3)

{
  int iVar1;
  
  param_3 = param_3 + param_2;
  while( true ) {
    if (param_3 <= param_2) {
      return 1;
    }
    iVar1 = FUN_6f0f5100(param_1,param_2);
    if (iVar1 == 0) break;
    param_2 = param_2 + 1;
  }
  return 0;
}

