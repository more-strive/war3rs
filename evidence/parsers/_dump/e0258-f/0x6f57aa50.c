
undefined4 * FUN_6f57aa50(void)

{
  int *piVar1;
  int iVar2;
  undefined4 uVar3;
  int *in_ECX;
  int *piVar4;
  undefined4 *local_18;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f9137d0;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_8 = 0;
  piVar4 = (int *)0x0;
  if (in_ECX != (int *)0x0) {
    FUN_6f667470(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
    (**(code **)(*in_ECX + 0x1c))();
    iVar2 = FUN_6f02fbf0();
    if (iVar2 != 0) {
      in_ECX[1] = in_ECX[1] + 1;
      piVar4 = in_ECX;
    }
  }
  local_8 = 1;
  if (piVar4 != (int *)0x0) {
    iVar2 = FUN_6f46f440(0x41776861,0,0,1,1);
    if ((iVar2 != 0) && ((*(uint *)(iVar2 + 0x20) & 0x200) != 0)) {
      if ((*(uint *)(iVar2 + 0x1bc) & *(uint *)(iVar2 + 0x1b8)) == 0xffffffff) {
        uVar3 = 0;
      }
      else {
        uVar3 = FUN_6f044150();
      }
      FUN_6f1d3600(uVar3);
      if (local_18 != (undefined4 *)0x0) {
        piVar1 = local_18 + 1;
        *piVar1 = *piVar1 + -1;
        if (*piVar1 == 0) {
          (**(code **)*local_18)();
        }
      }
      goto LAB_6f57ab0d;
    }
  }
  local_18 = (undefined4 *)0x0;
LAB_6f57ab0d:
  local_8 = 0xffffffff;
  if (piVar4 != (int *)0x0) {
    piVar1 = piVar4 + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*piVar4)();
    }
  }
  ExceptionList = local_10;
  return local_18;
}

