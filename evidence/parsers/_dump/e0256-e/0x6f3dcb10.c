
undefined4 FUN_6f3dcb10(undefined4 param_1)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  
  iVar1 = FUN_6f6ace60();
  if (iVar1 == 0) {
    return 0xdd;
  }
  FUN_6f1c3330(param_1);
  FUN_6f6ac3c0();
  iVar1 = FUN_6f6ac570();
  iVar2 = FUN_6f039860();
  if (iVar2 / 10 < iVar1) {
    return 8;
  }
  iVar1 = FUN_6f6ad240();
  iVar2 = FUN_6f039860();
  uVar3 = 0;
  if (iVar2 / 10 < iVar1) {
    uVar3 = 9;
  }
  return uVar3;
}

