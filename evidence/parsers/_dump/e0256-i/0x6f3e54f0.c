
void FUN_6f3e54f0(uint param_1,undefined4 param_2,undefined4 *param_3,undefined4 *param_4,
                 undefined4 *param_5)

{
  int iVar1;
  undefined4 uVar2;
  
  *param_3 = 0;
  *param_4 = 0;
  *param_5 = 0;
  iVar1 = FUN_6f66ec30();
  if (iVar1 != 0) {
    FUN_6f1c3330(param_2);
    if ((param_1 >> 0x18) - 0x41 < 0x1a) {
      iVar1 = FUN_6f039860();
      if (0 < iVar1) {
        *param_3 = 0;
        *param_4 = 0;
        *param_5 = 1;
        return;
      }
    }
    uVar2 = FUN_6f669fc0();
    *param_3 = uVar2;
    uVar2 = FUN_6f671320();
    *param_4 = uVar2;
    *param_5 = 0;
  }
  return;
}

