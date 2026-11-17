
void FUN_6f3d5b20(byte param_1)

{
  int *piVar1;
  undefined4 *puVar2;
  uint uVar3;
  int in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  uint local_8;
  
  puStack_c = &LAB_6f8e4fb6;
  local_10 = ExceptionList;
  uVar3 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  puVar2 = *(undefined4 **)(in_ECX + 0x98);
  local_8 = 1;
  if (puVar2 != (undefined4 *)0x0) {
    piVar1 = puVar2 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar2)(uVar3);
    }
  }
  puVar2 = *(undefined4 **)(in_ECX + 0x94);
  local_8 = local_8 & 0xffffff00;
  if (puVar2 != (undefined4 *)0x0) {
    piVar1 = puVar2 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*puVar2)();
    }
  }
  local_8 = 0xffffffff;
  FUN_6f3cf660();
  if (((param_1 & 1) != 0) && (in_ECX != 0)) {
    Ordinal_403();
  }
  ExceptionList = local_10;
  return;
}

