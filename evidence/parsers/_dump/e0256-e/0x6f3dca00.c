
undefined4 FUN_6f3dca00(undefined4 param_1,uint param_2)

{
  undefined4 uVar1;
  int iVar2;
  
  uVar1 = FUN_6f3dc780(param_1,param_2);
  iVar2 = FUN_6f6ace60();
  if (((iVar2 == 0) && (iVar2 = FUN_6f63bb40(), iVar2 == 0)) && (iVar2 = FUN_6f66ec30(), iVar2 == 0)
     ) {
    return uVar1;
  }
  iVar2 = FUN_6f66ec30();
  if ((iVar2 != 0) && ((param_2 >> 0x18) - 0x41 < 0x1a)) {
    FUN_6f1c3330(param_1);
    iVar2 = FUN_6f039860();
    if (0 < iVar2) {
      return 0;
    }
  }
  return uVar1;
}

