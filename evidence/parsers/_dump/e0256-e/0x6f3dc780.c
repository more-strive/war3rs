
int FUN_6f3dc780(undefined4 param_1)

{
  int iVar1;
  int iVar2;
  int iVar3;
  undefined4 uVar4;
  
  FUN_6f1c3330(param_1);
  iVar1 = FUN_6f6ace60();
  if (iVar1 == 0) {
    iVar1 = FUN_6f63bb40();
    if (iVar1 == 0) {
      iVar1 = FUN_6f66ec30();
      if (iVar1 == 0) {
        return 0xdd;
      }
      iVar1 = FUN_6f669fc0();
      iVar2 = FUN_6f039860();
      if (iVar1 <= iVar2 / 10) {
        uVar4 = FUN_6f671320();
        iVar1 = FUN_6f3fc6d0(uVar4);
        return (-(uint)(iVar1 != 0) & 0xfffffff7) + 9;
      }
    }
    else {
      iVar1 = FUN_6f63ae00();
      iVar2 = FUN_6f039860();
      if (iVar1 <= iVar2 / 10) {
        iVar1 = FUN_6f63c430();
        goto LAB_6f3dc7f2;
      }
    }
  }
  else {
    FUN_6f6ac3c0();
    iVar1 = FUN_6f6ac570();
    iVar2 = FUN_6f039860();
    if (iVar1 <= iVar2 / 10) {
      iVar1 = FUN_6f6ad240();
LAB_6f3dc7f2:
      iVar2 = FUN_6f039860();
      iVar3 = 0;
      if (iVar2 / 10 < iVar1) {
        iVar3 = 9;
      }
      return iVar3;
    }
  }
  return 8;
}

