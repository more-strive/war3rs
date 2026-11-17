
void FUN_6f1da190(undefined4 param_1,undefined4 param_2,int param_3)

{
  int iVar1;
  
  iVar1 = FUN_6f1d03d0();
  if (iVar1 == 0) {
    return;
  }
  while ((0 < param_3 && (iVar1 = FUN_6f24d580(param_2,3), iVar1 != 0))) {
    iVar1 = FUN_6f6ad030();
    if (iVar1 != 0) {
      FUN_6f23ddd0(param_2,0);
    }
    param_3 = param_3 + -1;
  }
  FUN_6f3599f0();
  return;
}

