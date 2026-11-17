
undefined4 FUN_6f0f46a0(undefined4 param_1,undefined4 param_2,undefined4 param_3,code *param_4)

{
  int iVar1;
  
  iVar1 = FUN_6f0f5ad0(param_1,param_2,param_3);
  if (iVar1 == 0) {
    return 0;
  }
  if ((param_4 != (code *)0x0) && (iVar1 = (*param_4)(), iVar1 == 0)) {
    return 0;
  }
  return 1;
}

