
void FUN_6f3dc150(uint param_1,undefined4 *param_2,undefined4 *param_3,undefined4 *param_4)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int in_ECX;
  
  piVar1 = *(int **)(in_ECX + 0x30);
  if (piVar1 == (int *)0x0) {
    piVar1 = (int *)FUN_6f038ae0();
  }
  (**(code **)(*piVar1 + 0xec))();
  FUN_6f668890();
  *param_2 = 0;
  *param_3 = 0;
  *param_4 = 0;
  iVar2 = FUN_6f6ace60();
  if (((iVar2 == 0) && (iVar2 = FUN_6f63bb40(), iVar2 == 0)) && (iVar2 = FUN_6f66ec30(), iVar2 == 0)
     ) {
    return;
  }
  iVar2 = FUN_6f6ace60();
  if (iVar2 != 0) {
    FUN_6f6ac3c0();
    uVar3 = FUN_6f6ac570();
    *param_2 = uVar3;
    uVar3 = FUN_6f6ad240();
    *param_3 = uVar3;
    *param_4 = 0;
    return;
  }
  iVar2 = FUN_6f66ec30();
  if (iVar2 != 0) {
    if (((param_1 >> 0x18) - 0x41 < 0x1a) && (iVar2 = FUN_6f039860(), 0 < iVar2)) {
      *param_2 = 0;
      *param_3 = 0;
      *param_4 = 1;
      return;
    }
    uVar3 = FUN_6f669fc0();
    *param_2 = uVar3;
    uVar3 = FUN_6f671320();
    *param_3 = uVar3;
    *param_4 = 0;
  }
  return;
}

